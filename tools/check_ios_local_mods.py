"""Offline sanity checks for the iOS package mirror; never compile or run mod code."""
import hashlib
import json
import tomllib
import zipfile
from pathlib import Path

import ios_native_mods as legacy
import ios_native_sdk as sdk

ROOT = Path(__file__).resolve().parents[1]
MIRROR = ROOT / 'mods/horizon'
IOS = ROOT / 'packaging/ios'


def check():
    files = json.loads((MIRROR / 'catalog.json').read_text())
    assert len({m['file'] for m in files}) == len(files)
    for entry in files:
        path = MIRROR / entry['file']
        assert path.parent == MIRROR and path.is_file(), path
        data = path.read_bytes()
        assert len(data) == entry['size'], path
        assert hashlib.sha256(data).hexdigest() == entry['sha256'], path
        assert (ROOT / entry['source']).read_bytes() == data, path
        with zipfile.ZipFile(path) as package:
            assert package.testzip() is None, path
        route = entry['route']
        if route not in ('bundle', 'sdk', 'native-source'):
            continue
        name, version = entry['id'], entry['version']
        if route == 'bundle':
            entries = legacy.read_bundle(path, name)
            source = tomllib.loads(entries['horizon-mixin.toml'].decode())
            with zipfile.ZipFile(path) as package:
                manifest = json.loads(package.read('horizon-native.json'))
            assert source['compatibility']['horizon_revision'] == manifest['horizon'], name
            assert source['mod']['id'] == name and source['mod']['version'] == version, name
            assert json.loads((IOS / 'older-mods.json').read_text())['mods'][name]['version'] == version
            index = 'older-catalog.json'
        elif route == 'native-source':
            entries = legacy.read_source_bundle(path, name, version)
            manifest = tomllib.loads(entries['horizon-mod.toml'].decode())
            assert manifest['id'] == name and manifest['version'] == version, name
            if name == 'spatial_gui':
                targets = {row.get('target') for row in manifest.get('native', {}).get('mixin', [])}
                assert "horizon_client::game::Game<'_>::hud" in targets, targets
                assert "horizon_client::game::Game<'_>::hud_into" not in targets, targets
            if name == 'gyro':
                injections = manifest.get('native', {}).get('mixin', [])
                pitch = [row for row in injections if row.get('id') == 'invert-y']
                assert len(pitch) == 1, pitch
                assert pitch[0]['target'] == 'horizon_client::game::perspective::player_turn_pitch', pitch
                assert pitch[0]['require'] == 1 and pitch[0]['ordinal'] == 0, pitch
                perspective = (ROOT / 'crates/horizon-client/src/game/interface/perspective.rs').read_text()
                assert 'pub(super) fn player_turn_pitch(value: f64) -> f64' in perspective
                assert 'let yo = player_turn_pitch(yo);' in perspective
            assert json.loads((IOS / 'older-mods.json').read_text())['mods'][name]['version'] == version, name
            index = 'older-catalog.json'
        else:
            raw = sdk.package_bytes(sdk.BUNDLED_INDEX, name, version)
            assert raw == data
            plan = sdk.plan(sdk.adapt_for_ios(sdk.rebase_manifest_root(sdk.members(raw))))
            assert (plan['id'], plan['version']) == (name, version)
            assert json.loads((IOS / 'catalog-buildable.json').read_text())['mods'][name] == version
            index = 'local-sdk.json'
        projects = json.loads((IOS / 'registry' / index).read_text())['projects']
        project, = [p for p in projects if p['id'] == name]
        release = project['versions'][0]
        assert release['version'] == version
        for k in ['sha256', 'size']:
            assert release['file'][k] == entry[k], path
        if route == 'native-source':
            with zipfile.ZipFile(path) as package:
                lang_paths = [n for n in package.namelist() if n.endswith('/lang/vi_vn.json')]
                assert len(lang_paths) == 1, (name, lang_paths)
                vi = json.loads(package.read(lang_paths[0]).decode('utf-8'))
                if name != 'gyro':
                    en_path = lang_paths[0].replace('vi_vn', 'en_us')
                    en = json.loads(package.read(en_path).decode('utf-8'))
                    assert set(vi) == set(en), (name, 'locale keys differ')
                    assert all(isinstance(value, str) and value.strip() for value in vi.values()), name
            print(route, name, version, f'{len(vi)} Vietnamese strings')
        else:
            print(route, name, version)
    older_mods = json.loads((IOS / 'older-mods.json').read_text())['mods']
    older_projects = json.loads((IOS / 'registry/older-catalog.json').read_text())['projects']
    assert not {'block_debris', 'punchy', 'punchy_pe'} & set(older_mods)
    assert not {'block_debris', 'punchy', 'punchy_pe'} & {p['id'] for p in older_projects}
    assert not any('block_debris' in p['file'] or 'punchy' in p['file'] for p in files)
    sdk_projects = json.loads((IOS / 'registry/local-sdk.json').read_text())['projects']
    for project in older_projects + sdk_projects:
        assert all(project.get(k) for k in ('name_vi', 'summary_vi', 'description_vi')), project['id']
    community = json.loads((MIRROR / 'community.json').read_text())['projects']
    for project in community:
        assert project.get('name_vi'), project['id']
        if project.get('summary'):
            assert project.get('summary_vi'), project['id']
        if project.get('description'):
            assert project.get('description_vi'), project['id']
    punchy, = [p for p in community if p['id'] == 'punchy']
    assert [v['version'] for v in punchy['versions']] == ['0.1.8']
    ans, = [p for p in community if p['id'] == 'ans_beyond']
    assets, = [p for p in community if p['id'] == 'ans_animation_resources']
    musica, = [p for p in community if p['id'] == 'musica']
    assert ans['versions'][0]['version'] == '1.0.0'
    assert assets['versions'][0]['version'] == '1.2.0'
    assert musica['versions'][0]['version'] == '1.16.0'
    assert not any(p.get('id') == 'musica' and p.get('route') == 'wasm' for p in files)
    print(len(files), 'archives verified; Block Debris/legacy Punchy/old Wasm Musica absent; Punchy 0.1.8, Musica 1.16.0 and A&B 1.2.0 retained')


if __name__ == '__main__':
    check()
