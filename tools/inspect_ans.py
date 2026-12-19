"""Inspect release metadata only. Never unpack or execute upstream code."""
import collections
import hashlib
import json
from pathlib import Path
import sys
import tomllib
import zipfile


def inspect(path):
    with zipfile.ZipFile(path) as archive:
        files = archive.infolist()
        names = {entry.filename for entry in files}
        if len(names) != len(files) or len(files) > 100000:
            raise ValueError('duplicate or excessive archive entries')
        info = archive.getinfo('horizon-mod.toml')
        if info.file_size > 262144:
            raise ValueError('oversized manifest')
        manifest = tomllib.loads(archive.read(info).decode())
        assets = collections.Counter('/'.join(name.split('/')[:3]) for name in names if name.startswith('assets/'))
        return dict(id=manifest.get('id'), version=manifest.get('version'),
                    native='native' in manifest, rust='src/lib.rs' in names,
                    settings='assets/ans/entity/_settings.json' in names,
                    folders=assets.most_common(12), entries=len(names),
                    expanded=sum(entry.file_size for entry in files))


if __name__ == '__main__':
    path = Path(sys.argv[1])
    with path.open('rb') as stream:
        if hashlib.file_digest(stream, 'sha256').hexdigest() != '93b67a61f0a717a092fb5d40088387b2a6b7c3276ae57a07c10319e1683ff956':
            raise ValueError('unexpected ActionsAndRust mod2 digest')
    print('::notice::' + json.dumps(inspect(path)).replace('%', '%25'))
    if len(sys.argv) == 3:
        with zipfile.ZipFile(path) as z:
            names = set(z.namelist())
            required = ['entity/player.json', 'attachable/_index.json', 'entity/_settings.json', 'sound_meta.json', 'composites.json', 'atlas_cells.json', 'opaque_textures.json', 'split_textures.json']
            print('::notice::ANS missing: ' + str([x for x in required if 'assets/ans/' + x not in names]))
        shader = Path(sys.argv[2])
        if hashlib.sha256(shader.read_bytes()).hexdigest() != 'cfa38bc5bbdcd3530b0b8fe10b9ce811b39a0bdcfeac910231f7ff7c8079ceab':
            raise ValueError('unexpected Eclipse release')
        with zipfile.ZipFile(shader) as z:
            m = tomllib.loads(z.read('horizon-shaders.toml').decode())
            print('::notice::Eclipse ' + json.dumps(dict(keys=list(m), resources=len(m.get('resource', [])), compute=len(m.get('before_world', [])), post=len(m.get('post', [])), entity=m.get('entity'))).replace('%', '%25'))
