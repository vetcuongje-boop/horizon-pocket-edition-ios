"""Regenerate the single community feed embedded by both Starling catalogs."""
import hashlib
import io
import json
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'mods/horizon'


def write(path, data):
    if '--check' in sys.argv:
        if not path.exists() or path.read_bytes() != data:
            raise SystemExit(f'Stale catalog output: {path.name}')
    else:
        path.write_bytes(data)


def bundle(key):
    folder = ROOT / 'native-mods' / key
    manifest = folder / 'horizon-native.json'
    meta = json.loads(manifest.read_text())
    data = io.BytesIO()
    with zipfile.ZipFile(data, 'w') as archive:
        for path in [manifest, *sorted((folder / 'mixins').rglob('*'))]:
            if path.is_file():
                archive.writestr(zipfile.ZipInfo(path.relative_to(folder).as_posix()), path.read_bytes())
    name = f"{key}-{meta['version']}.hnmod"
    raw = data.getvalue()
    write(OUT / name, raw)
    return meta, dict(name=name, size=len(raw), sha256=hashlib.sha256(raw).hexdigest(),
                      url='https://raw.githubusercontent.com/{repo}/{ref}/mods/horizon/' + name)


def main():
    feeds = json.loads((OUT / 'community-sources.json').read_text())
    projects = []
    for spec in feeds:
        key = spec['id']
        if spec.pop('bundle', False):
            meta, file = bundle(key)
            version = meta['version']
            api = 'native-1/{horizon}/{mixins}'.format(**meta)
        else:
            version = spec.pop('version')
            api = spec.pop('api')
            file = spec.pop('file')
            file['name'] = file['url'].split('/')[-1]
            if key == 'ans_animation_resources':
                file['name'] = f'ans-resources-{version}.zip'
        spec['versions'] = [dict(version=version, api=api, game='26.3', file=file)]
        projects.append(spec)
    index = json.loads((ROOT / 'packaging/ios/registry/index.json').read_text())
    def revoked(p, v):
        return any(r['id'] == p['id'] and r.get('sha256', v['file']['sha256']) == v['file']['sha256']
                   for r in index.get('revoked', []))

    for p in index['projects']:
        if p['kind'] not in ('shader', 'shaderpack') or any(q['id'] == p['id'] for q in projects):
            continue
        p['versions'] = [v for v in p['versions'] if not revoked(p, v)]
        if p['versions']:
            projects.append(p)
    assert len({p['id'] for p in projects}) == len(projects)
    for p in projects:
        for v in p['versions']:
            assert not revoked(p, v)
            assert len(bytes.fromhex(v['file']['sha256'])) == 32 and v['file']['size'] > 0
    write(OUT / 'community.json', (json.dumps(dict(schema=1, projects=projects), ensure_ascii=False, indent=1)+'\n').encode())
    print(len(projects), 'community projects')


if __name__ == '__main__':
    main()
