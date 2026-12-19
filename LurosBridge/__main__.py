"""Luros Companion: fixed operations, no external command supplied by the panel."""
import base64, hashlib, io, json, os, platform, re, shutil, subprocess, sys, tempfile, zipfile
from pathlib import Path

ID = 'vn.starling.logbridge'
FILES = {'manifest.json','backend.js','panel.html','report.js','companion.js','center.js','__main__.py'}
URL = 'https://api.github.com/repos/vetcuongje-boop/horizon-pocket-edition-ios/releases/tags/luros-bridge-v'


def check(ok, msg):
    if not ok:
        raise ValueError(msg)


def manifest(folder):
    m = json.loads((folder/'manifest.json').read_text())
    check(m['id']==ID and m['main']=='backend.js' and not m.get('capabilities'), 'Sai plugin hoặc thay đổi quyền')
    check(re.fullmatch(r'\d+\.\d+\.\d+',m['version']), 'Sai phiên bản')
    return m['version']


def download(version, digest):
    check(re.fullmatch(r'\d+\.\d+\.\d+', version) and re.fullmatch('[a-f0-9]{64}',digest),'Thiếu phiên bản / SHA256')
    response = subprocess.check_output(['curl','-q','-fsS','--max-time','15','--max-filesize','262144',URL+version],timeout=18)
    release = json.loads(response)
    check(release['tag_name']=='luros-bridge-v'+version and not release['draft'],'Sai release')
    data = base64.b64decode(''.join(release['body'].split('BEGIN_ZIP')[1].split('END_ZIP')[0].split()),validate=True)
    check(hashlib.sha256(data).hexdigest()==digest,'SHA256 không khớp')
    return data


def extract(data, stage, version):
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        check(len(z.namelist())==len(FILES) and set(z.namelist())==FILES,'Sai cấu trúc ZIP')
        check(sum(i.file_size for i in z.infolist())<512000,'ZIP quá lớn')
        for name in FILES:
            (stage/name).write_bytes(z.read(name))
    check(manifest(stage)==version,'Sai phiên bản bên trong ZIP')


def tools(root):
    names = 'git curl tar clang clang-14 make ldid swift cargo rustc java gradle cmake ninja'.split()
    print('Plugin Host · Python', platform.python_version())
    found = {name: shutil.which(name) for name in names}
    for name, path in found.items():
        if path:
            print(name, '·', re.sub(r'\.jbroot-[0-9a-fA-F]+', '.jbroot-…', path))
    print('Ngoài PATH hoặc chưa có:', ', '.join(n for n in names if not found[n]) or '—')
    print('\nGói đã cài · dpkg')
    query = shutil.which('dpkg-query')
    if query:
        try:
            result = subprocess.run([query, '-W', '-f=${Package}\t${Status}\t${Version}\n', *names, 'llvm-14', 'cmake-data', 'ninja-build'], capture_output=True, text=True, timeout=4)
            rows = [row.split('\t') for row in result.stdout.splitlines()]
            print('\n'.join(row[0]+' · '+row[2] for row in rows if len(row)==3 and row[1].endswith(' ok installed')) or 'Không đọc được gói phù hợp')
        except (OSError, subprocess.SubprocessError) as exc:
            print('Không đọc được dpkg:', exc)
    else:
        print('Không tìm thấy dpkg-query trong PATH')
    print('\nLuros · tệp công cụ ngoài PATH')
    prefixes = [parent for parent in root.parents if parent.name.startswith('.jbroot-')]
    dirs = [(root/'Android','Android'), (root/'Toolchains','Luros')]
    for prefix in prefixes + [Path('/var/jb'), Path('/')]:
        dirs.append((prefix/'usr/lib/luros/toolchains','Toolchain'))
        for folder in ['usr/bin','usr/local/bin','usr/lib/llvm-14/bin']:
            for name in names:
                file = prefix/folder/name
                if not found[name] and file.is_file():
                    dirs.append((file.parent,'Hệ thống '+folder))
                    break
    seen = set()
    for base, label in dirs:
        if not base.is_dir():
            continue
        for folder in [base] if label.startswith('Hệ thống') else [base, *base.glob('*/bin'), *base.glob('*/usr/bin'), *base.glob('*/*/bin'), *base.glob('*/*/*/bin'), base/'bin']:
            if not folder.is_dir() or folder in seen:
                continue
            seen.add(folder)
            for name in names:
                file = folder/name
                if not found[name] and file.is_file():
                    print(label, '·', file.relative_to(base), '·', 'X' if os.access(file, os.X_OK) else 'chỉ thấy tệp')
    print('X = có quyền thực thi. Chưa thử build hoặc chạy compiler.')


def main(args):
    boot = sys.argv[0].endswith('.zip')
    target = Path('../../Plugins').resolve()/ID if boot else Path(__file__).absolute().parent
    check(target.name==ID and target.parent.name=='Plugins' and not target.is_symlink(),'Sai thư mục plugin')
    current = manifest(target)
    root = target.parent.parent
    store = root/'ArenaSnapshots'
    check(not store.is_symlink(),'Sai đường dẫn sao lưu')
    store.mkdir(mode=0o700,exist_ok=True)
    action = args[0]
    if action=='tools':
        tools(root)
        return
    if action=='info':
        print(f'{platform.system()} {platform.release()} · {platform.machine()}\nPython {platform.python_version()} · Trống {shutil.disk_usage(root).free/2**30:.1f} GiB')
        for path in sorted(target.parent.glob('*/manifest.json')):
            try:
                m=json.loads(path.read_text());print(str(m['name'])[:70],str(m['version'])[:25])
            except (ValueError,KeyError,OSError,TypeError): pass
        for path in sorted(store.glob('snap-*/manifest.json')):
            print(path.parent.name,manifest(path.parent))
        return
    with (store/'lock').open('x') as lock:
        try:
            if action=='backup':
                dest=Path(tempfile.mkdtemp(dir=store,prefix='snap-'))
                try: shutil.copytree(target,dest,symlinks=True,dirs_exist_ok=True)
                except Exception:
                    shutil.rmtree(dest);raise
                print('Đã sao lưu:',dest.name);return
            with tempfile.TemporaryDirectory(dir=store) as work:
                stage=Path(work)/ID
                if action=='restore':
                    check(re.fullmatch('snap-[a-z0-9_]{8}',args[1]),'Sai mã sao lưu')
                    source=store/args[1]
                    check(not source.is_symlink() and not any(p.is_symlink() for p in source.rglob('*')),'Bản sao không hợp lệ')
                    manifest(source);shutil.copytree(source,stage)
                else:
                    if boot and action=='install':
                        version='0.5.4';data=Path(sys.argv[0]).read_bytes()
                    else:
                        check(action=='update','Sai thao tác');version=args[1];data=download(version,args[2])
                    check(tuple(map(int,version.split('.')))>tuple(map(int,current.split('.'))),'Không phải bản mới')
                    stage.mkdir();extract(data,stage,version)
                    for name in ['.storage.json','.plugin.log']:
                        src=target/name
                        if src.is_file() and not src.is_symlink(): shutil.copy2(src,stage/name)
                v=manifest(stage)
                dest=Path(tempfile.mkdtemp(dir=store,prefix='snap-'))
                target.rename(dest)
                try: stage.rename(target)
                except Exception:
                    dest.rename(target);raise
                print('OK',v,'· Backup:',dest.name,'· Tải lại tất cả plugin')
        finally: (store/'lock').unlink()

if __name__=='__main__':
    try: main(sys.argv[1:])
    except Exception as e: sys.exit(str(e))
