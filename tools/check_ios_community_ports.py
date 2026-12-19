"""Preflight pinned SDK build copies against known incompatible API calls and hook names."""
import re
from pathlib import Path

import ios_community
import ios_native_sdk as sdk
from ios_native_sdk_ports import adapt_for_ios


def check():
    hooks = Path(__file__).resolve().parents[1] / 'crates/horizon-mod-vocab/src/hooks'
    declared = set(re.findall(r'fn (\w+)\(', '\n'.join(p.read_text() for p in hooks.glob('*.rs'))))
    missing = []
    for key in ios_community.PINS:
        package = adapt_for_ios(ios_community.sdk_files(key, sdk.members))
        sdk.plan(package)
        # A second pass must not inject duplicate Rust helpers. Check the actual
        # pinned sources, not just reduced fixtures for individual replacements.
        if adapt_for_ios(package) != package:
            missing.append(f'{key}: SDK adaptation is not idempotent')
        if key.startswith('musica@'):
            source = package['src/lib.rs']
            for marker in (b'SettingSpec::toggle("external_audio"', b'if external { None } else { host.play_local_sound',
                           b'start: external.then', b'if p.external { return; }', b'"lyrics pause" =>',
                           b'player.now.as_mut().filter(|p| p.external)', b'lock(&self.menu).opened()'):
                if marker not in source:
                    missing.append(f'{key}: missing external lyrics or original UI adapter: {marker!r}')
        if key.startswith('gliders@'):
            if (b'mod horizon_pe_typed_payloads' not in package['src/lib.rs']
                    or b'token.send(host, peer, notice)' not in package['src/server.rs']
                    or b'host.set_local_player_velocity(next)' not in package['src/client.rs']):
                missing.append(f'{key}: missing glide transport or movement adapter')
        if key.startswith('voicechat_client@'):
            hooks_src = package['src/horizon.rs']
            if not all(item in hooks_src for item in (b'== "svc"', b'ios_menu && !onboarding', b'any || ios_menu')):
                missing.append(f'{key}: touch command must open setup and normal menu')
        if key.startswith('iceandfire_rust@'):
            motion = package['src/lib.rs'].count(b'fn ios_player_motion(')
            if motion != 1:
                missing.append(f'{key}: expected one player motion adapter, got {motion}')
        if key.startswith('building_generator@'):
            picker = package['src/client_ui.rs']
            if b'host.block_keys()' not in picker or b'Identifier::parse(&key.id(&*host))' not in picker:
                missing.append(f'{key}: missing typed block picker adapter')
        for name, data in package.items():
            if not name.endswith('.rs'):
                continue
            source = data.decode()
            if key.startswith('iceandfire_rust@'):
                for obsolete in re.findall(r'GuiEntity::existing\(|\.is_solid_render\(|\b(?:p|player)\.set_velocity\(', source):
                    missing.append(f'{key}/{name}: obsolete API {obsolete}')
            if key.startswith('building_generator@') and 'let ident = key.id(&*host);\n                if host.item_key(&ident)' in source:
                missing.append(f'{key}/{name}: item_key expects an Identifier, not a String')
            for hook in re.findall(r'fn (\w+)\(&self,[^\n]+Event\b', source):
                if hook not in declared:
                    missing.append(f'{key}/{name}: unsupported hook {hook}')
            for call in re.findall(
                r'\.(native_corner_shown|set_ai_paused|ai_paused|set_wanted_position|'
                r'registry_entries|registry_entry|registry_entry_in_tag|fill_gradient|'
                r'all_keybinds|set_keybind|push_clip|pop_clip|blur_behind|request_screenshot)\(', source
            ):
                missing.append(f'{key}/{name}: unsupported method {call}')
        print(f'{key}: planned {len(package)} files')
    if missing:
        raise SystemExit('\n'.join(missing))


if __name__ == '__main__':
    check()
