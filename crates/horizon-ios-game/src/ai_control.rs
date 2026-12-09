//! Testable core for the iOS in-app agent. The eventual game UI owns presentation; this module
//! owns wire format, command validation and provider requests so no secret enters logs.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

pub const DEFAULT_SYSTEM_PROMPT: &str = "You control Horizon, a Minecraft-like game. Reply with JSON only: {\"commands\":[{\"command\":\"...\",\"args\":{...}}],\"done\":false}. Commands use horizon-ctl names and arguments: state {}, move {direction:forward|back|left|right,seconds:number,sprint?:boolean,sneak?:boolean,jump?:boolean}, look {yaw:number,pitch:number}, break {x:int,y:int,z:int,timeout?:number}, place {x:int,y:int,z:int,item?:string,sneak?:boolean}, use-item {hold?:number}, chat {text:string}, release {}, stop {}. Inspect state between actions; keep actions short. Never claim success unless the returned result says so.";
const MAX_JSON_BYTES: usize = 32 * 1024;
const MAX_COMMANDS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiFormat { OpenAi, Anthropic, Custom }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Settings {
    pub endpoint: String,
    pub model: String,
    pub format: ApiFormat,
    pub system_prompt: String,
    pub max_steps: u8,
    pub timeout_secs: u64,
    pub custom_headers: Vec<(String, String)>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { endpoint: String::new(), model: String::new(), format: ApiFormat::OpenAi,
            system_prompt: DEFAULT_SYSTEM_PROMPT.into(), max_steps: 12, timeout_secs: 45,
            custom_headers: Vec::new() }
    }
}

/// Persist non-secret agent settings as JSON in the app-private settings directory. The API key
/// is deliberately not a Settings field and can only be stored through Keychain accessors.
pub fn save_settings(path: &std::path::Path, settings: &Settings) -> Result<(), String> {
    let parent = path.parent().ok_or("Settings path has no parent directory")?;
    std::fs::create_dir_all(parent).map_err(|_| "Could not create the private settings directory".to_owned())?;
    let bytes = serde_json::to_vec_pretty(settings).map_err(|_| "Could not encode AI settings".to_owned())?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, bytes).map_err(|_| "Could not write AI settings".to_owned())?;
    std::fs::rename(&temporary, path).map_err(|_| "Could not replace AI settings".to_owned())
}

/// Load saved settings, falling back to defaults when none exist. Reject oversized/corrupt files.
pub fn load_settings(path: &std::path::Path) -> Result<Settings, String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Settings::default()),
        Err(_) => return Err("Could not read AI settings".into()),
    };
    if bytes.len() > 64 * 1024 { return Err("AI settings file exceeds 64 KiB".into()); }
    serde_json::from_slice(&bytes).map_err(|_| "AI settings file contains invalid JSON".into())
}

/// Validates URL syntax and rejects cleartext except loopback/private LAN endpoints. `Ok(true)`
/// means the settings UI should display its HTTP warning before saving.
pub fn validate_endpoint(endpoint: &str) -> Result<bool, String> {
    let url = url::Url::parse(endpoint).map_err(|_| "Enter a valid endpoint URL".to_owned())?;
    if !url.username().is_empty() || url.password().is_some() { return Err("Credentials belong in the API key field, not the URL".into()); }
    match url.scheme() {
        "https" => Ok(false),
        "http" => {
            let host = url.host_str().unwrap_or_default();
            let local = host.eq_ignore_ascii_case("localhost") || host.ends_with(".local")
                || host.parse::<std::net::IpAddr>().is_ok_and(|ip| match ip {
                    std::net::IpAddr::V4(v) => v.is_loopback() || v.is_private() || v.is_link_local(),
                    std::net::IpAddr::V6(v) => v.is_loopback() || v.is_unique_local() || v.is_unicast_link_local(),
                });
            if local { Ok(true) } else { Err("Use HTTPS; HTTP is allowed only for localhost or a private LAN address".into()) }
        }
        _ => Err("Endpoint must use HTTPS (or HTTP on localhost/LAN)".into()),
    }
}

/// Validate settings before save or Test Connection. The returned bool requests the cleartext HTTP warning.
pub fn validate_settings(settings: &Settings) -> Result<bool, String> {
    let lan_warning = validate_endpoint(&settings.endpoint)?;
    if settings.model.trim().is_empty() || settings.model.len() > 256 { return Err("Model name must be non-empty and at most 256 bytes".into()); }
    if settings.system_prompt.len() > 4096 { return Err("System prompt exceeds the 4096-byte limit".into()); }
    if !(1..=50).contains(&settings.max_steps) { return Err("Maximum steps must be between 1 and 50".into()); }
    if !(3..=120).contains(&settings.timeout_secs) { return Err("Request timeout must be between 3 and 120 seconds".into()); }
    for (name, value) in &settings.custom_headers {
        let valid_name = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b));
        if !valid_name || name.eq_ignore_ascii_case("authorization") || name.eq_ignore_ascii_case("x-api-key")
            || value.bytes().any(|byte| (byte < 0x20 && byte != b'\\t') || byte == 0x7f) {
            return Err("Custom headers contain an invalid name/value or override a protected API-key header".into());
        }
    }
    Ok(lan_warning)
}

/// Extract the first balanced JSON object/array, allowing Markdown fences and explanatory text.
pub fn extract_json(text: &str) -> Result<Value, String> {
    if text.len() > MAX_JSON_BYTES { return Err("LLM response exceeds the 32 KiB limit".into()); }
    if let Ok(v) = serde_json::from_str::<Value>(text.trim()) { return Ok(v); }
    let bytes = text.as_bytes();
    for start in 0..bytes.len() {
        if bytes[start] != b'{' && bytes[start] != b'[' { continue; }
        let mut stack = Vec::new();
        let (mut quoted, mut escaped) = (false, false);
        for end in start..bytes.len() {
            let b = bytes[end];
            if quoted {
                if escaped { escaped = false; } else if b == b'\\' { escaped = true; } else if b == b'"' { quoted = false; }
                continue;
            }
            match b {
                b'"' => quoted = true,
                b'{' | b'[' => stack.push(b),
                b'}' | b']' => {
                    let Some(open) = stack.pop() else { break; };
                    if (open == b'{' && b != b'}') || (open == b'[' && b != b']') { break; }
                    if stack.is_empty() {
                        if let Ok(v) = serde_json::from_slice(&bytes[start..=end]) { return Ok(v); }
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    Err("No valid JSON object or array found in the LLM response".into())
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameCommand { pub name: String, pub args: Value }

/// Strict agent command shape, then convert it into the existing horizon-ctl text command. The
/// game command parser remains the authority for game-state-dependent failures.
pub fn parse_commands(value: &Value) -> Result<Vec<GameCommand>, String> {
    let list: Vec<&Value> = if let Some(commands) = value.get("commands").and_then(Value::as_array) {
        commands.iter().collect()
    } else if let Some(commands) = value.as_array() {
        commands.iter().collect()
    } else if value.get("command").and_then(Value::as_str).is_some() {
        vec![value]
    } else {
        return Err("Expected a command object, {\"commands\":[...]}, or a JSON command array".into());
    };
    if list.is_empty() || list.len() > MAX_COMMANDS { return Err(format!("Provide 1 to {MAX_COMMANDS} commands per response")); }
    list.into_iter().map(|item| {
        let fields = item.as_object().ok_or("Each command must be a JSON object")?;
        if fields.keys().any(|key| key != "command" && key != "args") {
            return Err("Command objects may contain only 'command' and 'args'".into());
        }
        let name = item.get("command").and_then(Value::as_str).ok_or("Each command needs a string 'command'")?;
        let args = item.get("args").cloned().unwrap_or_else(|| json!({}));
        validate_args(name, &args)?;
        Ok(GameCommand { name: name.into(), args })
    }).collect()
}

fn validate_args(name: &str, args: &Value) -> Result<(), String> {
    let object = args.as_object().ok_or("Command 'args' must be an object")?;
    let (required, optional): (&[&str], &[&str]) = match name {
        "state" | "release" | "stop" => (&[], &[]),
        "move" => (&["direction", "seconds"], &["sprint", "sneak", "jump"]),
        "look" => (&["yaw", "pitch"], &[]),
        "break" => (&["x", "y", "z"], &["timeout"]),
        "place" => (&["x", "y", "z"], &["item", "sneak"]),
        "use-item" => (&[], &["hold"]),
        "chat" => (&["text"], &[]),
        other => return Err(format!("Unknown command '{other}'. Use a horizon-ctl command name.")),
    };
    for key in object.keys() {
        if !required.contains(&key.as_str()) && !optional.contains(&key.as_str()) { return Err(format!("Unknown argument '{key}' for '{name}'")); }
    }
    for key in required {
        if !object.contains_key(*key) { return Err(format!("Missing required argument '{key}' for '{name}'")); }
    }
    if name == "move" && !matches!(object["direction"].as_str(), Some("forward" | "back" | "left" | "right")) { return Err("move.direction must be forward, back, left, or right".into()); }
    for (key, value) in object {
        if matches!(key.as_str(), "x" | "y" | "z") {
            if !value.as_i64().is_some_and(|n| (-30_000_000..=30_000_000).contains(&n)) { return Err(format!("{key} must be an integer in the world coordinate range")); }
        } else if matches!(key.as_str(), "seconds" | "timeout" | "hold") {
            let n = value.as_f64().ok_or_else(|| format!("{key} must be a number"))?;
            let cap = if key.as_str() == "seconds" { 10.0 } else { 60.0 };
            if !n.is_finite() || !(0.0..=cap).contains(&n) { return Err(format!("{key} must be between 0 and {cap}")); }
        } else if matches!(key.as_str(), "yaw" | "pitch") {
            let n = value.as_f64().ok_or_else(|| format!("{key} must be a number"))?;
            let (lo, hi) = if key.as_str() == "pitch" { (-90.0, 90.0) } else { (-3600.0, 3600.0) };
            if !n.is_finite() || !(lo..=hi).contains(&n) { return Err(format!("{key} is outside its allowed range")); }
        } else if matches!(key.as_str(), "sprint" | "sneak" | "jump") {
            if !value.is_boolean() { return Err(format!("{key} must be a boolean")); }
        } else if matches!(key.as_str(), "item" | "text") && !value.as_str().is_some_and(|s| !s.is_empty() && s.len() <= 2048 && !s.contains('\n') && !s.contains('\r')) {
            return Err(format!("{key} must be non-empty text up to 2048 bytes, without newlines"));
        }
    }
    Ok(())
}

/// Translate validated arguments into the same line format accepted by horizon-ctl/game control.
pub fn command_line(command: &GameCommand) -> String {
    let a = &command.args;
    let s = |key: &str| a[key].as_str().map(str::to_owned).unwrap_or_else(|| a[key].to_string());
    match command.name.as_str() {
        "state" | "release" | "stop" => command.name.clone(),
        "move" => {
            let mut line = format!("move {} {}", s("direction"), s("seconds"));
            for (key, flag) in [("sprint", "--sprint"), ("sneak", "--sneak"), ("jump", "--jump")] { if a[key] == true { line.push_str(&format!(" {flag}")); } }
            line
        }
        "look" => format!("look {} {}", s("yaw"), s("pitch")),
        "break" => { let mut line = format!("break {} {} {}", s("x"), s("y"), s("z")); if !a["timeout"].is_null() { line.push_str(&format!(" --timeout {}", s("timeout"))); } line }
        "place" => { let mut line = format!("place {} {} {}", s("x"), s("y"), s("z")); if !a["item"].is_null() { line.push_str(&format!(" --item {}", s("item"))); } if a["sneak"] == true { line.push_str(" --sneak"); } line }
        "use-item" => if a["hold"].is_null() { "use-item".into() } else { format!("use-item --hold {}", s("hold")) },
        "chat" => format!("chat {}", s("text")),
        _ => unreachable!("validated command"),
    }
}

fn truncate_utf8(text: &mut String, limit: usize) {
    if text.len() > limit {
        let mut boundary = limit;
        while !text.is_char_boundary(boundary) { boundary -= 1; }
        text.truncate(boundary);
    }
}

/// Keep recent dialog bounded by bytes. System prompt plus latest turns fit under 12 KiB.
pub fn bounded_history(history: &mut Vec<(String, String)>, user: String, assistant: String) {
    history.push((user, assistant));
    while history.len() > 1 || history.iter().map(|(u,a)| u.len()+a.len()).sum::<usize>() > 10_000 {
        if history.len() <= 1 {
            if let Some((u, a)) = history.first_mut() {
                let mut budget = 10_000usize;
                truncate_utf8(u, budget);
                budget = budget.saturating_sub(u.len());
                truncate_utf8(a, budget);
            }
            break;
        }
        history.remove(0);
    }
}

/// Start the agent away from the render/event thread. The cancellation flag is shared with the
/// STOP control; the UI can also dispatch `release` immediately to make STOP independent of a
/// provider request's timeout.
pub fn spawn_task(
    settings: Settings,
    api_key: String,
    goal: String,
    cancelled: std::sync::Arc<std::sync::atomic::AtomicBool>,
    observe: impl FnMut() -> Result<Value, String> + Send + 'static,
    dispatch: impl FnMut(String) -> Result<String, String> + Send + 'static,
    event: impl FnMut(String) + Send + 'static,
) -> std::thread::JoinHandle<Result<(), String>> {
    std::thread::spawn(move || run_task(&settings, &api_key, &goal, &cancelled, observe, dispatch, event))
}

/// Run one bounded task on a worker thread. `observe` and `dispatch` are bridge callbacks; the
/// iOS integration supplies `horizon_client::control::dispatch_in_process` for the latter. Events
/// are intended for the small in-game activity log, not stderr.
pub fn run_task(
    settings: &Settings,
    api_key: &str,
    goal: &str,
    cancelled: &std::sync::atomic::AtomicBool,
    mut observe: impl FnMut() -> Result<Value, String>,
    mut dispatch: impl FnMut(String) -> Result<String, String>,
    mut event: impl FnMut(String),
) -> Result<(), String> {
    use std::{sync::atomic::Ordering, thread};
    if goal.trim().is_empty() || goal.len() > 2048 { return Err("Goal must be non-empty and at most 2048 bytes".into()); }
    if settings.system_prompt.len() > 4096 { return Err("System prompt exceeds the 4096-byte limit".into()); }
    let mut history = Vec::new();
    let mut prior_results = Vec::new();
    let mut last_command = std::time::Instant::now() - Duration::from_secs(1);
    for step in 0..settings.max_steps.clamp(1, 50) {
        if cancelled.load(Ordering::Relaxed) {
            let _ = dispatch("release".into());
            event("Agent stopped; inputs released".into());
            return Ok(());
        }
        let state = match observe() {
            Ok(state) => state,
            Err(error) => { let _ = dispatch("release".into()); return Err(error); }
        };
        let mut state_text = state.to_string();
        truncate_utf8(&mut state_text, 6000);
        let mut user = if step == 0 { format!("Goal: {goal}\nCurrent game state: {state_text}") }
            else { format!("Current game state: {state_text}\nContinue toward the goal, or set done=true if complete.") };
        if !prior_results.is_empty() {
            user.push_str("\nPrevious command results: ");
            user.push_str(&prior_results.join(" | "));
            prior_results.clear();
        }
        let mut messages = vec![json!({"role":"system","content":settings.system_prompt})];
        for (u, a) in &history {
            messages.push(json!({"role":"user","content":u}));
            messages.push(json!({"role":"assistant","content":a}));
        }
        messages.push(json!({"role":"user","content":user}));
        let mut response = None;
        for attempt in 0..3 {
            if cancelled.load(Ordering::Relaxed) { break; }
            match completion(settings, api_key, &messages) {
                Ok(text) => { response = Some(text); break; }
                Err(error) if attempt < 2 => {
                    event(format!("Request failed; retry {} of 2: {error}", attempt + 1));
                    thread::sleep(Duration::from_millis(350 * (1 << attempt)));
                }
                Err(error) => { let _ = dispatch("release".into()); return Err(error); },
            }
        }
        let Some(response) = response else { let _ = dispatch("release".into()); return Ok(()); };
        event(format!("LLM: {}", response.chars().take(1200).collect::<String>()));
        let parsed = match extract_json(&response) {
            Ok(parsed) => parsed,
            Err(error) => { let _ = dispatch("release".into()); return Err(error); }
        };
        let commands = match parse_commands(&parsed) {
            Ok(commands) => commands,
            Err(error) => { let _ = dispatch("release".into()); return Err(error); }
        };
        event(format!("Parsed {} command(s)", commands.len()));
        for command in commands {
            if cancelled.load(Ordering::Relaxed) {
                let _ = dispatch("release".into());
                event("Agent stopped; inputs released".into());
                return Ok(());
            }
            if command.name == "stop" {
                let result = dispatch("release".into())?;
                event(format!("STOP: {result}"));
                return Ok(());
            }
            let wait = Duration::from_millis(250).saturating_sub(last_command.elapsed());
            if !wait.is_zero() { thread::sleep(wait); }
            last_command = std::time::Instant::now();
            let line = command_line(&command);
            event(format!("Command: {line}"));
            let result = dispatch(line).unwrap_or_else(|error| json!({"error":error}).to_string());
            let result = result.chars().take(1200).collect::<String>();
            event(format!("Result: {result}"));
            prior_results.push(result);
        }
        bounded_history(&mut history, user, response);
        if parsed["done"] == true { return Ok(()); }
    }
    let _ = dispatch("release".into());
    Err(format!("Reached the {}-step task limit", settings.max_steps.clamp(1, 50)))
}

#[cfg(target_os = "ios")]
struct Runtime {
    log: std::sync::Mutex<std::collections::VecDeque<String>>,
    task: std::sync::Mutex<Option<(std::sync::Arc<std::sync::atomic::AtomicBool>, std::thread::JoinHandle<Result<(), String>>) >>,
}

#[cfg(target_os = "ios")]
fn runtime() -> &'static Runtime {
    static RUNTIME: std::sync::OnceLock<Runtime> = std::sync::OnceLock::new();
    RUNTIME.get_or_init(|| Runtime { log: std::sync::Mutex::new(std::collections::VecDeque::new()), task: std::sync::Mutex::new(None) })
}

#[cfg(target_os = "ios")]
fn append_log(line: String) {
    let mut log = runtime().log.lock().unwrap();
    log.push_back(line.chars().take(1200).collect());
    while log.len() > 200 { log.pop_front(); }
}

/// Snapshot for a UI log view. The API key is never added to this log.
#[cfg(target_os = "ios")]
pub fn agent_log() -> Vec<String> { runtime().log.lock().unwrap().iter().cloned().collect() }

#[cfg(target_os = "ios")]
pub fn agent_is_running() -> bool {
    runtime().task.lock().unwrap().as_ref().is_some_and(|(_, handle)| !handle.is_finished())
}

/// Start the worker loop with the existing in-process control receiver. Game observation is the
/// existing `state` command response; all waiting/network work occurs on the worker thread.
#[cfg(target_os = "ios")]
pub fn start_in_process_task(settings: Settings, api_key: String, goal: String) -> Result<(), String> {
    use std::sync::{Arc, atomic::AtomicBool};
    let mut active = runtime().task.lock().unwrap();
    if active.as_ref().is_some_and(|(_, handle)| !handle.is_finished()) {
        return Err("An AI task is already running".into());
    }
    if let Some((_, previous)) = active.take() {
        if let Err(error) = previous.join().unwrap_or_else(|_| Err("Agent worker panicked".into())) { append_log(format!("Previous task: {error}")); }
    }
    let timeout = Duration::from_secs(settings.timeout_secs.clamp(3, 120));
    let cancelled = Arc::new(AtomicBool::new(false));
    append_log("AI task started".into());
    let for_task = cancelled.clone();
    let log_key = api_key.clone();
    let handle = spawn_task(settings, api_key, goal, cancelled,
        move || {
            let raw = horizon_client::control::dispatch_in_process("state".into(), timeout)?;
            let state: Value = serde_json::from_str(&raw).map_err(|_| "Game returned invalid state JSON".to_owned())?;
            if let Some(error) = state.get("error").and_then(Value::as_str) { return Err(error.into()); }
            Ok(state)
        },
        move |line| horizon_client::control::dispatch_in_process(line, timeout),
        move |line| append_log(line.replace(&log_key, "[redacted]")));
    *active = Some((for_task, handle));
    Ok(())
}

/// Immediately signal cancellation and enqueue release from a detached worker so the UI/background
/// callback never waits on the game thread or a provider request.
#[cfg(target_os = "ios")]
pub fn stop_and_release() {
    if let Some((cancelled, _)) = runtime().task.lock().unwrap().as_ref() {
        cancelled.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    std::thread::spawn(|| {
        let _ = horizon_client::control::dispatch_in_process("release".into(), Duration::from_secs(2));
    });
    append_log("STOP: cancellation requested; inputs released".into());
}

/// Parse and execute pasted JSON commands on a worker, using the exact same validator as agent output.
#[cfg(target_os = "ios")]
pub fn run_manual_json(raw: String) -> Result<(), String> {
    let value = extract_json(&raw)?;
    let commands = parse_commands(&value)?;
    let timeout = Duration::from_secs(30);
    let secret = load_api_key().ok().flatten().unwrap_or_default();
    std::thread::spawn(move || {
        let mut last_command = std::time::Instant::now() - Duration::from_secs(1);
        for command in commands {
            let wait = Duration::from_millis(250).saturating_sub(last_command.elapsed());
            if !wait.is_zero() { std::thread::sleep(wait); }
            last_command = std::time::Instant::now();
            let line = command_line(&command);
            append_log(format!("Manual command: {}", command.name));
            match horizon_client::control::dispatch_in_process(line, timeout) {
                Ok(result) => {
                    let result = result.chars().take(1000).collect::<String>();
                    let result = if secret.is_empty() { result } else { result.replace(&secret, "[redacted]") };
                    append_log(format!("Result: {result}"));
                }
                Err(error) => append_log(format!("Error: {error}")),
            }
        }
    });
    Ok(())
}

#[cfg(target_os = "ios")]
pub fn save_api_key(key: &str) -> Result<(), String> {
    horizon_gamecontroller::keychain_set("dev.playhorizon.ai-control", "api-key", key.as_bytes()).map_err(|_| "Could not save API key to iOS Keychain".to_owned())
}
#[cfg(target_os = "ios")]
pub fn load_api_key() -> Result<Option<String>, String> {
    horizon_gamecontroller::keychain_get("dev.playhorizon.ai-control", "api-key").map_err(|_| "Could not read API key from iOS Keychain".to_owned())?
        .map(|bytes| String::from_utf8(bytes).map_err(|_| "Saved API key is not valid UTF-8".into())).transpose()
}

/// One small, non-game request for the settings screen's Test Connection action.
pub fn test_connection(settings: &Settings, api_key: &str) -> Result<(), String> {
    let messages = [json!({"role":"user","content":"Reply with exactly: Horizon connection OK"})];
    completion(settings, api_key, &messages).map(|_| ())
}

/// Provider request body and response extraction are separate from the game thread. Call from a
/// worker thread; callers should cancel by dropping the task and enforce Settings::max_steps.
pub fn completion(settings: &Settings, api_key: &str, messages: &[Value]) -> Result<String, String> {
    validate_settings(settings)?;
    if api_key.is_empty() { return Err("API key is required".into()); }
    let timeout = Duration::from_secs(settings.timeout_secs);
    let agent = ureq::AgentBuilder::new().timeout(timeout).build();
    let body = provider_body(settings, messages);
    let mut request = agent.post(&settings.endpoint).set("Content-Type", "application/json");
    for (name, value) in auth_headers(settings.format, api_key) { request = request.set(&name, &value); }
    for (name, value) in &settings.custom_headers { request = request.set(name, value); }
    let response = request.send_json(body).map_err(|error| match error {
        ureq::Error::Status(code, _) => format!("Provider returned HTTP {code}"),
        ureq::Error::Transport(t) if t.to_string().to_lowercase().contains("timed out") => "Request timed out".to_owned(),
        ureq::Error::Transport(_) => "Network request failed; check the endpoint and connectivity".to_owned(),
    })?;
    let value: Value = response.into_json().map_err(|_| "Provider returned invalid JSON".to_owned())?;
    parse_provider_response(settings.format, &value)
}

fn auth_headers(format: ApiFormat, api_key: &str) -> Vec<(String, String)> {
    match format {
        ApiFormat::Anthropic => vec![("x-api-key".into(), api_key.into()), ("anthropic-version".into(), "2023-06-01".into())],
        _ => vec![("Authorization".into(), format!("Bearer {api_key}"))],
    }
}

fn tool_schema() -> Value {
    json!({"type":"object","properties":{"commands":{"type":"array","items":{"type":"object","properties":{"command":{"type":"string","enum":["state","move","look","break","place","use-item","chat","release","stop"]},"args":{"type":"object"}},"required":["command","args"],"additionalProperties":false}},"done":{"type":"boolean"}},"required":["commands"],"additionalProperties":false})
}

/// Build the provider-specific request envelope. The URL is passed through unchanged: the player
/// enters the complete endpoint.
pub fn provider_body(settings: &Settings, messages: &[Value]) -> Value {
    let tools = match settings.format {
        ApiFormat::OpenAi | ApiFormat::Custom => json!([{"type":"function","function":{"name":"execute_commands","description":"Execute Horizon game commands using the documented JSON schema","parameters":tool_schema()}}]),
        ApiFormat::Anthropic => json!([{"name":"execute_commands","description":"Execute Horizon game commands using the documented JSON schema","input_schema":tool_schema()}]),
    };
    match settings.format {
        ApiFormat::OpenAi | ApiFormat::Custom => json!({"model":settings.model,"messages":messages,"temperature":0.2,"tools":tools,"tool_choice":"auto"}),
        ApiFormat::Anthropic => json!({"model":settings.model,"max_tokens":1000,"system":settings.system_prompt,"messages":messages.iter().filter(|m|m["role"]!="system").cloned().collect::<Vec<_>>(),"tools":tools}),
    }
}

/// Normalize either provider text or a supported function/tool call to the same JSON-text fallback
/// consumed by the existing command validator.
pub fn parse_provider_response(format: ApiFormat, value: &Value) -> Result<String, String> {
    let tool_input = match format {
        ApiFormat::Anthropic => value["content"].as_array().and_then(|parts| parts.iter()
            .find(|part| part["type"] == "tool_use" && part["name"] == "execute_commands")
            .map(|part| part["input"].clone())),
        _ => value["choices"][0]["message"]["tool_calls"].as_array().and_then(|calls| calls.iter()
            .find(|call| call["function"]["name"] == "execute_commands")
            .and_then(|call| call["function"]["arguments"].as_str())
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())),
    };
    if let Some(input) = tool_input {
        return serde_json::to_string(&input).map_err(|_| "Provider tool response was not valid JSON".into());
    }
    let text = match format {
        ApiFormat::Anthropic => value["content"].as_array().and_then(|parts| parts.iter().find_map(|part| part["text"].as_str())),
        _ => value["choices"][0]["message"]["content"].as_str(),
    };
    text.map(str::to_owned).ok_or_else(|| "Provider response contained neither assistant text nor execute_commands".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn endpoint_policy() {
        assert_eq!(validate_endpoint("https://example.com/v1/chat/completions"), Ok(false));
        assert_eq!(validate_endpoint("http://192.168.1.8:8080/v1"), Ok(true));
        assert!(validate_endpoint("http://example.com").is_err());
        assert!(validate_endpoint("file:///tmp/key").is_err());
    }
    #[test] fn settings_validation_clamps_configuration_and_reports_http_warning() {
        let mut settings = Settings { endpoint: "https://api.example/v1/messages".into(), model: "claude".into(), format: ApiFormat::Anthropic, ..Settings::default() };
        assert_eq!(validate_settings(&settings), Ok(false));
        settings.endpoint = "http://10.0.0.4:8080/v1".into();
        assert_eq!(validate_settings(&settings), Ok(true));
        settings.timeout_secs = 0;
        assert!(validate_settings(&settings).is_err());
        settings.timeout_secs = 30;
        settings.custom_headers.push(("Authorization".into(), "secret".into()));
        assert!(validate_settings(&settings).is_err());
    }
    #[test] fn anthropic_request_and_response_support_messages_and_tool_use() {
        let settings = Settings { endpoint: "https://api.example/v1/messages".into(), model: "claude".into(), format: ApiFormat::Anthropic, system_prompt: "system override".into(), ..Settings::default() };
        let messages = [json!({"role":"system","content":"ignored duplicate"}), json!({"role":"user","content":"hello"})];
        let body = provider_body(&settings, &messages);
        assert_eq!(body["system"], "system override");
        assert_eq!(body["messages"].as_array().unwrap().len(), 1);
        assert_eq!(body["tools"][0]["name"], "execute_commands");
        assert_eq!(auth_headers(ApiFormat::Anthropic, "example-secret"), vec![("x-api-key".into(), "example-secret".into()), ("anthropic-version".into(), "2023-06-01".into())]);
        let text_response = json!({"content":[{"type":"text","text":json!({"commands":[]}).to_string()}]});
        assert_eq!(parse_provider_response(ApiFormat::Anthropic, &text_response).unwrap(), json!({"commands":[]}).to_string());
        let tool_response = json!({"content":[{"type":"tool_use","name":"execute_commands","input":{"commands":[{"command":"state","args":{}}],"done":true}}]});
        assert_eq!(parse_commands(&extract_json(&parse_provider_response(ApiFormat::Anthropic, &tool_response).unwrap()).unwrap()).unwrap()[0].name, "state");
        assert!(parse_provider_response(ApiFormat::Anthropic, &json!({"content":[]})).is_err());
    }
    #[test] fn openai_function_call_is_normalized_to_json_text() {
        let arguments = json!({"commands":[{"command":"release","args":{}}]}).to_string();
        let response = json!({"choices":[{"message":{"tool_calls":[{"function":{"name":"execute_commands","arguments":arguments}}]}}]});
        let text = parse_provider_response(ApiFormat::OpenAi, &response).unwrap();
        assert_eq!(parse_commands(&extract_json(&text).unwrap()).unwrap()[0].name, "release");
    }
    #[test] fn extracts_fenced_and_embedded_json() {
        assert_eq!(extract_json("Sure:\n```json\n{\"commands\":[]}\n```\n").unwrap()["commands"].as_array().unwrap().len(), 0);
        assert_eq!(extract_json("result [1,{\"x\":\"]\"}] done").unwrap()[0]["x"], "]");
        assert!(extract_json("no JSON here").is_err());
    }
    #[test] fn validates_and_translates_existing_command_names() {
        let parsed = extract_json(r#"{"commands":[{"command":"move","args":{"direction":"forward","seconds":1.5,"sprint":true}}]}"#).unwrap();
        let commands = parse_commands(&parsed).unwrap();
        assert_eq!(command_line(&commands[0]), "move forward 1.5 --sprint");
        let single = parse_commands(&json!({"command":"state","args":{}})).unwrap();
        assert_eq!(command_line(&single[0]), "state");
        assert!(parse_commands(&json!({"command":"state","args":{},"unexpected":true})).is_err());
        assert!(parse_commands(&json!({"commands":[{"command":"mine","args":{}}]})).is_err());
        assert!(parse_commands(&json!({"commands":[{"command":"look","args":{"yaw":0}}]})).is_err());
        assert!(parse_commands(&json!({"commands":[{"command":"move","args":{"direction":"forward","seconds":999}}]})).is_err());
    }
    #[test] fn settings_round_trip_without_secret_field() {
        let path = std::env::temp_dir().join(format!("horizon-ai-settings-{}-{}.json", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let settings = Settings { endpoint: "https://api.example/v1".into(), model: "model-a".into(), format: ApiFormat::Anthropic, timeout_secs: 28, ..Settings::default() };
        save_settings(&path, &settings).unwrap();
        assert_eq!(load_settings(&path).unwrap(), settings);
        let bytes = std::fs::read(&path).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).to_lowercase().contains("api_key"));
        std::fs::remove_file(&path).unwrap();
    }
    #[test] fn history_stays_small() {
        let mut h = Vec::new();
        for _ in 0..8 { bounded_history(&mut h, "u".repeat(2000), "a".repeat(2000)); }
        assert!(h.iter().map(|(u,a)|u.len()+a.len()).sum::<usize>() <= 10_000);
    }
}
