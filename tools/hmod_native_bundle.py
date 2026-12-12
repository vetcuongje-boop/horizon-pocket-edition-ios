#!/usr/bin/env python3
"""Horizon PE: a native `.hmod` package with `[native.*]` tables as a native-mods bundle.

The catalog route (tools/ios_native_sdk.py) refuses a package whose `[native]` tables change the
game's own source, and this edition builds those through native_stage.sh instead, like punchy and
baritone: the tables become a `horizon-mixin.toml` bundle under native-mods/<id>/, applied to the
source by horizon-mixins. The launcher makes the same translation for its own builds
(launcher/src/native_mods.rs `tool_manifest`); this writes the bundle into this repository, where
`ios.yml`'s `mods` input picks it up (tools/ios_native_mods.py fetch prefers native-mods/).

    hmod_native_bundle.py PACKAGE.hmod [OUT=native-mods]

What it writes, beside the bundle's own manifest:

  native-mods/<id>/horizon-native.json     identity and pins, as the other bundles here carry
  native-mods/<id>/mixins/<id>/horizon-mixin.toml
      [mod] + [compatibility] from the package, then [[injection]]/[[bridge]]/[[module]] from
      [native.mixin]/[native.bridge]/[native.module], helper and source paths as the package
      names them (relative to the bundle, where horizon-mixins reads them).

The helpers and module sources stay the package's own, except one name: they call the mod's crate
as the package named it (`mod_gyro::tick`, `bodymotion::glue`), and the build compiles that crate
as `hmod_<id>` (ios_native_sdk.py `unpack`), so those paths are rewritten to it. The package's
`[native]` tables go to ios_native_sdk.py, which strips them and builds the crate beside them;
this tool does not touch the package.
"""

import json
import re
import shutil
import sys
import tomllib
import zipfile
from pathlib import Path

import tomli_w


def rewrite(text: str, mod_id: str, lib: str) -> str:
    """The mod crate's own paths as the built crate's, once per name it is known by."""
    for old in {f"mod_{mod_id}", mod_id, lib}:
        if not old or old == f"hmod_{mod_id}":
            continue
        text = re.sub(rf"(?<![\w]){re.escape(old)}::", f"hmod_{mod_id}::", text)
    return text


def convert(package: Path, out_root: Path) -> None:
    with zipfile.ZipFile(package) as archive:
        manifest_name = "horizon-mod.toml"
        manifest = tomllib.loads(archive.read(manifest_name).decode("utf-8"))
        mod_id = manifest["id"]
        native = manifest.get("native")
        if not isinstance(native, dict):
            raise SystemExit(f"{package.name}: {mod_id} has no [native] tables")
        tables = sorted(k for k, v in native.items() if isinstance(v, (list, dict)))
        if not tables:
            raise SystemExit(f"{package.name}: {mod_id} changes no source ([native] is scalars)")
        if "state" in native:
            raise SystemExit(
                f"{package.name}: {mod_id}: native state changes the prebuilt game's layout; "
                "use an attachment instead"
            )
        cargo = tomllib.loads(archive.read("Cargo.toml").decode("utf-8"))
        lib = cargo.get("lib", {}).get("name") or cargo["package"]["name"].replace("-", "_")

        bundle = out_root / mod_id / "mixins" / mod_id
        if bundle.exists():
            shutil.rmtree(bundle)
        bundle.mkdir(parents=True)

        # The bundle's manifest: identity and pins, then the tables under their bundle names.
        doc: dict = {
            "mod": {"id": mod_id, "version": manifest["version"], "priority": 100},
            "compatibility": {"horizon_revision": native["horizon"]},
        }
        for source, target in (
            ("mixin", "injection"),
            ("bridge", "bridge"),
            ("module", "module"),
            ("state", "state"),
        ):
            rows = native.get(source)
            if rows:
                doc[target] = rows
        (bundle / "horizon-mixin.toml").write_text(
            tomli_w.dumps(doc), encoding="utf-8"
        )

        # The files the manifest names: helpers and module sources, as the crate's paths call them.
        wanted = []
        for row in native.get("mixin", []):
            wanted.append(row["helper"])
        for row in native.get("module", []):
            wanted.append(row["source"])
        for row in native.get("bridge", []):
            if "helper" in row:
                wanted.append(row["helper"])
        seen = set()
        for name in wanted:
            if name in seen:
                continue
            seen.add(name)
            try:
                data = archive.read(name)
            except KeyError:
                raise SystemExit(f"{package.name}: {mod_id} names {name}, which it does not have")
            target = bundle / name
            target.parent.mkdir(parents=True, exist_ok=True)
            if name.endswith(".rs"):
                data = rewrite(data.decode("utf-8"), mod_id, lib).encode("utf-8")
            target.write_bytes(data)

        # The identity the other bundles here carry (tools/ios_native_mods.py reads the id).
        root = out_root / mod_id
        (root / "horizon-native.json").write_text(
            json.dumps(
                {
                    "schema": 1,
                    "id": mod_id,
                    "version": manifest["version"],
                    "game": native["game"],
                    "horizon": native["horizon"],
                    "mixins": native["mixins"],
                },
                indent=2,
            )
            + "\n",
            encoding="utf-8",
        )
        print(
            f"{mod_id} {manifest['version']}: bundle at {root} "
            f"({len(seen)} files; tables: {', '.join(tables)}; crate hmod_{mod_id})"
        )


def main(argv: list[str]) -> None:
    if len(argv) < 2:
        raise SystemExit(__doc__)
    out = Path("native-mods")
    args = []
    for arg in argv[1:]:
        if arg.startswith("OUT="):
            out = Path(arg[4:])
        else:
            args.append(arg)
    for name in args:
        convert(Path(name), out)


if __name__ == "__main__":
    main(sys.argv)
