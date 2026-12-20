Starling touch port of https://github.com/bartekchomik26-dotcom/ActionsAndRust/tree/mod2
(MIT, see LICENSE and CREDITS.md). The native mod is the 1.0.0 runtime; the
upstream 1.2.0 release asset is separate animation content, not a new native
manifest.

On iOS, enabling `ans_beyond` automatically fetches the pinned 1.2.0 content,
converts it to a resource pack, selects it, and reloads resources. It remains a
normal entry under Resource Packs, so players can inspect or disable it there;
disabling the native mod does not delete the pack. Without that content, the
runtime has no models or animations to draw.

Options > Mods exposes held items and arm following without requiring K. The
Starling port uses the original pack's models, textures and animation data with
its native runtime. Build with `ans_beyond` alongside Punchy if both are wanted;
only one first-person animation override can be active at a time.
