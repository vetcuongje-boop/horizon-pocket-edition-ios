"""Connect A&B's model replacement to Starling's current entity render pass."""
from pathlib import Path
import sys


def adapt(text):
    listen = 'FRAME.with_borrow(|frame| frame.listened)'
    fallback = '        if !canceled {\n            return Some(hidden);'
    if text.count(listen) != 1 or text.count(fallback) != 1:
        raise ValueError('A&B: expected one entity listener and one vanilla fallback')
    text = text.replace(listen, listen + ' || self.native_on(super::ans_beyond::ID)')
    return text.replace(fallback, '''        if !canceled && self.native_on(super::ans_beyond::ID) {
            let before = out.len();
            let mut drawn = false;
            self.mod_entity_draw(mob, local, partial, camera, light, out, |render, draw| {
                if who.is_some() {
                    super::ans_beyond::draw_player(self, render, local, draw, &mut drawn);
                } else {
                    super::ans_beyond::draw_mob(self, render, draw, &mut drawn);
                }
            });
            // Never hide vanilla for a missing content pack or a failed pose.
            if drawn && out.len() > before {
                return None;
            }
            out.truncate(before);
        }
''' + fallback)


if __name__ == '__main__':
    path = Path(sys.argv[1]) / 'crates/horizon-client/src/game/modding/native_mob_draw.rs'
    path.write_text(adapt(path.read_text()))
