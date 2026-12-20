#!/usr/bin/env python3
"""Native mods for the iOS app (docs/ios.md): the mods a build is made with, fetched and checked.

An iPhone runs no code its app did not ship with, so native mod code is compiled into the app.
This fetcher reads the pinned legacy `.hnmod` bundles and the three local modern `.hmod` source
packages. Legacy bundles go through `packaging/ios/native_stage.sh`; modern source packages are
consumed by the full-build patch route (`tools/older_mod_apply.sh` / `horizon-pe-patch`).

    ios_native_mods.py fetch INDEX OUT ID...   # native sources or horizon-mixins bundles under OUT/bundles/<id>/;
                                               # OUT/fetched.json says what went in
    ios_native_mods.py info OUT COMMIT         # the app's native-mods.json, on standard output
    ios_native_mods.py names OUT               # the mods fetched, "id version, id version"
    ios_native_mods.py list INDEX              # every native mod there is, one line each

A mod id names a folder of native-mods/ in this repository (Starling's own, read before they were
added), else a native mod of Horizon's registry (INDEX, its index.json) for this game version. Only
the registry's own files are downloaded (GitHub release assets over https), each checked against the
size and SHA-256 the registry gives before it is opened; nothing in them is run here. The checks of
a bundle's files are the build service's (packaging/android/mod_build_server.py `read_bundle`).

The registry fetch follows meehandaniel4/horizon-iOS's packaging/ios/native/native_mods.py (MIT).
"""
import hashlib
import json
import pathlib
import re
import shutil
import sys
import tomllib
import urllib.request
import zipfile

GAME = "26.3"
REPO = pathlib.Path(__file__).resolve().parent.parent
MAX_FILE = 64 << 20
MAX_EXPANDED = 256 << 20
MAX_ENTRIES = 4096
# Full iOS Mods build: 69 curated legacy/source mods plus four standalone modules. Keep this
# staging ceiling independent of the smaller on-device mod-build service limit.
MAX_MODS = 80
ID = re.compile(r"^[a-z0-9][a-z0-9_-]{0,63}$")


class Refused(Exception):
    pass


def older_format(version):
    """Whether a registry version's file is a mixin bundle (.hnmod). The registry's "native-mod"
    kind is the newer package (.hmod) too, which tools/ios_native_sdk.py builds in instead."""
    return str(version.get("file", {}).get("url", "")).endswith(".hnmod")


def native(index):
    """The registry's native mods in the older format with a version for this game, by id."""
    out = {}
    for project in index.get("projects", []):
        if project.get("kind") != "native-mod":
            continue
        versions = [
            v
            for v in project.get("versions", [])
            if v.get("game") == GAME and not v.get("revoked") and older_format(v)
        ]
        if versions:
            out[project["id"]] = (project, versions[0])
    # Horizon PE: and the older-format mods the registry lists no more, whose files are still on
    # their authors' release pages (packaging/ios/registry/older.json, which ios.yml adds to the
    # index too), so native-mods-check can apply and compile them before the Catalog offers them.
    # The index's own entry wins.
    older = REPO / "packaging" / "ios" / "registry" / "older.json"
    if older.is_file() and index is not None:
        for project in json.loads(older.read_text(encoding="utf-8")).get("projects", []):
            if project.get("id") in out or project.get("kind") != "native-mod":
                continue
            versions = [
                v
                for v in project.get("versions", [])
                if v.get("game") == GAME and not v.get("revoked") and older_format(v)
            ]
            if versions:
                out[project["id"]] = (project, versions[0])
    return out


def allowed(rest):
    """As horizon_mods::index::native::allowed: sources, manifests, data, a crate's text files."""
    parts = rest.split("/")
    name = parts[-1]
    in_data = len(parts) >= 2 and (parts[0] == "data" or (len(parts) >= 3 and parts[1] == "data"))
    text = len(parts) <= 2 and (
        name.startswith(("README", "LICENSE", "LICENCE", "COPYING", "NOTICE")) or name == ".gitignore"
    )
    return rest.endswith((".rs", ".toml")) or in_data or text


def read_source_bundle(path, expected, version):
    """The checked source tree in a pinned `.hmod`; source is staged for the game patcher, not run."""
    try:
        archive = zipfile.ZipFile(path)
    except zipfile.BadZipFile as e:
        raise Refused(f"not a native source mod: {e}")
    with archive:
        infos = [i for i in archive.infolist() if not i.is_dir()]
        if len(infos) > MAX_ENTRIES or sum(i.file_size for i in infos) > MAX_EXPANDED:
            raise Refused("too big")
        entries = {}
        for info in infos:
            name = info.filename
            parts = name.split("/")
            mode = info.external_attr >> 16
            if ("\\" in name or ":" in name or any(p in ("", ".", "..") for p in parts)
                    or (mode & 0o170000 and mode & 0o170000 != 0o100000)):
                raise Refused(f"bad path {name[:80]}")
            if info.file_size > MAX_FILE or name in entries:
                raise Refused(f"oversized or duplicate file {name[:80]}")
            entries[name] = archive.read(info)
    try:
        manifest = tomllib.loads(entries["horizon-mod.toml"].decode("utf-8"))
    except (KeyError, UnicodeDecodeError, tomllib.TOMLDecodeError) as e:
        raise Refused(f"no readable horizon-mod.toml: {e}")
    if manifest.get("id") != expected or manifest.get("version") != version:
        raise Refused(f"the package is {manifest.get('id')} {manifest.get('version')}, not {expected} {version}")
    if not any(key.startswith("src/") and key.endswith(".rs") for key in entries):
        raise Refused("no Rust source")
    return entries


def read_bundle(path, expected):
    """The entries of the bundle in the .hnmod at `path`, checked. Nothing is written or run."""
    try:
        archive = zipfile.ZipFile(path)
    except zipfile.BadZipFile as e:
        raise Refused(f"not a native mod: {e}")
    with archive:
        infos = [i for i in archive.infolist() if not i.is_dir()]
        if len(infos) > MAX_ENTRIES or sum(i.file_size for i in infos) > MAX_EXPANDED:
            raise Refused("too big")
        for info in infos:
            parts = info.filename.split("/")
            mode = info.external_attr >> 16
            if (
                "\\" in info.filename
                or ":" in info.filename
                or any(p in ("", ".", "..") for p in parts)
                or (mode & 0o170000 and mode & 0o170000 != 0o100000)
            ):
                raise Refused(f"bad path {info.filename[:80]}")
        try:
            manifest = json.loads(archive.read("horizon-native.json"))
            mod_id = manifest["id"]
        except (KeyError, ValueError, TypeError):
            raise Refused("no readable horizon-native.json")
        if mod_id != expected:
            raise Refused(f"it is the mod {str(mod_id)[:64]}, not {expected}")
        prefix = f"mixins/{mod_id}/"
        entries = {}
        for info in infos:
            name = info.filename
            if name in ("horizon-native.json", "horizon-mod.toml") or name.startswith(("assets/", "data/")):
                continue
            if not name.startswith(prefix) or not allowed(name[len(prefix):]):
                raise Refused(f"unexpected file {name[:80]}")
            entries[name[len(prefix):]] = archive.read(info)
        if "horizon-mixin.toml" not in entries:
            raise Refused("no horizon-mixin.toml")
        return entries


def adapt_punchy_hand(source: bytes) -> bytes:
    """Bridge Punchy's verified 0.1.8 hand callbacks to this game's APIs."""
    text = source.decode().replace('\r\n', '\n')
    bridge = (REPO / 'native-mods/punchy/mixins/punchy/geometry.rs').read_text()
    try:
        pitch = bridge[bridge.index('    let interpolated_pitch ='):bridge.index('    // FirstPersonHandsAndItemsRenderer')]
        event = bridge[bridge.index('        let snapshot ='):bridge.index('        // The main hand on its arm')]
        start = text.index('        let mut canceled = false;')
        end = text.index('        // The main hand on its arm', start)
    except ValueError as error:
        raise Refused('Punchy hand bridge changed') from error
    text = (text[:start] + event + text[end:]).replace('    let a = alpha as f32;\n', '    let a = alpha as f32;\n' + pitch, 1)
    # Punchy 0.1.8 still constructs the old ItemPose::Spear { kinetic, .. };
    # this port stores the stack's runtime UseTiming in that pose instead.
    old_spear = '''        let spear = using
            .then(|| horizon_client::spear::Kinetic::of(&stack.item))
            .flatten()
            .map(|kinetic| ItemPose::Spear {
                kinetic,
                time_held: ticks_used,
                ticks_since_hit: game.kinetic_hit_ticks(a),
            });'''
    new_spear = '''        let spear = using
            .then(|| game.item_use_state(&stack))
            .and_then(|state| match state {
                item_use::ItemUseState::Spear(timing) => Some(ItemPose::Spear {
                    timing,
                    time_held: ticks_used,
                    ticks_since_hit: game.kinetic_hit_ticks(a),
                }),
                _ => None,
            });'''
    if text.count(old_spear) != 1:
        raise Refused('Unexpected Punchy spear pose API')
    text = text.replace(old_spear, new_spear, 1)
    text, arms = re.subn(r'(game\.first_person_arm\([^;]*?packed,)(\s*)&mut out', r'\1 a,\2&mut out', text)
    if arms != 2 or 'let interpolated_pitch =' not in text or 'native_render_hand_pose' in text:
        raise Refused('Unexpected Punchy hand API')
    return text.encode()


def adapt_punchy_remote_use(entries):
    """Apply the Game-free remote-use hooks to the upstream Punchy bundle."""
    manifest = entries["horizon-mixin.toml"].decode()
    # Punchy 0.1.8 reports remote_use_item at RETURN; the game mutates prediction
    # state inside that method, so the injected Game borrow overlaps it. Newer
    # Punchy builds use a HEAD attempt hook instead.
    legacy = re.compile(r'(?ms)^\[\[injection\]\]\nid = "successful_use_item"\n(.*?)(?=^\[\[injection\]\]|\Z)')
    match = legacy.search(manifest)
    if match:
        target = re.search(r'(?m)^target = "([^"]+)"$', match.group(0))
        if not target or target.group(1) != "horizon_client::game::remote::Game<'_>::remote_use_item":
            raise Refused("Unexpected Punchy successful-use hook")
        replacement = (
            '[[injection]]\nid = "use_item_attempt"\nkind = "HEAD"\n'
            f'target = "{target.group(1)}"\nhelper = "used_attempt.rs"\n'
            'bindings = [{ name="game", ty="&mut crate::game::Game<\'_>", value="&mut *self" },'
            '{ name="hand", ty="horizon_client::first_person::Hand", value="hand" }]\n\n'
        )
        manifest = legacy.sub(replacement, manifest, count=1)
    hook_ids = ("use_item_attempt", "successful_use_item_on", "successful_use_entity")
    bindings = {
        "use_item_attempt": '[{ name="game", ty="&mut crate::game::Game<\'_>", value="&mut *self" },{ name="hand", ty="horizon_client::first_person::Hand", value="hand" }]',
        "successful_use_item_on": '[{ name="game", ty="&mut crate::game::Game<\'_>", value="&mut *self" },{ name="hand", ty="horizon_client::first_person::Hand", value="hand" },{ name="value", ty="bool", value="$value" }]',
        "successful_use_entity": '[{ name="game", ty="&mut crate::game::Game<\'_>", value="&mut *self" },{ name="hand", ty="horizon_client::first_person::Hand", value="hand" },{ name="value", ty="bool", value="$value" }]',
    }
    for hook_id in hook_ids:
        pattern = rf'(?m)(id = "{re.escape(hook_id)}"\nkind = [^\n]+\ntarget = [^\n]+\nhelper = [^\n]+\n)bindings = \[[^\n]+\]'
        manifest, count = re.subn(pattern, lambda match, hook_id=hook_id: match.group(1) + "bindings = " + bindings[hook_id], manifest)
        if count != 1:
            raise Refused(f"Unexpected Punchy {hook_id} hook")

    runtime = entries["runtime.rs"].decode()
    upstream_start = "// Called only after a successful client-side interaction, including offhand."
    upstream_end = "fn phase_hand(hand: action::Hand) -> phases::Hand {"
    try:
        start = runtime.index(upstream_start)
        end = runtime.index(upstream_end, start)
        local = (REPO / "native-mods/punchy/mixins/punchy/runtime.rs").read_text()
        local_start = local.index("// Snapshot the game-dependent conditions at the injection site:")
        local_end = local.index(upstream_end, local_start)
    except ValueError as error:
        raise Refused("Unexpected Punchy remote-use state hook") from error
    runtime = runtime[:start] + local[local_start:local_end] + runtime[end:]

    helpers = REPO / "native-mods/punchy/mixins/punchy"
    entries["horizon-mixin.toml"] = manifest.encode()
    entries["runtime.rs"] = runtime.encode()
    entries["used.rs"] = (helpers / "used.rs").read_bytes()
    entries["used_attempt.rs"] = (helpers / "used_attempt.rs").read_bytes()
    return entries


def download(url, size, sha):
    allowed_url = (
        (url.startswith("https://github.com/") and "/releases/download/" in url)
        or url.startswith("https://dl.playhorizon.dev/mods/")
    )
    if not allowed_url or size > MAX_FILE:
        raise Refused(f"unexpected file {url} ({size} bytes)")
    request = urllib.request.Request(url, headers={"User-Agent": "starling-ios-native-build"})
    with urllib.request.urlopen(request, timeout=180) as response:
        data = response.read(MAX_FILE + 1)
    if len(data) != size or hashlib.sha256(data).hexdigest() != sha:
        raise Refused("its size or SHA-256 is not the registry's")
    return data


def version_of(bundle):
    """The `version` of a bundle's `[mod]` table (no TOML reader: any Python 3 runs this)."""
    text = (bundle / "horizon-mixin.toml").read_text(encoding="utf-8")
    table = re.search(r'(?ms)^\[mod\]\s*$(.*?)(?=^\[)', text + "\n[")
    found = table and re.search(r'(?m)^version\s*=\s*"([^"]*)"', table.group(1))
    return found.group(1) if found else "?"


def fetch(index, out, ids):
    registry = native(index)
    bundles = out / "bundles"
    shutil.rmtree(out, ignore_errors=True)
    bundles.mkdir(parents=True)
    report = {"fetched": [], "refused": []}
    ids = sorted(set(ids))
    hands = set(ids) & {"ans_beyond", "punchy", "punchy_pe", "actions_stuff_pe", "lively_hands"}
    if "punchy_pe" in hands:
        raise SystemExit("Legacy Punchy PE retired: choose punchy instead")
    # Ship the full hand-animation family in one IPA. These code mods are offered off by default
    # on iOS; the player can enable a single override in Mods. Punchy and A&B were already a
    # supported paired build, and Lively Hands can be compiled beside that pair without enabling
    # two render overrides at runtime.
    allowed_hands = {
        frozenset({"ans_beyond", "punchy"}),
        frozenset({"ans_beyond", "punchy", "lively_hands"}),
    }
    if len(hands) > 1 and frozenset(hands) not in allowed_hands:
        raise SystemExit("Conflicting hand animations: " + ", ".join(sorted(hands)))
    if len(ids) > MAX_MODS:
        raise SystemExit(f"{len(ids)} mods: at most {MAX_MODS} go in one build")
    local = REPO / "mods/horizon"
    pinned = {m["id"]: m for m in json.loads((local / "catalog.json").read_text())
              if m["route"] in ("bundle", "native-source")}
    for mod in ids:
        try:
            if not ID.match(mod):
                raise Refused("not a mod id")
            own = REPO / "native-mods" / mod / "mixins" / mod
            dest = bundles / mod
            # Never fall back to local Punchy forks, even if the upstream release fails.
            if mod == "punchy":
                file = {
                    "url": "https://github.com/MoonFvv/punchy-horizon/releases/download/v0.1.8/punchy-rust-preview-0.1.8.hnmod",
                    "size": 382737,
                    "sha256": "50099d91c6d2839d43fc62a6010197a921b880ef4ab79821403504f2de98e014",
                }
                import io
                data = download(file["url"], file["size"], file["sha256"])
                entries = read_bundle(io.BytesIO(data), mod)
                entries["geometry.rs"] = adapt_punchy_hand(entries["geometry.rs"])
                entries = adapt_punchy_remote_use(entries)
                version = {"version": "0.1.8"}
                project = {"name": "Punchy"}
            elif (own / "horizon-mixin.toml").is_file():
                shutil.copytree(own, dest, symlinks=False)
                report["fetched"].append({"id": mod, "version": version_of(dest), "from": "native-mods/"})
                continue
            elif mod in pinned:
                file = pinned[mod]
                archive = local / file["file"]
                version = file
                project = {}
                if archive.stat().st_size != file["size"] or hashlib.sha256(archive.read_bytes()).hexdigest() != file["sha256"]:
                    raise Refused("local bundle differs from mods/horizon/catalog.json")
                if file["route"] == "native-source":
                    entries = read_source_bundle(archive, mod, file["version"])
                    project = {"name": tomllib.loads(entries["horizon-mod.toml"].decode("utf-8")).get("name", mod)}
                else:
                    entries = read_bundle(archive, mod)
            else:
                if mod not in registry:
                    raise Refused(
                        f"not in native-mods/, and no older-format native mod of the registry for {GAME}"
                        " (a catalog mod goes in ios.yml's catalog_mods instead)"
                    )
                project, version = registry[mod]
                file = version["file"]
                data = download(file["url"], int(file["size"]), file["sha256"])
                archive = out / f".{mod}.hnmod"
                archive.write_bytes(data)
                try:
                    entries = read_bundle(archive, mod)
                finally:
                    archive.unlink()
            for rest, content in entries.items():
                target = dest / rest
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(content)
            report["fetched"].append({
                "id": mod,
                "version": version["version"],
                "name": project.get("name", mod),
                "from": file["url"] if mod == "punchy" else ("mods/horizon" if mod in pinned else "registry"),
                "sha256": file["sha256"],
            })
        except Refused as e:
            report["refused"].append({"id": mod, "why": str(e)})
        except OSError as e:
            report["refused"].append({"id": mod, "why": f"could not be fetched: {e}"})
    (out / "fetched.json").write_text(json.dumps(report, indent=1) + "\n", encoding="utf-8")
    return report


def info(out, commit):
    """What the game reads beside its program (game/mods.rs BUILD_INFO): the mods it was built with."""
    report = json.loads((out / "fetched.json").read_text(encoding="utf-8"))
    return {
        "commit": commit,
        "mods": [{"id": m["id"], "version": m["version"]} for m in report["fetched"]],
    }


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    command, *args = sys.argv[1:]
    if command == "fetch" and len(args) >= 3:
        index = json.loads(pathlib.Path(args[0]).read_text(encoding="utf-8"))
        report = fetch(index, pathlib.Path(args[1]), args[2:])
        print(json.dumps(report, indent=1))
        if report["refused"] or not report["fetched"]:
            for refused in report["refused"]:
                print(
                    "::error file=tools/ios_native_mods.py,line=1,title=Native mod fetch refused::"
                    f"{refused['id']}: {refused['why']}"
                )
            raise SystemExit(1)
    elif command == "info" and len(args) == 2:
        print(json.dumps(info(pathlib.Path(args[0]), args[1]), indent=1))
    elif command == "names" and len(args) == 1:
        mods = info(pathlib.Path(args[0]), "")["mods"]
        print(", ".join(f"{m['id']} {m['version']}" for m in mods))
    elif command == "list" and len(args) == 1:
        index = json.loads(pathlib.Path(args[0]).read_text(encoding="utf-8"))
        own = sorted(p.name for p in (REPO / "native-mods").iterdir() if (p / "mixins").is_dir())
        for mod in own:
            print(f"{mod}\tnative-mods/")
        for mod, (project, version) in sorted(native(index).items()):
            if mod not in own:
                summary = " ".join(str(project.get("summary", "")).split())
                print(f"{mod}\t{project.get('name', mod)} {version['version']}\t{summary}")
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
