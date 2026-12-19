import os, sys, shutil, subprocess, tempfile, plistlib, zipfile, struct
from pathlib import Path


def build(work, sdks, icons=None, guide=None):
    # Luros sets a project-specific PATH. Python may come from another toolchain.
    env = os.environ.copy()
    for key in ('CPATH','C_INCLUDE_PATH','CPLUS_INCLUDE_PATH','OBJC_INCLUDE_PATH','LIBRARY_PATH','DEVELOPER_DIR'):
        env.pop(key, None)
    clang = env.get('STUDIO_CLANG') or shutil.which('clang')
    if not clang or not os.path.isabs(clang):
        raise ValueError('Không thấy clang. Chạy từ Terminal Luros.')
    tools = Path(clang).parent
    ld = tools/'ld'
    if not ld.is_file() or not os.access(ld, os.X_OK):
        raise ValueError('Không tìm thấy ld cùng thư mục: '+str(tools))
    env['PATH'] = str(tools)+':'+env.get('PATH','')
    version = subprocess.check_output([clang,'--version'],env=env,text=True,timeout=8).splitlines()[0]
    print('Clang:',clang,version,'\nLinker:',ld,flush=True)
    choices = sorted((d for d in sdks.glob('*') if (d/'System/Library/Frameworks/UIKit.framework/Headers/UIKit.h').is_file() and 'simulator' not in d.name.lower()), reverse=True)
    if not choices:
        raise ValueError('Không thấy SDK iPhoneOS có UIKit tại '+str(sdks))
    sdk = choices[0]
    print('SDK:',sdk.name,'· arm64 · iOS 16.0')
    work = work.absolute()
    if not (work/'main.m').is_file():
        raise ValueError('Python không thấy main.m trong '+str(work))
    # RootHide Python returns /rootfs/...; Luros Apple tools see native paths.
    # Pass source and build products relative to the inherited work directory.
    native = '/luros/toolchains/' in clang
    def toolpath(path):
        raw = str(path)
        return raw[7:] if native and raw.startswith('/rootfs/') else raw
    sdkarg = toolpath(sdk.absolute())
    print('SDKROOT:',sdkarg,flush=True)
    with tempfile.TemporaryDirectory(dir=work) as temp:
        root = Path(temp)
        name = 'HorizonStudio' if icons else 'PocketDemo'
        app = root/'Payload'/(name+'.app')
        app.mkdir(parents=True)
        exe = app/name
        plist = dict(CFBundleExecutable=exe.name, CFBundleIdentifier='vn.starling.pocketdemo', CFBundleName=exe.name, CFBundleDisplayName='Pocket Demo', CFBundlePackageType='APPL', CFBundleVersion='1',CFBundleShortVersionString='1.0', MinimumOSVersion='16.0', UIDeviceFamily=[1], UILaunchScreen={}, LSRequiresIPhoneOS=True, CFBundleSupportedPlatforms=['iPhoneOS'])
        if icons:
            if guide: (app/'Guide.jpg').write_bytes(guide)
            plist.update(CFBundleIdentifier='vn.starling.horizonstudio', CFBundleDisplayName='Horizon Studio',
                         CFBundleShortVersionString='0.6.0', CFBundleIcons={'CFBundlePrimaryIcon':{'CFBundleIconFiles':['Icon60']}})
            for scale, data in icons.items():
                (app/f'Icon60@{scale}x.png').write_bytes(data)
        (app/'Info.plist').write_bytes(plistlib.dumps(plist))
        env['SDKROOT'] = sdkarg
        env['TMPDIR'] = toolpath(root)
        env['PWD'] = toolpath(work)
        base = [clang,'-target','arm64-apple-ios16.0','-isysroot',sdkarg,
                '-fobjc-arc','-fblocks','-ferror-limit=4']
        obj = root/'main.o'
        print('1/2 · Compile main.m',flush=True)
        compile_cmd = base+['-c','main.m','-o',str(obj.relative_to(work))]
        if subprocess.run(compile_cmd,cwd=work,env=env,timeout=90).returncode:
            headers = sdk/'System/Library/Frameworks'
            for name in ['CoreVideo.framework/Headers/CVDisplayLink.h','Foundation.framework/Headers/NSObjCRuntime.h']:
                print(name, 'có' if (headers/name).is_file() else 'không thấy')
            raise ValueError('Lỗi compile. Chưa chạy linker.')
        print('2/2 · Link arm64',flush=True)
        link = [clang,'-B'+str(tools),'-target','arm64-apple-ios16.0','-isysroot',sdkarg,
                str(obj.relative_to(work)),'-fobjc-arc','-framework','UIKit','-framework','Foundation','-framework','CoreGraphics','-framework','QuartzCore','-lcompression','-o',str(exe.relative_to(work))]
        if subprocess.run(link,cwd=work,env=env,timeout=90).returncode:
            raise ValueError('Lỗi linker. Chưa tạo IPA.')
        if struct.unpack('<4I',exe.read_bytes()[:16])[0:2] != (0xfeedfacf,0x100000c) or struct.unpack_from('<I',exe.read_bytes(),12)[0]!=2:
            raise ValueError('Đầu ra không phải executable Mach-O arm64')
        out = root/(name+'.ipa')
        with zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED) as z:
            for f in app.iterdir(): z.write(f, f.relative_to(root))
        with zipfile.ZipFile(out) as z:
            if z.testzip(): raise ValueError('IPA lỗi CRC')
        out.replace(work/out.name)
        print('Đã tạo',out.name,'· Cần ký phù hợp để cài đặt.')

if __name__=='__main__':
    try: build(Path(sys.argv[1]),Path(sys.argv[2]))
    except Exception as e: print('Lỗi:',e);sys.exit(1)
