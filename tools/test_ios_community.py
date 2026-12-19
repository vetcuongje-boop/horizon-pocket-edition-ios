import hashlib
import io
import tomllib
import unittest
from pathlib import Path
from unittest.mock import patch

from tools import ios_community as community
from tools import ios_native_sdk as sdk


class CommunityTests(unittest.TestCase):
    def test_build_325_player_and_entity_adapters(self):
        from tools.ios_native_sdk_ports import adapt_for_ios
        files = {
            'horizon-mod.toml': b'id="iceandfire_rust"\nversion="2.1.13-horizon.2"',
            'src/lib.rs': b'GuiEntity::existing(entity)',
            'src/creature/siren.rs': (b'p.set_velocity(host, nv); t.set_velocity(host, nv); '
                                      b'host.block_states().is_solid_render(s)'),
        }
        result = adapt_for_ios(files)
        src = result['src/creature/siren.rs']
        self.assertIn(b'crate::ios_player_motion(host, p, nv)', src)
        self.assertIn(b't.set_velocity(host, nv)', src)
        self.assertIn(b'level.block_shape(host, s, pos,', src)
        self.assertIn(b'GuiEntity::Existing(entity)', result['src/lib.rs'])
        self.assertIn(b'target[i] - current[i]', result['src/lib.rs'])
        self.assertEqual(adapt_for_ios(result), result)

    def test_build_325_block_identifier(self):
        from tools.ios_native_sdk_ports import adapt_for_ios
        path = 'src/client_ui.rs'
        files = {
            'horizon-mod.toml': b'id="building_generator"\nversion="0.8.0"',
            path: b'for ident in entries {\n                if host.item_key(&ident).is_some()',
        }
        self.assertIn(b'Identifier::parse(&key.id(&*host))', adapt_for_ios(files)[path])

    def test_build_324_sdk_fallbacks(self):
        from tools.ios_native_sdk_ports import adapt_for_ios
        for project, version, source, expected in (
            ('cpm_horizon', '0.4.1', b'!host.native_corner_shown(Corner::TopLeft)', b'host.hud_mode()'),
            ('iceandfire_rust', '2.1.13-horizon.2', b'mob.set_wanted_position(host, at, 1.0)', b'mob.move_to('),
            ('iceandfire_rust', '2.1.13-horizon.2', b'mob.set_ai_paused(host, true)', b'mob.stop(host)'),
        ):
            files = {'horizon-mod.toml': f'id="{project}"\nversion="{version}"'.encode(),
                     'src/lib.rs': source}
            result = adapt_for_ios(files)
            self.assertIn(expected, result['src/lib.rs'])
            self.assertEqual(files['src/lib.rs'], source)
            self.assertEqual(adapt_for_ios(result), result)

    def test_reject_changed_archive_before_extraction(self):
        key = 'musica@1.16.0'
        with patch('urllib.request.urlopen', return_value=io.BytesIO(b'not upstream')):
            with self.assertRaisesRegex(ValueError, 'digest mismatch'):
                community.sdk_files(key, sdk.members)

    def test_musica_converts_only_pinned_source(self):
        key = 'musica@1.16.0'
        pin = dict(community.PINS[key])
        pin.update(size=3, sha256=hashlib.sha256(b'zip').hexdigest())
        prefix = 'show-the-lyrics-horizon-' + pin['commit'] + '/'
        files = {prefix + 'horizon-mod.toml': b'id = "musica"',
                 prefix + 'src/lib.rs': b'lib', prefix + '.github/test': b'ignore',
                 prefix + 'MiMusica.zip': b'ignore', 'wrong-root/src/lib.rs': b'bad'}
        with patch.dict(community.PINS, {key: pin}), patch(
                'urllib.request.urlopen', return_value=io.BytesIO(b'zip')):
            result = community.sdk_files(key, lambda _: files)
        self.assertEqual(set(result), {'src/lib.rs', 'horizon-mod.toml'})
        self.assertEqual(result['src/lib.rs'], b'lib')
        self.assertEqual(tomllib.loads(result['horizon-mod.toml'].decode())['native']['game'], '26.3')

    def test_mobile_helpers_exist(self):
        for name in ('gui_tween', 'shooting_star'):
            folder = Path(__file__).resolve().parents[1] / 'native-mods' / name / 'mixins' / name
            manifest = tomllib.loads((folder / 'horizon-mixin.toml').read_text())
            self.assertEqual(manifest['mod']['id'], name)
            for injection in manifest['injection']:
                self.assertTrue((folder / injection['helper']).is_file())
            for module in manifest['module']:
                self.assertTrue((folder / module['source']).is_file())

    def test_shared_catalog(self):
        import json
        from tools import ios_native_mods
        folder = Path(__file__).resolve().parents[1] / 'mods/horizon'
        projects = json.loads((folder / 'community.json').read_text())['projects']
        by_id = {p['id']: p for p in projects}
        self.assertEqual(len(by_id), len(projects))
        for key in community.PINS:
            name, version = key.split('@')
            self.assertEqual(by_id[name]['versions'][0]['version'], version)
        for name in ('gui_tween', 'shooting_star', 'ans_beyond'):
            file = by_id[name]['versions'][0]['file']
            path = folder / file['name']
            self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), file['sha256'])
            self.assertIn('horizon-mixin.toml', ios_native_mods.read_bundle(path, name))
        shaders = {p['id'] for p in json.loads(sdk.BUNDLED_INDEX.read_text())['projects']
                   if p['kind'] in ('shader', 'shaderpack')}
        self.assertTrue(shaders.union({'eclipse_horizon', 'eclipse_fidelity', 'eclipse_grass'}) <= by_id.keys())
