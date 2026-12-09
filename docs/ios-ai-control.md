# iOS AI control (developer preview)

The iOS agent core lives in `crates/horizon-ios-game/src/ai_control.rs`. It is deliberately small
and shares Horizon's existing command vocabulary rather than creating an MCP-style parallel API.
The game-thread bridge is `horizon_client::control::dispatch_in_process`: iOS registers the same
receiver that `horizon-ctl` uses, and the caller must invoke it from a worker thread.

## Current implementation boundary

The core provides URL/settings validation, Keychain accessors, OpenAI-compatible and Anthropic
Messages requests (including tool definitions and tool-call normalization), JSON text fallback,
bounded conversation history, the worker loop, in-process start/stop/manual-command entry points,
and a bounded log snapshot. The iOS app cancels and releases input on suspension, exit, or panic.

It does **not yet provide the player-facing settings/chat panel or an entry point in the game UI**,
and it has no screenshot capture adapter. The available task APIs are therefore developer-facing
only: players cannot configure or start a task from the current app UI. The Rust iOS executable has
no SwiftUI target; the existing game uses a Rust-rendered screen system, which still needs the
actual settings and floating panel implementation.

Persist only `Settings` fields with `save_settings` / `load_settings` in the app-private directory.
The API key is not part of that serializable type: on iOS use `save_api_key` / `load_api_key`, which
call the existing Security framework Keychain wrapper. Do not log the key or include it in settings
JSON. `validate_settings` returns a warning signal for allowed cleartext loopback/LAN URLs; public
HTTP and non-HTTP schemes are rejected.

## JSON command schema

A model response is either one JSON object or an array, optionally inside a Markdown code fence or
surrounded by prose:

```json
{"commands":[
  {"command":"state","args":{}},
  {"command":"move","args":{"direction":"forward","seconds":1.2,"sprint":true}},
  {"command":"break","args":{"x":12,"y":64,"z":-4,"timeout":10}},
  {"command":"place","args":{"x":12,"y":64,"z":-4,"item":"oak_planks","sneak":true}},
  {"command":"chat","args":{"text":"Hello"}}
],"done":false}
```

Names and semantics follow [horizon-ctl-commands.md](horizon-ctl-commands.md): `break` is the
existing mining command (`mine` is not an alias); `use-item` is the existing use command. The
currently validated in-app subset is `state`, `move`, `look`, `break`, `place`, `use-item`, `chat`,
`release`, and `stop`. Unknown names/arguments, missing values, malformed types, multiline chat,
and out-of-range numeric values are rejected with an actionable error. A maximum of eight
commands is accepted in one model response. Movement is capped at ten seconds; other action
intervals at sixty seconds. The underlying game parser remains authoritative for state-dependent
errors.

Example worker setup (the closure must run off the game/render thread):

```rust,ignore
spawn_task(settings, keychain_key, goal, cancelled,
    || observe_game_state(),
    |line| horizon_client::control::dispatch_in_process(line, timeout),
    |message| append_to_agent_log(message));
```

For custom/self-hosted OpenAI-compatible endpoints select Custom and provide the full completion
URL; the current custom request body/response shape is OpenAI-compatible. Request errors include
provider HTTP status codes (including 401/429) without printing authorization headers.
