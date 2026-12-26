#!/usr/bin/env python3
"""Starling: the files of the older-format mods the Catalog lists that this repository does not
keep (packaging/ios/registry/older-catalog.json), fetched from their authors' releases into DIR
and checked by size and SHA-256: so the install check the Catalog makes runs on every one of them
(mod_builds `every_older_mod_file_passes_the_catalogs_install_check`, in ios-guard).

    older_files.py DIR

The files are only read as zips by that check, never run.
"""
import hashlib
import json
import sys
import time
import urllib.request
from pathlib import Path

TRIES = 3


def fetch(url):
    for attempt in range(1, TRIES + 1):
        try:
            request = urllib.request.Request(url, headers={'User-Agent': 'horizon-pe-ci'})
            with urllib.request.urlopen(request, timeout=120) as response:
                return response.read()
        except Exception as e:  # a release host's moment of trouble: tried again
            if attempt == TRIES:
                raise
            print(f'older_files: {url}: {e}, trying again', file=sys.stderr)
            time.sleep(attempt * 10)


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    catalog = json.loads(Path('packaging/ios/registry/older-catalog.json').read_text(encoding='utf-8'))
    fetched = 0
    for project in catalog['projects']:
        file = project['versions'][0]['file']
        if file['url'].startswith('https://raw.githubusercontent.com/'):
            continue
        data = fetch(file['url'])
        if len(data) != file['size'] or hashlib.sha256(data).hexdigest() != file['sha256']:
            raise SystemExit(f"older_files: {project['id']}: not the file its entry names")
        (out / file['name']).write_bytes(data)
        fetched += 1
    print(f'older_files: {fetched} files in {out}')


if __name__ == '__main__':
    main()
