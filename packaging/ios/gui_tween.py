"""Attach the mobile GUI Tween renderer to Starling's existing, zoomed HUD batches."""
from pathlib import Path
import sys


def replace(text, anchor, value):
    if text.count(anchor) != 1:
        raise ValueError(f'GUI Tween: expected exactly one {anchor!r}')
    return text.replace(anchor, value)


def adapt(game, hooks):
    anchor = 'let draws = hud_layout::hotbar_with_attack_side('
    game = replace(game, anchor, 'let mut draws = hud_layout::hotbar_with_attack_side(')
    anchor = '                    hud_layout::paint(batch, &g.gui.atlas, &draws);\n                    for d in &draws {'
    game = replace(game, anchor, '''                    gui_tween_mobile::hotbar(g, &mut draws);
                    let zoom_items = g.native_on("gui_tween") && gui_tween_mobile::enabled(g, "items");
''' + anchor)
    anchor = '                                g.draw_item(batch, stack, x as f32, y as f32);'
    game = replace(game, anchor, '''                                let first = batch.vertices.len();
''' + anchor + '''
                                if zoom_items {
                                    gui_tween_mobile::item(slot as usize, [x as f32 + 8., y as f32 + 8.], &mut batch.vertices[first..]);
                                }''')
    anchor = '        let drawn = (!canceled).then(|| draw(self, batch));'
    hooks = replace(hooks, anchor, '''        let first = batch.vertices.len();
''' + anchor + '''
        if let Some(vertices) = batch.vertices.get_mut(first..) {
            crate::game::gui_tween_mobile::layer(self, layer, vertices);
        }''')
    return game, hooks


if __name__ == '__main__':
    src = Path(sys.argv[1]) / 'crates/horizon-client/src'
    paths = [src / 'game.rs', src / 'game/native_hooks/shared.rs']
    for path, text in zip(paths, adapt(*(p.read_text() for p in paths)), strict=True):
        path.write_text(text)
