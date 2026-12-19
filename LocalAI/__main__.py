"""Horizon Local AI: build on the phone. No model or remote provider bundled."""
from pathlib import Path
import hashlib, os, shutil, subprocess, sys, tarfile, tempfile, zipfile, secrets, json, http.client

REV = '74d4f5b041ad837153b0e90fc864b8290e01d8d5'
SHA = '8dd9fcc7c17f972673960ffdcc7521f52de5a9ec594aa6acebd9dfd8c17c0a5c'
ID = 'vn.starling.localai'
ROOT = Path.cwd()
SERVER = Path('ai-build/bin/llama-server')


def require(ok, msg):
    if not ok:
        raise ValueError(msg)


def run(*args, **kw):
    subprocess.run(list(map(str,args)), check=True, **kw)


def native(path):
    return str(path)[7:] if str(path).startswith('/rootfs/') else str(path)


def probe():
    for tool in ('clang','ld','cmake','make','ldid','dpkg-deb','curl'):
        print(tool, shutil.which(tool) or '—',flush=True)
        require(shutil.which(tool), 'Thiếu '+tool)
    clang = os.environ.get('STUDIO_CLANG') or shutil.which('clang')
    require('/luros/toolchains/' in clang,'Cần Apple clang của Luros')
    sdk = sorted((p for p in ROOT.parent.parent.joinpath('SDKs').glob('iphoneos*') if (p/'usr/include/c++/v1/vector').is_file()), reverse=True)
    require(sdk,'Thiếu iPhoneOS SDK có libc++/vector')
    sdk = native(sdk[0])
    print('SDK:',sdk,flush=True)
    for name in ('CPATH','LIBRARY_PATH','C_INCLUDE_PATH','CPLUS_INCLUDE_PATH','DEVELOPER_DIR'):
        os.environ.pop(name,None)
    os.environ.update(SDKROOT=sdk,PATH=str(Path(clang).parent)+':'+os.environ['PATH'])
    run('cmake','--version')
    with tempfile.TemporaryDirectory(dir='.') as tmp:
        Path(tmp,'test.cpp').write_text('#include <vector>\n#include <thread>\n#include <cstdio>\nint main(){std::vector<int> v{42}; std::thread t([&]{printf("CPU test: %d\\n",v[0]);});t.join();}\n')
        run(clang,'--driver-mode=g++','-target','arm64-apple-ios16.0','-isysroot',sdk,'-std=c++17','test.cpp','-o','probe',cwd=tmp)
        run('ldid','-S','probe',cwd=tmp)
        run('./probe', cwd=tmp, timeout=12)
    print('C++17 + thread OK · chưa chạy model',flush=True)
    return clang,sdk


def source():
    path = Path('llama.cpp-'+REV)
    if path.exists():
        require((path/'CMakeLists.txt').is_file(),'Source lỗi')
        return path
    with tempfile.TemporaryDirectory(dir='.') as tmp:
        archive=Path(tmp,'src.tgz')
        run('curl','-q','-fsSL','--max-time','240','--max-filesize','67108864','https://codeload.github.com/ggml-org/llama.cpp/tar.gz/'+REV,'-o',archive)
        require(hashlib.sha256(archive.read_bytes()).hexdigest()==SHA,'Sai SHA256 source')
        with tarfile.open(archive) as t:
            for item in t:
                parts = Path(item.name).parts
                require(parts and parts[0]==path.name and '..' not in parts and (item.isfile() or item.isdir()),'Tệp source không hợp lệ')
                t.extract(item,tmp)
        (Path(tmp)/path).rename(path)
    return path


def build():
    clang,sdk = probe()
    src=source()
    flags='-target arm64-apple-ios16.0 -isysroot '+sdk
    opts=dict(CMAKE_SYSTEM_NAME='Darwin',CMAKE_SYSTEM_PROCESSOR='arm64',CMAKE_OSX_ARCHITECTURES='arm64',CMAKE_OSX_SYSROOT=sdk,
              CMAKE_C_COMPILER=clang,CMAKE_CXX_COMPILER=clang,CMAKE_C_FLAGS=flags,CMAKE_CXX_FLAGS='--driver-mode=g++ '+flags,
              CMAKE_TRY_COMPILE_TARGET_TYPE='STATIC_LIBRARY',CMAKE_BUILD_TYPE='Release',BUILD_SHARED_LIBS='OFF',GGML_NATIVE='OFF',
              GGML_METAL='OFF',GGML_ACCELERATE='OFF',GGML_OPENMP='OFF',GGML_BLAS='OFF',GGML_LLAMAFILE='OFF',
              LLAMA_CURL='OFF',LLAMA_BUILD_TESTS='OFF',LLAMA_BUILD_SERVER='ON',LLAMA_BUILD_EXAMPLES='ON')
    with open('ai-build.log','w') as log:
        for args in (['-S',src,'-B','ai-build','-G','Unix Makefiles']+['-D'+k+'='+v for k,v in opts.items()],
                     ['--build','ai-build','--target','llama-server','-j','1']):
            print('CMake',args[0], '· ai-build.log',flush=True)
            run('cmake',*args,stdout=log,stderr=subprocess.STDOUT)
    run('ldid','-S',SERVER)
    run(SERVER,'--version',timeout=20)
    require(subprocess.check_output(['dpkg','--print-architecture'],text=True).strip()=='iphoneos-arm64e','Cần RootHide')
    with tempfile.TemporaryDirectory(dir='.') as tmp:
        pkg=Path(tmp)/'pkg'
        for d in ('usr/bin','DEBIAN','usr/share/doc/'+ID): (pkg/d).mkdir(parents=True)
        shutil.copy2(SERVER,pkg/'usr/bin/horizon-ai')
        shutil.copy2(src/'LICENSE',pkg/'usr/share/doc'/ID/'copyright')
        (pkg/'DEBIAN/control').write_text('Package: '+ID+'\nName: Horizon Local AI\nArchitecture: iphoneos-arm64e\nVersion: 0.1.0\nMaintainer: Horizon Studio\nSection: Utilities\nDescription: Experimental local llama.cpp CPU server, no autostart or model\n')
        run('dpkg-deb','--root-owner-group','-Zgzip','--build',pkg,'HorizonAI.deb')


def start():
    model=Path('model.gguf')
    with model.open('rb') as f:
        require(f.read(4)==b'GGUF' and 1024**2 < model.stat().st_size < 650*1024**2,'Cần model GGUF nhỏ hơn 650 MiB')
    key=Path('.local-ai-key')
    require(not key.is_symlink(),'Sai tệp khóa')
    if not key.exists():
        with os.fdopen(os.open(key,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w') as f: f.write(secrets.token_hex(24)+'\n')
    require(len(key.read_text().strip())==48,'Kiểm tra khóa cục bộ')
    exe=SERVER if SERVER.is_file() else shutil.which('horizon-ai')
    require(exe,'Cần build trước')
    run(exe,'-m',model,'--host','127.0.0.1','--port','8080','--api-key-file',key,'--no-webui','-t','2','-c','1024','-b','64','-np','1','--alias','horizon-local')


def main(cmd):
    if cmd=='status':
        c=http.client.HTTPConnection('127.0.0.1',8080,timeout=2)
        c.request('GET','/health');r=c.getresponse()
        print('Server sẵn sàng' if r.status==200 and json.loads(r.read(4096)).get('status')=='ok' else 'Chưa sẵn sàng')
        return
    require(ROOT.parent.name=='Projects','Chạy trong Projects/StarlingLive')
    if cmd=='doctor': probe()
    elif cmd=='build': build()
    elif cmd=='start': start()
    elif cmd=='plugin':
        dest=ROOT.parent.parent/'Plugins'/ID
        require(not dest.is_symlink() and not dest.exists(),'Plugin đã tồn tại')
        dest.parent.mkdir(exist_ok=True)
        with zipfile.ZipFile(sys.argv[0]) as z, tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
            for name in ('__main__.py','manifest.json','panel.html','backend.js'):
                Path(tmp,name).write_bytes(z.read(name))
            Path(tmp).rename(dest)
        print('Reload All Plugins → Horizon Local AI')
    else: raise ValueError('doctor | build | plugin | start | status')


if __name__=='__main__':
    try: main(sys.argv[1] if len(sys.argv)==2 else 'doctor')
    except (OSError,ValueError,subprocess.SubprocessError) as e: sys.exit(str(e))
