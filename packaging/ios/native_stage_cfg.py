#!/usr/bin/env python3
"""Android-only statements taken out of the game files the mods hook, in a build's copy.

    native_stage_cfg.py SOURCE MODS

Run by native_stage.sh on its copy of the source (never the checkout), after native_mod_adapt.py
has pointed the mods' targets at where things are. horizon-mixins refuses to hook a function whose
body has a conditional attribute it cannot resolve (E_UNSUPPORTED_CFG): since Starling's wardrobe
(2026-11-18) the Options screen's `draw_options` has one,

    #[cfg(target_os = "android")]
    self.draw_wardrobe_preview(batch);

and Better Dynamic Lights hooks it. What native_stage.sh leaves is built for iOS (ios.yml) or
checked for the desktop (native-mods-check.yml), never for Android, so such a statement is not
compiled there either way: with its attribute it goes from the copy, and the function is plain
again. Only whole one-line statements inside a body, only in files a mod of MODS targets; anything
else stays, and horizon-mixins names it if a mod needs it.

The same refusal covers an attribute on the hooked function itself. One that only quiets a lint
(`#[cfg_attr(not(feature = "audio"), allow(dead_code))]` on the mixer's `mix_with`, which Sound
Physics hooks) changes nothing that is compiled: right above a function a mod of MODS targets, it
goes from the copy as well.
"""

import pathlib
import re
import sys
import tomllib

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "android"))
import native_mod_adapt as adapt  # noqa: E402

ANDROID = '#[cfg(target_os = "android")]'
TARGET = re.compile(r'^\s*target\s*=\s*"([^"]*)"', re.M)
LINT_ONLY = re.compile(r'^\s*#\[cfg_attr\((?:[^()]|\([^()]*(?:\([^()]*\))?[^()]*\))*,\s*allow\([a-z_:, ]+\)\)\]\s*$')


def statement(line: str) -> bool:
    """Whether `line` is one whole statement inside a function body."""
    text = line.strip()
    if not line.startswith(" " * 8) or not text.endswith(";") or text.startswith(("#", "//")):
        return False
    return all(text.count(a) == text.count(b) for a, b in ("()", "[]", "{}"))


def let_statement(lines: list[str], at: int) -> int:
    """How many lines the `let` statement that starts at `lines[at]` takes when it spans several
    (`let cape = if ... {` to `};`), its brackets closed and its last line ending it; 0 when it
    is no such statement."""
    first = lines[at]
    if not first.startswith(" " * 8) or not first.strip().startswith("let ") or statement(first):
        return 0
    text = ""
    for end in range(at, min(at + 40, len(lines))):
        line = lines[end].strip()
        if line.startswith("//"):
            continue
        text += line
        balanced = all(text.count(a) == text.count(b) for a, b in ("()", "[]", "{}"))
        if balanced and line.endswith(";"):
            return end - at + 1
        if balanced and end > at:
            return 0
    return 0


def without_android(text: str) -> tuple[str, int]:
    lines = text.split("\n")
    out, gone, i = [], 0, 0
    while i < len(lines):
        if lines[i].strip() == ANDROID and i + 1 < len(lines) and statement(lines[i + 1]):
            gone += 1
            i += 2
            continue
        # A `let` over several lines (update_remote_skins' wardrobe cape, which ViaHorizon hooks).
        if lines[i].strip() == ANDROID and i + 1 < len(lines) and (span := let_statement(lines, i + 1)):
            gone += 1
            i += 1 + span
            continue
        out.append(lines[i])
        i += 1
    return "\n".join(out), gone


def without_lint_cfg(text: str, names: set[str]) -> tuple[str, int]:
    """`text` without the lint-only `cfg_attr` lines right above a function named in `names`."""
    lines = text.split("\n")
    out, gone = [], 0
    for i, line in enumerate(lines):
        if LINT_ONLY.match(line) and i + 1 < len(lines):
            m = re.match(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+|async\s+|unsafe\s+)*fn\s+([A-Za-z_][A-Za-z0-9_]*)", lines[i + 1])
            if m and m.group(1) in names:
                gone += 1
                continue
        out.append(line)
    return "\n".join(out), gone


def targeted(source: pathlib.Path, mods: pathlib.Path) -> dict[str, set[str]]:
    """The files the mods of MODS target, each with the names of the functions targeted in it."""
    tree = adapt.module_tree(source)
    files: dict[str, set[str]] = {}
    for directory in sorted(path for path in mods.iterdir() if path.is_dir()):
        legacy = directory / "horizon-mixin.toml"
        modern = directory / "horizon-mod.toml"
        if legacy.is_file():
            targets = TARGET.findall(legacy.read_text(encoding="utf-8"))
        elif modern.is_file():
            manifest = tomllib.loads(modern.read_text(encoding="utf-8"))
            targets = [row["target"] for row in manifest.get("native", {}).get("mixin", [])
                       if isinstance(row.get("target"), str)]
        else:
            continue
        for target in targets:
            split = adapt.split_target(target)
            if split and split[0] in tree and tree[split[0]].file:
                files.setdefault(tree[split[0]].file, set()).add(target.rsplit("::", 1)[-1])
    return files


def targeted_files(source: pathlib.Path, mods: pathlib.Path) -> list[str]:
    return sorted(targeted(source, mods))


def self_test() -> None:
    text = "\n".join([
        "impl Game<'_> {",
        "    fn draw(&mut self) {",
        "        self.a();",
        '        #[cfg(target_os = "android")]',
        "        self.wardrobe(batch);",
        '        #[cfg(target_os = "android")]',
        "        if self.b() {",
        "            self.c();",
        "        }",
        '        #[cfg(not(target_os = "android"))]',
        "        self.d();",
        '        #[cfg(target_os = "android")]',
        '        let cape = if self.e("cape") {',
        "            self.f(cape)",
        "        } else {",
        "            None",
        "        };",
        "        self.g(cape);",
        "    }",
        '    #[cfg(target_os = "android")]',
        "    fn only(&self);",
        "}",
    ])
    new, gone = without_android(text)
    assert gone == 2, gone
    assert "wardrobe" not in new and "self.a();\n        #[cfg" in new
    assert "self.f(cape)" not in new and "        self.d();\n        self.g(cape);" in new
    # A block, another condition and an item keep their attribute.
    assert new.count(ANDROID) == 2 and "self.d();" in new and "fn only" in new
    assert without_android(new) == (new, 0)
    lint = "\n".join([
        '#[cfg_attr(not(feature = "audio"), allow(dead_code))]',
        "fn mix_with(mixer: &mut Mixer) {}",
        '#[cfg_attr(not(feature = "audio"), allow(dead_code))]',
        "fn other() {}",
        '#[cfg_attr(test, derive(Debug))]',
        "pub(crate) fn mix_with2() {}",
    ])
    new, gone = without_lint_cfg(lint, {"mix_with", "mix_with2"})
    assert gone == 1, gone
    assert new.startswith("fn mix_with(") and new.count("cfg_attr") == 2
    print("native_stage_cfg: ok")


def main() -> None:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    source, mods = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    for rel, names in sorted(targeted(source, mods).items()):
        path = source / rel
        new, gone = without_android(path.read_text(encoding="utf-8"))
        new, quiet = without_lint_cfg(new, names)
        if gone or quiet:
            path.write_text(new, encoding="utf-8")
        if gone:
            print(f"native_stage_cfg: {rel}: {gone} Android-only statement(s) left out of this build's copy")
        if quiet:
            print(f"native_stage_cfg: {rel}: {quiet} lint-only cfg_attr(s) off hooked functions in this build's copy")


if __name__ == "__main__":
    main()
