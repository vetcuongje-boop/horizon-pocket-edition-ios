"""Attach the mobile GUI Tween renderer to Starling's existing, zoomed HUD batches.

The iOS source may already carry the Raised HUD adaptation when this staging patch is applied;
keep both transformations and make this adapter safe to re-run on either source shape.
"""
from pathlib import Path
import sys


def replace(text, anchor, value):
    if text.count(anchor) != 1:
        raise ValueError(f'GUI Tween: expected exactly one {anchor!r}')
    return text.replace(anchor, value, 1)


def adapt(game, hooks):
    plain = 'let draws = hud_layout::hotbar_with_attack_side('
    mutable = 'let mut draws = hud_layout::hotbar_with_attack_side('
    if plain in game:
        game = replace(game, plain, mutable)
    elif game.count(mutable) != 1:
        raise ValueError('GUI Tween: expected one hotbar layout (mutable or plain)')

    hotbar_marker = 'gui_tween_mobile::hotbar(g, &mut draws);'
    if hotbar_marker not in game:
        injection = '''                    gui_tween_mobile::hotbar(g, &mut draws);
                    let zoom_items = g.native_on("gui_tween") && gui_tween_mobile::enabled(g, "items");
'''
        raised = '                    g.raised_mend_hotbar(&mut draws);\n'
        paint = '                    hud_layout::paint(batch, &g.gui.atlas, &draws);\n'
        if raised in game:
            game = replace(game, raised, injection + raised)
        else:
            game = replace(game, paint, injection + paint)
    elif 'let zoom_items =' not in game:
        raise ValueError('GUI Tween: mobile hotbar hook exists without its zoom state')

    item_marker = 'gui_tween_mobile::item(slot as usize'
    if item_marker not in game:
        anchor = '                                g.draw_item(batch, stack, x as f32, y as f32);'
        game = replace(game, anchor, '''                                let first = batch.vertices.len();
''' + anchor + '''
                                if zoom_items {
                                    gui_tween_mobile::item(slot as usize, [x as f32 + 8., y as f32 + 8.], &mut batch.vertices[first..]);
                                }''')

    layer_marker = 'crate::game::gui_tween_mobile::layer(self, layer, vertices);'
    if layer_marker not in hooks:
        old_draw = '        let drawn = (!canceled).then(|| draw(self, batch));'
        raised_draw = '        let drawn = (!canceled).then(|| match horizon_client::raised::layer_of(layer) {'
        layer_hook = '''        if let Some(vertices) = batch.vertices.get_mut(first..) {
            crate::game::gui_tween_mobile::layer(self, layer, vertices);
        }
'''
        if old_draw in hooks:
            hooks = replace(hooks, old_draw, '''        let first = batch.vertices.len();
''' + old_draw + '\n' + layer_hook.rstrip())
        elif raised_draw in hooks:
            hooks = replace(hooks, raised_draw, '''        let first = batch.vertices.len();
''' + raised_draw)
            post = '''        self.native_gui_layer_post(layer, batch);
        self.native_gui_layer_post_old(layer, batch);
        drawn
'''
            hooks = replace(hooks, post, layer_hook + post)
        else:
            raise ValueError('GUI Tween: expected the vanilla or Raised GUI layer draw path')
    return game, hooks


if __name__ == '__main__':
    src = Path(sys.argv[1]) / 'crates/horizon-client/src'
    paths = [src / 'game.rs', src / 'game/native_hooks/shared.rs']
    for path, text in zip(paths, adapt(*(p.read_text() for p in paths)), strict=True):
        path.write_text(text, encoding='utf-8')
