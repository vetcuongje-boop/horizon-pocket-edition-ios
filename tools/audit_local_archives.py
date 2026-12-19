"""Offline inventory of all tracked Starling archives, grouped by exact bytes."""
import collections
import hashlib
import json
from pathlib import Path
import subprocess
import tomllib
import zipfile


def inventory():
    groups = collections.defaultdict(list)
    paths = subprocess.check_output(['git', 'ls-files', '-z', '*.hnmod', '*.hmod'])
    for path in paths.decode().split('\0')[:-1]:
        groups[hashlib.sha256(Path(path).read_bytes()).hexdigest()].append(path)
    for sha, copies in groups.items():
        with zipfile.ZipFile(copies[0]) as z:
            assert z.testzip() is None, copies
            names = z.namelist()
            if 'horizon-native.json' in names:
                m = json.loads(z.read('horizon-native.json'))
                kind = 'legacy'
            elif 'horizon-mod.toml' in names:
                m = tomllib.loads(z.read('horizon-mod.toml').decode())
                kind = 'wasm' if any(n.endswith('.wasm') for n in names) else 'native' if 'native' in m else 'content'
                m = m.get('mod', m)
            else:
                source, = [n for n in names if n.endswith('/horizon-mixin.toml')]
                m = tomllib.loads(z.read(source).decode())['mod']
                kind = 'source'
            print(kind, m['id'], m['version'], len(copies), sha, copies[0], sep='\t')


if __name__ == '__main__':
    inventory()
