#!/usr/bin/env python3
"""The functions the older-format mods patch, as a list for the staging pass (HORIZON_PE_SLOTS).

    older_mod_slots.py CATALOG BUNDLES > slots.txt

BUNDLES holds folders with either horizon-mixin.toml (already pointed at where things are in this
source) or horizon-mod.toml (native-source packages). A row names its function (`target`), or an old
hook by its name (`hook = "frame"`), which CATALOG resolves: the hooks' list horizon-materialize
wrote (`native-hooks.json`). Only these functions get a slot: a slot costs every call of its
function a check, so a function no mod patches gets none.
"""
import json
import sys
import tomllib
from pathlib import Path


def main():
    catalog, bundles = Path(sys.argv[1]), Path(sys.argv[2])
    hooks = {(h['name'], h['version']): h['target']
             for h in json.loads(catalog.read_text(encoding='utf-8'))['hooks']}
    targets, unknown, mods = set(), [], 0
    for directory in sorted(path for path in bundles.iterdir() if path.is_dir()):
        legacy = directory / 'horizon-mixin.toml'
        modern = directory / 'horizon-mod.toml'
        if legacy.is_file():
            manifest = tomllib.loads(legacy.read_text(encoding='utf-8'))
            rows = manifest.get('injection', [])
            for row in rows:
                target = row.get('target') or hooks.get((row.get('hook'), row.get('hook_version', 1)))
                if target:
                    targets.add(target)
                else:
                    unknown.append(f"{directory.name}: hook {row.get('hook')} {row.get('hook_version', 1)}")
            mods += 1
        elif modern.is_file():
            manifest = tomllib.loads(modern.read_text(encoding='utf-8'))
            rows = manifest.get('native', {}).get('mixin', [])
            for row in rows:
                target = row.get('target')
                if target:
                    targets.add(target)
                else:
                    unknown.append(f"{directory.name}: native.mixin {row.get('id', '?')} has no target")
            mods += 1
    for target in sorted(targets):
        print(target)
    print(f'older_mod_slots: {len(targets)} functions patched by {mods} mods', file=sys.stderr)
    for line in unknown:
        print(f'  not in the hooks list: {line}', file=sys.stderr)
    if unknown:
        sys.exit(1)


if __name__ == '__main__':
    main()
