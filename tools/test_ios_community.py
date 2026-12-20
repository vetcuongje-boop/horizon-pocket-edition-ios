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
        self.assertIn(b'host.block_states().is_solid_render(s)', src)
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
            ('cpm_horizon', '0.4.1', b'!host.native_corner_shown(Corner::TopLeft)', b'!host.native_corner_shown(Corner::TopLeft)'),
            ('iceandfire_rust', '2.1.13-horizon.2', b'mob.set_wanted_position(host, at, 1.0)', b'mob.move_to('),
            ('iceandfire_rust', '2.1.13-horizon.2', b'mob.set_ai_paused(host, true)', b'mob.stop(host)'),
        ):
            files = {'horizon-mod.toml': f'id="{project}"\nversion="{version}"'.encode(),
                     'src/lib.rs': source}
            result = adapt_for_ios(files)
            self.assertIn(expected, result['src/lib.rs'])
            self.assertEqual(files['src/lib.rs'], source)
            self.assertEqual(adapt_for_ios(result), result)

    def test_runtime_manifest_preserves_identity_and_attribution(self):
        for key, extra in [('musica@1.16.0', b''),
                           ('gliders@0.1.3', b'ported_from = { id = "vc_gliders" }\n')]:
            name, version = key.split('@')
            raw = (f'id = "{name}"\nversion = "{version}"\n'.encode() + extra
                   + b'[native]\ngame = "26.3"\n')
            fixed = sdk.runtime_manifest(key, raw)
            parsed = tomllib.loads(fixed.decode())
            self.assertEqual((parsed['id'], parsed['version']), (name, version))
            self.assertEqual(sdk.runtime_manifest(key, fixed), fixed)
            self.assertEqual(sdk.runtime_manifest('unrelated@1.0', raw), raw)
            if extra:
                self.assertNotIn('ported_from', parsed)
                self.assertIn(b'# ' + extra, fixed)
            else:
                self.assertRegex(parsed['native']['mixins'], r'^[a-f0-9]{40}$')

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

    def test_punchy_018_hand_adapter_uses_current_spear_pose(self):
        from tools.ios_native_mods import adapt_punchy_hand
        source = b'''use super::*;
fn render(game: &mut crate::game::Game<'_>, alpha: f64) {
    let a = alpha as f32;
    // FirstPersonHandsAndItemsRenderer
        let mut canceled = false;
        // stale upstream callback
        // The main hand on its arm
        game.first_person_arm(left, m, packed, &mut out);
        game.first_person_arm(left, m, packed, &mut out);
        let spear = using
            .then(|| horizon_client::spear::Kinetic::of(&stack.item))
            .flatten()
            .map(|kinetic| ItemPose::Spear {
                kinetic,
                time_held: ticks_used,
                ticks_since_hit: game.kinetic_hit_ticks(a),
            });
}
'''
        adapted = adapt_punchy_hand(source).decode()
        self.assertIn('item_use::ItemUseState::Spear(timing)', adapted)
        self.assertIn('timing,', adapted)
        self.assertNotIn('ItemPose::Spear {\n                kinetic,', adapted)
        self.assertEqual(adapted.count('game.first_person_arm(left, m, packed, a, &mut out);'), 2)

    def test_punchy_remote_use_hooks_use_explicit_mutable_reborrows(self):
        folder = Path(__file__).resolve().parents[1] / 'native-mods/punchy/mixins/punchy'
        manifest = tomllib.loads((folder / 'horizon-mixin.toml').read_text())
        hooks = {hook['id']: hook for hook in manifest['injection']}
        for hook_id in ('use_item_attempt', 'successful_use_item_on', 'successful_use_entity'):
            bindings = hooks[hook_id]['bindings']
            self.assertTrue(any(binding['name'] == 'game' and '&mut crate::game::Game' in binding['ty']
                                and binding['value'] == '&mut *self' for binding in bindings), hook_id)
            self.assertFalse(any(binding['value'].startswith('self.') or 'enabled(' in binding['value']
                                 for binding in bindings), hook_id)
        self.assertIn('crate::game::punchy::used(game, hand, value)', (folder / 'used.rs').read_text())
        self.assertIn('crate::game::punchy::used(game, hand, true)', (folder / 'used_attempt.rs').read_text())
        remote = (Path(__file__).resolve().parents[1] /
                  'crates/horizon-client/src/game/network/remote/interaction_prediction.rs').read_text()
        self.assertIn('let result = self.predict_remote_use_entity(hand);\n        result', remote)
        self.assertIn('let result = self.predict_remote_use_item_on(hand);\n        result', remote)

    def test_punchy_upstream_bundle_gets_remote_use_snapshot_patch(self):
        from tools.ios_native_mods import adapt_punchy_remote_use, read_bundle
        root = Path(__file__).resolve().parents[1]
        bundle = root / 'mods/horizon/punchy-0.1.9.hnmod'
        entries = read_bundle(bundle, 'punchy')
        adapted = adapt_punchy_remote_use(entries)
        manifest = tomllib.loads(adapted['horizon-mixin.toml'].decode())
        hooks = {hook['id']: hook for hook in manifest['injection']}
        for hook_id in ('use_item_attempt', 'successful_use_item_on', 'successful_use_entity'):
            bindings = hooks[hook_id]['bindings']
            self.assertTrue(any(binding['name'] == 'game' and '&mut crate::game::Game' in binding['ty']
                                and binding['value'] == '&mut *self' for binding in bindings), hook_id)
        self.assertIn('used_state', adapted['runtime.rs'].decode())
        self.assertIn('crate::game::punchy::used(game, hand, value)', adapted['used.rs'].decode())
        self.assertIn('crate::game::punchy::used(game, hand, true)', adapted['used_attempt.rs'].decode())

        # The selected 0.1.8 release has a RETURN hook, unlike the local 0.1.9 fixture.
        legacy = read_bundle(bundle, 'punchy')
        legacy['horizon-mixin.toml'] = b'''[[injection]]
id = "successful_use_item"
kind = "RETURN"
target = "horizon_client::game::remote::Game<'_>::remote_use_item"
helper = "used.rs"
bindings = [{ name="game", ty="&crate::game::Game<'_>", value="&*self" },{ name="hand", ty="horizon_client::first_person::Hand", value="hand" },{ name="value", ty="bool", value="$value" }]

[[injection]]
id = "successful_use_item_on"
kind = "RETURN"
target = "horizon_client::game::remote::Game<'_>::remote_use_item_on"
helper = "used.rs"
bindings = [{ name="game", ty="&crate::game::Game<'_>", value="&*self" },{ name="hand", ty="horizon_client::first_person::Hand", value="hand" },{ name="value", ty="bool", value="$value" }]

[[injection]]
id = "successful_use_entity"
kind = "RETURN"
target = "horizon_client::game::remote::Game<'_>::remote_use_entity"
helper = "used.rs"
bindings = [{ name="game", ty="&crate::game::Game<'_>", value="&*self" },{ name="hand", ty="horizon_client::first_person::Hand", value="hand" },{ name="value", ty="bool", value="$value" }]
'''
        legacy = adapt_punchy_remote_use(legacy)
        legacy_hooks = {hook['id']: hook for hook in
                        tomllib.loads(legacy['horizon-mixin.toml'].decode())['injection']}
        self.assertEqual(legacy_hooks['use_item_attempt']['kind'], 'HEAD')
        self.assertEqual(legacy_hooks['use_item_attempt']['helper'], 'used_attempt.rs')
        self.assertEqual(legacy_hooks['use_item_attempt']['target'],
                         "horizon_client::game::remote::Game<'_>::remote_use_item")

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
