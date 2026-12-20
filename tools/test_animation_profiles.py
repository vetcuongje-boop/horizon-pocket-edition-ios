import pathlib
import tempfile
import unittest
from unittest.mock import patch

import ios_native_mods as mods


class AnimationProfiles(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.out = pathlib.Path(tmp.name) / 'native'

    def fetch(self, *ids):
        return mods.fetch({'projects': []}, self.out, ids)

    def test_exclusive(self):
        for other in ('lively_hands', 'actions_stuff_pe'):
            with self.assertRaisesRegex(SystemExit, 'Conflicting'):
                self.fetch('ans_beyond', other)
        with self.assertRaisesRegex(SystemExit, 'retired'):
            self.fetch('punchy_pe')

    def test_dual_animation_reaches_verified_download(self):
        with patch.object(mods, 'download', side_effect=mods.Refused('offline')) as get:
            report = self.fetch('punchy', 'ans_beyond')
            get.assert_called_once()
            self.assertEqual(report['fetched'][0]['id'], 'ans_beyond')
            self.assertEqual(report['refused'][0]['id'], 'punchy')

    def test_full_hand_animation_family_can_be_bundled_together(self):
        with patch.object(mods, 'download', side_effect=mods.Refused('offline')):
            report = self.fetch('punchy', 'ans_beyond', 'lively_hands')
        self.assertEqual([item['id'] for item in report['fetched']], ['ans_beyond', 'lively_hands'])
        self.assertEqual([item['id'] for item in report['refused']], ['punchy'])

    def test_actions(self):
        self.fetch('ans_beyond')
        bundles = self.out / 'bundles'
        self.assertEqual(list(bundles.iterdir()), [bundles / 'ans_beyond'])
        self.assertTrue((bundles / 'ans_beyond/engine/src/lib.rs').exists())

    def test_build_326_render_api(self):
        import re
        import tomllib
        root = pathlib.Path(__file__).resolve().parents[1]
        bundle = root / 'native-mods/ans_beyond/mixins/ans_beyond'
        glue = (bundle / 'glue.rs').read_text()
        draw = (root / 'crates/horizon-client/src/game/modding/native_block_entity_draw.rs').read_text()
        for method in set(re.findall(r'game\.(native_draw_\w+)\(', glue)):
            self.assertIn(f'pub(super) fn {method}(', draw)
        self.assertNotRegex(glue, r'\bdraw\.(light|rotate_about|push|pop|translate|scale)\b')
        self.assertNotRegex(glue, r'\.extra\.(armor|blocking)\b')
        self.assertEqual(glue.count('.and_then(|p| p.glint)'), 2)
        manifest = tomllib.loads((bundle / 'horizon-mixin.toml').read_text())
        hands = next(i for i in manifest['injection'] if i['id'] == 'hands')
        # Evaluate hand_geometry_impl before borrowing self for the RETURN hook.
        self.assertEqual(hands['bindings'][0]['value'], '$value')
        self.assertRegex((bundle / 'hands.rs').read_text(), r'fn ans_beyond_hands\(\s*value:')
        star = root / 'native-mods/shooting_star/mixins/shooting_star/mobile.rs'
        self.assertIn('world.block(x, y, z).0 != 0', star.read_text())

    def test_no_punchy_fallback(self):
        with patch.object(mods, 'download', side_effect=mods.Refused('bad digest')) as get:
            self.assertEqual(self.fetch('punchy')['refused'][0]['why'], 'bad digest')
            self.assertIn('/v0.1.8/', get.call_args.args[0])
            self.assertFalse((self.out / 'bundles/punchy').exists())

    def test_starling_entity_pass(self):
        import runpy
        import tomllib
        root = pathlib.Path(__file__).resolve().parents[1]
        adapt = runpy.run_path(str(root / 'packaging/ios/ans_render.py'))['adapt']
        source = root / 'crates/horizon-client/src/game/modding/native_mob_draw.rs'
        text = adapt(source.read_text())
        self.assertLess(text.index('self.native_render_player_pre'), text.index('ans_beyond::draw_player'))
        self.assertIn('if drawn && out.len() > before', text)
        self.assertIn('ans_beyond::draw_mob', text)
        with self.assertRaises(ValueError):
            adapt('unknown renderer')
        bundle = root / 'native-mods/ans_beyond/mixins/ans_beyond'
        manifest = tomllib.loads((bundle / 'horizon-mixin.toml').read_text())
        retired = {'mob_submit', 'player_submit', 'player_render_listened'}
        for item in manifest['injection']:
            self.assertNotIn(item.get('hook'), retired)
            self.assertTrue((bundle / item['helper']).is_file())


class MobileHud(unittest.TestCase):
    def test_stage_hud(self):
        import runpy
        root = pathlib.Path(__file__).resolve().parents[1]
        adapt = runpy.run_path(str(root / 'packaging/ios/gui_tween.py'))['adapt']
        src = root / 'crates/horizon-client/src'
        game, hooks = adapt((src / 'game.rs').read_text(), (src / 'game/native_hooks/shared.rs').read_text())
        self.assertIn('gui_tween_mobile::hotbar(g, &mut draws)', game)
        self.assertIn('gui_tween_mobile::item(slot', game)
        self.assertLess(hooks.index('gui_tween_mobile::layer'), hooks.index('self.native_gui_layer_post(layer, batch)'))
        self.assertEqual(adapt(game, hooks), (game, hooks))
