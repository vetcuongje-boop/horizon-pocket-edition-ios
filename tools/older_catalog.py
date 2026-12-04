#!/usr/bin/env python3
"""Horizon PE: the Catalog's entries for the older-format mods a player may add
(packaging/ios/registry/older-catalog.json), in the registry index's own format, so the catalog
reads them as it reads the registry's (horizon-mod-package `Index::parse`, whose every rule they
keep: a name, a licence, an https source, a plain .hnmod file at an https address, its SHA-256 and
size, game 26.3).

    older_catalog.py [--github-meta FILE]

Takes the mods packaging/ios/older-mods.json lists, in its versions:
  - a mod kept in this repository (native-mods/<id>/, the Mods edition's built-in mods): its folder
    is packaged as the .hnmod its author published (a zip of horizon-native.json and mixins/<id>/),
    the same bytes every time (sorted entries, fixed dates), into packaging/ios/older-bundles/,
    from where a phone downloads it; name, author, licence, source and summary as
    docs/shared-worlds-mods.md lists them (IN_REPO below);
  - any other: its file as packaging/ios/registry/older.json lists it (its author's release), and
    its summary, licence and author from its source repository on GitHub (the API, or FILE: a
    saved answer, written with --save-github-meta).

Each entry's `api` is the one the mod's own file says (`native-1/<horizon>/<mixins>`, its
horizon-native.json's revisions): the Catalog installs a file only when what it says of itself is
what the index lists (horizon-mod-package `check_file`). A kept mod's is read from its folder;
another's from registry/older.json, where it was written from its author's file, checked by its
SHA-256 (a mod without one is refused).

Each mod's page in the Catalog says what it does, how it is used on a phone and what to know, in
plain words: its `description`, from packaging/ios/registry/older-descriptions.json (written from
each author's own README). A mod without one is refused: its page would say only its summary.

The download address of a packaged file names the branch or tag `{ref}`: the app puts its own
in (mod_builds::older_catalog), so a test build finds the files of the branch it was built from.
"""
import hashlib
import io
import json
import sys
import urllib.request
import zipfile
from pathlib import Path

# Horizon PE: this repository (the app's own, ios_releases::REPOSITORY), which has the packaged
# files at the branch or tag the app was built from; the upstream one has neither this fork's
# branches nor its own mods.
REPOSITORY = 'vetcuongje-boop/horizon-pocket-edition-ios'
BUNDLES = Path('packaging/ios/older-bundles')
GAME = '26.3'
# Fixed: the same folder packs to the same bytes, so its SHA-256 holds.
STAMP = (1980, 1, 1, 0, 0, 0)

# The Mods edition's mods (docs/shared-worlds-mods.md, native-mods/README.md there): who made them.
IN_REPO = {
    'appleskin': ('AppleSkin', 'Hunger and saturation a food gives', ['sillysoufi'], 'MIT',
                  'https://github.com/soufied/AppleSkin-Horizon'),
    'armor_status': ('Armor Status', 'Armour and held items with their durability', ['CayMac'], 'MIT',
                     'https://github.com/CayMac97/armor-status'),
    'coords_hud': ('Coordinates HUD', 'Your position and facing', ['Horizon'], 'MIT',
                   'https://github.com/horizon-rust/horizon-mods'),
    'dynamiclights': ('Better Dynamic Lights', 'Held and dropped light sources light the world',
                      ['DeportedToHell'], 'MIT', 'https://github.com/DeportedToHell/MCRE-Mods'),
    'enchantmenthints': ('Enchantment Hints', 'What each enchantment does, under its name', ['d3grando'],
                         'MIT', 'https://github.com/d3grando/enchantmenthints'),
    'jade': ('Jade', 'Says what you are looking at', ['Snownee', 'Joeypc6'], 'CC BY-NC-SA 4.0',
             'https://github.com/Joeypc6/Jade-Horizon'),
    'rightharvest': ('RightClickHarvest', 'Tap a ripe crop: picked and sown again', ['Domanffe'], 'MIT',
                     'https://github.com/Domanffe/rightharvest'),
    'shulker_peek': ('ShulkerPeek', "A shulker box's contents in its tooltip", ['vstxx'], 'MIT',
                     'https://github.com/vstxx/shulkerpeek'),
    'smartf3': ('SmartF3', 'A tidier F3 debug screen', ['d3grando'], 'MIT', 'https://github.com/d3grando/smartf3'),
    'status_effect_hud': ('Status Effect HUD', 'Your effects and their time left', ['CayMac'], 'MIT',
                          'https://github.com/CayMac97/status-effect-hud'),
    # Horizon PE: kept in this repository, adapted to the app (an iPhone's microphone, the touch
    # controls' microphone button, Opus built in).
    'voicechat': ('Horizon Voice Chat', 'Talk with Simple Voice Chat players on servers that have it', ['Nirokx'],
                  'MIT', 'https://github.com/Nirokx/horizon-voice-chat'),
    'treefall': ('TreeFall', 'Cut one log and the tree falls', ['d3grando'], 'MIT',
                 'https://github.com/d3grando/treefall'),
    'waymap': ('Waymap', 'Waypoints you name and colour, in the world and on a minimap', ['Aron'], 'MIT',
               'https://github.com/Lauch2/horizon-waymap-mod'),
    'zoom': ('Zoom', 'Hold a key to zoom in', ['Horizon'], 'MIT', 'https://github.com/horizon-rust/horizon-mods'),
}


def pack(mod):
    """native-mods/<mod> as its .hnmod's bytes."""
    root = Path('native-mods') / mod
    out = io.BytesIO()
    with zipfile.ZipFile(out, 'w', zipfile.ZIP_DEFLATED) as zf:
        for path in sorted(p for p in root.rglob('*') if p.is_file()):
            info = zipfile.ZipInfo(path.relative_to(root).as_posix(), STAMP)
            info.external_attr = 0o100644 << 16
            info.compress_type = zipfile.ZIP_DEFLATED
            zf.writestr(info, path.read_bytes())
    return out.getvalue()


def native_api(manifest):
    """The `api` a native mod's horizon-native.json makes it (horizon-mod-package `Manifest::api`)."""
    return f"native-1/{manifest['horizon']}/{manifest['mixins']}"


def github(source, saved):
    """(summary, licence, authors) of the repository `source` names."""
    if source in saved:
        return saved[source]
    repo = source.removeprefix('https://github.com/').strip('/')
    request = urllib.request.Request(f'https://api.github.com/repos/{repo}',
                                     headers={'User-Agent': 'horizon-pe-ci', 'Accept': 'application/vnd.github+json'})
    with urllib.request.urlopen(request, timeout=30) as response:
        data = json.load(response)
    licence = ((data.get('license') or {}).get('spdx_id') or '').replace('NOASSERTION', '')
    found = ((data.get('description') or '').strip(), licence or 'See its source', [data['owner']['login']])
    saved[source] = found
    return found


def main():
    args = sys.argv[1:]
    saved, save_to = {}, None
    if '--github-meta' in args:
        at = args.index('--github-meta')
        path = Path(args[at + 1])
        if path.is_file():
            saved = {k: tuple(v) for k, v in json.loads(path.read_text(encoding='utf-8')).items()}
        save_to = path
    listed = json.loads(Path('packaging/ios/older-mods.json').read_text(encoding='utf-8'))['mods']
    described = json.loads(Path('packaging/ios/registry/older-descriptions.json').read_text(encoding='utf-8'))
    missing = sorted(set(listed) - set(described))
    if missing:
        raise SystemExit(f'older_catalog: no description in registry/older-descriptions.json for {", ".join(missing)}')
    registry = {p['id']: p for p in json.loads(Path('packaging/ios/registry/older.json').read_text(encoding='utf-8'))['projects']}
    projects = []
    BUNDLES.mkdir(parents=True, exist_ok=True)
    for mod, want in sorted(listed.items()):
        version = want['version']
        if (Path('native-mods') / mod).is_dir():
            if mod not in IN_REPO:
                raise SystemExit(f'older_catalog: native-mods/{mod} has no entry in IN_REPO')
            name, summary, authors, licence, source = IN_REPO[mod]
            manifest = json.loads((Path('native-mods') / mod / 'horizon-native.json').read_text(encoding='utf-8'))
            if manifest['id'] != mod or manifest['version'] != version or manifest['game'] != GAME:
                raise SystemExit(f'older_catalog: native-mods/{mod} is not {mod} {version} for {GAME}')
            api = native_api(manifest)
            data = pack(mod)
            file_name = f'{mod}-{version}.hnmod'
            (BUNDLES / file_name).write_bytes(data)
            file = {'name': file_name,
                    'url': f'https://raw.githubusercontent.com/{REPOSITORY}/{{ref}}/{BUNDLES.as_posix()}/{file_name}',
                    'size': len(data), 'sha256': hashlib.sha256(data).hexdigest()}
        else:
            project = registry.get(mod)
            if not project:
                raise SystemExit(f'older_catalog: {mod} is in neither native-mods/ nor registry/older.json')
            entry = next((v for v in project['versions'] if v['version'] == version), None)
            if not entry:
                raise SystemExit(f'older_catalog: registry/older.json has no {mod} {version}')
            name, source, file = project['name'], project['source'], entry['file']
            api = entry.get('api', '')
            if not api.startswith('native-1/') or entry.get('game') != GAME:
                raise SystemExit(f'older_catalog: registry/older.json gives {mod} {version} no native api for {GAME}')
            summary, licence, authors = github(source, saved) if source.startswith('https://github.com/') \
                else ('', 'See its source', [])
        projects.append({
            'id': mod, 'kind': 'native-mod', 'name': name,
            # Some repositories' descriptions start with stray marks (a backslash and a space).
            'summary': summary.lstrip('\\ ').strip() or name,
            'description': described[mod].strip(),
            'authors': authors, 'license': licence, 'source': source,
            'versions': [{'version': version, 'api': api, 'game': GAME, 'file': file}],
        })
    # A file of a mod no longer listed, or of another version, stays: an app of an earlier
    # release downloads it from the branch it was built from (mod_builds::older_catalog), so
    # it is never taken away.
    print(json.dumps({'schema': 1, 'projects': projects}, indent=1, ensure_ascii=False))
    if save_to:
        save_to.write_text(json.dumps(saved, indent=1, sort_keys=True) + '\n', encoding='utf-8')


if __name__ == '__main__':
    main()
