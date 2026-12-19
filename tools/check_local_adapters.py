"""Offline checks for the import table, stored bits and game consumers. No builds."""
import json
import re
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CLIENT = ROOT / 'crates/horizon-client/src'


def check():
    launcher = (CLIENT / 'ha_launcher/portable.rs').read_text()
    settings = (ROOT / 'crates/horizon-client-render/src/extras.rs').read_text()
    section = settings.split('pub mod local {')[1].split('}')[0]
    bits = re.findall(r'pub const (\w+): u32 = 1 << (\d+);', section)
    assert len(set(int(n) for _, n in bits)) == len(bits)
    assert all(0 <= int(n) < 32 for _, n in bits)
    flags = {name for name, _ in bits}
    ui = launcher.split('const LOCAL_TOOLS:')[1].split('];')[0]
    toggles = re.findall(r'local::(\w+)', ui)
    hud = launcher.split('const BUILTIN_HUD:')[1].split('];')[0]
    builtin = re.findall(r'local::(\w+)', hud)
    assert set(toggles + builtin) == flags and len(toggles + builtin) == len(flags)
    table = launcher.split('const ADAPTERS:')[1].split('];')[0]
    assert set(re.findall(r'local::(\w+)', table)) == set(toggles)
    consumers = set()
    for path in (CLIENT / 'game').rglob('*.rs'):
        consumers.update(re.findall(r'(?:ios_tools|extras::local)::(\w+)', path.read_text()))
    assert consumers == flags, flags ^ consumers
    pairs = re.findall(r'\("(\w+)",\s*"([\d.]+)"\s*,', table)
    assert len(pairs) == len(set(pairs))
    for name, version in pairs:
        archive = ROOT / 'mods/horizon' / f'{name}-{version}.hnmod'
        if not archive.exists():
            archive = ROOT / 'packaging/ios/older-bundles' / archive.name
        if not archive.exists():
            metadata = json.loads((ROOT / 'packaging/ios/older-mods.json').read_text())
            assert metadata['mods'][name]['version'] == version
            print(f'{name} {version}: registry only')
            continue
        with zipfile.ZipFile(archive) as z:
            manifest = json.loads(z.read('horizon-native.json'))
            assert (manifest['id'], manifest['version']) == (name, version)
            assert z.testzip() is None
    print(f'{len(pairs)} matching versions, {len(flags)} switches with game consumers')


if __name__ == '__main__':
    check()
