#!/usr/bin/env python3
"""Starling: the shader packs players use most, from Modrinth, for .github/workflows/shader-packs.yml.

    shader_packs_fetch.py DIR [COUNT]

Downloads the newest file of the COUNT (30) shader packs Modrinth lists by downloads, and
Photon's (issue 19) if it is not among them, into DIR, each checked against its SHA-512.
Writes photon.txt beside DIR with the path of Photon's file. The packs are read by tests and never
committed.
"""
import hashlib
import json
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path

API = 'https://api.modrinth.com/v2'
AGENT = 'horizon-pe-ci/1.0 (shader pack compatibility check)'
PHOTON = 'photon-shader'


def get(url):
    for attempt in range(4):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={'User-Agent': AGENT}), timeout=60) as r:
                return r.read()
        except Exception as e:  # a busy API or a dropped connection: try again, then give up
            if attempt == 3:
                raise SystemExit(f'shader_packs_fetch: {url}: {e}')
            time.sleep(5 * (attempt + 1))


def main():
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    count = int(sys.argv[2]) if len(sys.argv) == 3 else 30
    out.mkdir(parents=True, exist_ok=True)
    facets = urllib.parse.quote(json.dumps([['project_type:shader']]))
    hits = json.loads(get(f'{API}/search?facets={facets}&index=downloads&limit={count}'))['hits']
    slugs = [h['slug'] for h in hits]
    if PHOTON not in slugs:
        slugs.append(PHOTON)
    photon = None
    for slug in slugs:
        versions = json.loads(get(f'{API}/project/{slug}/version'))
        files = [(v, f) for v in versions for f in v['files'] if f['filename'].endswith('.zip')]
        if not files:
            print(f'{slug}: no zip file, left out')
            continue
        version, file = next(((v, f) for v, f in files if f.get('primary')), files[0])
        data = get(file['url'])
        if hashlib.sha512(data).hexdigest() != file['hashes']['sha512']:
            raise SystemExit(f'shader_packs_fetch: {slug}: the file is not the one Modrinth lists')
        path = out / f"{slug}--{file['filename']}"
        path.write_bytes(data)
        print(f"{slug}: {version['version_number']} ({len(data) // 1024} KiB)")
        if slug == PHOTON:
            photon = path
    if photon is None:
        raise SystemExit('shader_packs_fetch: no Photon file')
    (out.parent / 'photon.txt').write_text(str(photon), encoding='utf-8')
    print(len(list(out.glob('*.zip'))), 'packs')


if __name__ == '__main__':
    main()
