"""Build the checked-out Starling executable only, not the IPA or mod staging."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

TARGET = 'aarch64-apple-ios'


def build(repo, sdk):
    if not (repo/'crates/horizon-ios-game/Cargo.toml').is_file():
        sys.exit('Thiếu source horizon-ios-game')
    if not (sdk/'System/Library/Frameworks/UIKit.framework/Headers/UIKit.h').is_file():
        sys.exit('Cần đường dẫn SDK iPhoneOS')
    missing = [tool for tool in ('cargo', 'rustc', 'clang', 'git') if not shutil.which(tool)]
    if missing:
        sys.exit('Thiếu: '+', '.join(missing))
    subprocess.run([sys.executable, '-I', str(Path(__file__).with_name('check.py')), 'smoke'],check=True)
    commit = subprocess.check_output(['git','rev-parse','HEAD'],cwd=repo,text=True).strip()
    sdkroot = str(sdk.absolute()).removeprefix('/rootfs/')
    if not sdkroot.startswith('/'):
        sdkroot = '/'+sdkroot
    env = dict(os.environ, SDKROOT=sdkroot, HORIZON_IOS_PUBLIC='1',
               HORIZON_IOS_BUILD_COMMIT=commit, CARGO_TARGET_DIR='target/luros',
               CARGO_TARGET_AARCH64_APPLE_IOS_LINKER=shutil.which('clang'))
    cmd = ['cargo','build','--locked','--release','-j','1','--target',TARGET,
           '-p','horizon-ios-game','--message-format','short']
    with open('engine.log','w') as log:
        with subprocess.Popen(cmd,cwd=repo,env=env,stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT,text=True,errors='replace') as proc:
            for line in proc.stdout:
                print(line,end='',flush=True)
                log.write(line)
        if proc.returncode:
            sys.exit('Cargo lỗi · xem engine.log')
    binary = repo/'target/luros'/TARGET/'release/horizon-ios-game'
    with binary.open('rb') as f:
        if f.read(8) != bytes.fromhex('cffaedfe0c000001'):
            sys.exit('Không phải Mach-O arm64')
    print('Engine:',binary,'· chưa đóng IPA')


if __name__=='__main__':
    if len(sys.argv)!=3:
        sys.exit('engine.py REPO SDK')
    build(Path(sys.argv[1]),Path(sys.argv[2]))
