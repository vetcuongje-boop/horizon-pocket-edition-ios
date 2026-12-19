"""Install the editor only into a fresh Luros PocketStudio template."""
import subprocess
from pathlib import Path
import sys, json, zipfile, os, shutil


def main():
    project = Path.cwd().resolve()
    data = project.parent.parent
    if project.name != 'PocketStudio' or project.parent.name != 'Projects':
        sys.exit('Mở Terminal trong dự án mới tên PocketStudio')
    if sys.argv[1:] == ["starling"]:
        import handoff
        return handoff.starling(project)
    if sys.argv[1:2] == ['bridge']:
        import handoff
        handoff.bridge(project,sys.argv[2:])
        return
    if sys.argv[1:] in (['studio'], ['both'], ['deb']):
        import build
        from tempfile import TemporaryDirectory
        clang = os.environ.get('STUDIO_CLANG') or shutil.which('clang')
        if not clang:
            sys.exit('Không tìm thấy clang')
        python = next((p/'usr/bin/python3' for p in project.parents if p.name.startswith('.jbroot-') and (p/'usr/bin/python3').is_file()), Path(sys.executable))
        with zipfile.ZipFile(sys.argv[0]) as z, TemporaryDirectory(dir=project) as tmp:
            work = Path(tmp)
            builder = 'import os\nos.environ["STUDIO_CLANG"]='+repr(clang)+'\n'+z.read('build.py').decode()
            values = {'StudioPython':str(python).removeprefix('/rootfs'), 'StudioSDK':str(data/'SDKs'),
                      'StudioBuilder':builder, 'StudioSample':z.read('sample.txt').decode()}
            constants = ''.join('static NSString *const '+key+' = @'+json.dumps(value,ensure_ascii=False)+';\n' for key,value in values.items())
            source = z.read('RootViewController.m').decode().replace('#import "RootViewController.h"', '#import <UIKit/UIKit.h>\n@interface RootViewController : UIViewController @end').replace('#import "StudioData.h"', constants)
            (work/'main.m').write_text(source+'\n'+z.read('Launch.txt').decode())
            build.build(work,data/'SDKs',{2:z.read('Icon120.png'),3:z.read('Icon180.png')},z.read('Guide.jpg'))
            if sys.argv[1] != 'deb':
                shutil.copyfile(work/'HorizonStudio.ipa', work/'out.ipa')
                (work/'out.ipa').replace(project/'HorizonStudio.ipa')
                print('HorizonStudio.ipa · OK',flush=True)
            if sys.argv[1] != 'studio':
                import handoff
                handoff.package(project,work)
        return
    if sys.argv[1:] == ['demo']:
        import build
        demo = project/'StudioDemo'
        demo.mkdir(exist_ok=True)
        if not (demo/'main.m').exists():
            with zipfile.ZipFile(sys.argv[0]) as z:
                (demo/'main.m').write_bytes(z.read('sample.txt'))
        try:
            build.build(demo, data/'SDKs')
        except (OSError, ValueError, subprocess.SubprocessError) as exc:
            sys.exit(str(exc))
        print(demo/'PocketDemo.ipa')
        return
    config = json.loads((project/'luros-project.json').read_text())
    if config.get('kind')!='app' or config.get('language')!='objc' or config['package'].get('format','deb')!='deb':
        sys.exit('Cần template App UIKit Objective-C · DEB')
    src = project/'Sources'
    target = src/'RootViewController.m'
    header = src/'StudioData.h'
    backup = project/'RootViewController.original.txt'
    if src.is_symlink() or target.is_symlink() or backup.exists() or header.exists() or not target.is_file():
        sys.exit('Không ghi đè dự án đã sửa. Kiểm tra Sources và bản sao lưu.')
    py=Path(sys.executable)
    if str(py).startswith('/usr/bin/'):
        py=next((p/'usr/bin/python3' for p in project.parents if p.name.startswith('.jbroot-') and (p/'usr/bin/python3').is_file()),py)
    sdk=data/'SDKs'
    print('Python:',py,'\nSDK:',sdk)
    with zipfile.ZipFile(sys.argv[0]) as z:
        values={'StudioPython':str(py),'StudioSDK':str(sdk),'StudioBuilder':z.read('build.py').decode(),'StudioSample':z.read('sample.txt').decode()}
        source=z.read('RootViewController.m')
    with backup.open('xb') as f: f.write(target.read_bytes())
    with header.open('x') as f:
        for k,v in values.items(): f.write('static NSString *const '+k+' = @'+json.dumps(v,ensure_ascii=False)+';\n')
    tmp=src/'StudioSource.tmp'
    with tmp.open('xb') as f: f.write(source)
    tmp.replace(target)
    print('OK · Đã thêm source. Bấm Build của Luros để tạo DEB. Bản cũ:',backup.name)
    if not any(sdk.glob('*/System/Library/Frameworks/UIKit.framework/Headers/UIKit.h')):
        print('Chưa thấy UIKit.h tại SDKs. Kiểm tra SDK iPhoneOS của Luros.')

if __name__=='__main__':
    try: main()
    except (OSError, ValueError, subprocess.SubprocessError) as exc: sys.exit(str(exc))
