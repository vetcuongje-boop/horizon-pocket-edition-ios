"""Auditable source pins for community builds. Never execute upstream installers."""
import hashlib
import json
import urllib.request
from pathlib import Path

PINS = json.loads(Path(__file__).with_name('ios_community.json').read_text())


def source(key, members):
    pin = PINS[key]
    if 'local' in pin:
        data = (Path(__file__).resolve().parents[1] / pin['local']).read_bytes()
        if len(data) != pin['size'] or hashlib.sha256(data).hexdigest() != pin['sha256']:
            raise ValueError(f'{key}: local source digest mismatch')
        return members(data)
    url = f"https://codeload.github.com/{pin['repo']}/zip/{pin['commit']}"
    with urllib.request.urlopen(url, timeout=120) as response:
        data = response.read(pin['size'] + 1)
    if len(data) != pin['size'] or hashlib.sha256(data).hexdigest() != pin['sha256']:
        raise ValueError(f'{key}: upstream source digest mismatch')
    prefix = pin['repo'].split('/')[1] + '-' + pin['commit'] + '/'
    return {k.removeprefix(prefix): v for k, v in members(data).items() if k.startswith(prefix)}


def sdk_files(key, members):
    files = source(key, members)
    prefix = 'cpm_horizon/' if key.startswith('cpm_horizon@') else ''
    if key.startswith('voicechat_client@'):
        prefix = 'client/'
    package = {}
    for path, data in files.items():
        if not path.startswith(prefix):
            continue
        name = path.removeprefix(prefix)
        if name in ('Cargo.toml', 'horizon-mod.toml', 'icon.png') or name.startswith(
            ('assets/', 'src/', 'data/', 'LICENSE', 'NOTICE')
        ):
            package[name] = data
    if key.startswith('musica@'):
        # Source checkout has the SDK pin in Cargo metadata, unlike a packaged .hmod.
        package['horizon-mod.toml'] += b'\n[native]\ngame = "26.3"\nhorizon = "7ec3f5b46c2cd06bff377e8080bffef3e7edff19"\n'
    return package
