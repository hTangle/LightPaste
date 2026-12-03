"""Install only a native-compatible macOS bundle; preserve old bundle backup."""
import argparse
import datetime
import hashlib
import pathlib
import subprocess
import time
import os
import tempfile

ROOT=pathlib.Path(__file__).resolve().parents[1]
TEMP=pathlib.Path(os.environ.get('LIGHTPASTE_TEMP_DIR',tempfile.gettempdir()))
def compatible_architecture(host,architectures):
    return host in architectures

def architectures(binary):
    return subprocess.check_output(['/usr/bin/lipo','-archs',str(binary)],text=True).strip().split()

def install(source,destination):
    host=subprocess.check_output(['/usr/sbin/sysctl','-n','hw.optional.arm64'],text=True).strip()
    host='arm64' if host=='1' else 'x86_64'
    binary=source/'Contents/MacOS/lightpaste'
    arch=architectures(binary)
    if not compatible_architecture(host,arch):
        raise RuntimeError(f'Refusing incompatible app: host={host}, app={arch}')
    if destination.exists():
        subprocess.run(['/usr/bin/osascript','-e','tell application "LightPaste" to quit'],check=True)
        for _ in range(50):
            if subprocess.run(['pgrep','-f',f'^{destination}/Contents/MacOS/lightpaste$'],capture_output=True).returncode!=0:break
            time.sleep(.1)
        else:raise RuntimeError('Old app is still running; refusing replacement')
    backup=TEMP/('LightPaste-backup-'+datetime.datetime.now().strftime('%Y%m%d-%H%M%S-%f')+'.app')
    if destination.exists():destination.rename(backup)
    try:
        subprocess.run(['/usr/bin/ditto',str(source),str(destination)],check=True)
        installed=destination/'Contents/MacOS/lightpaste'
        if not compatible_architecture(host,architectures(installed)) or hashlib.sha256(installed.read_bytes()).digest()!=hashlib.sha256(binary.read_bytes()).digest():
            raise RuntimeError('Installed binary verification failed')
    except Exception:
        if backup.exists():
            failed=TEMP/('LightPaste-failed-'+datetime.datetime.now().strftime('%H%M%S%f')+'.app')
            if destination.exists():destination.rename(failed)
            backup.rename(destination)
        raise
    subprocess.run(['/usr/bin/open','-n',str(destination)],check=True)
    print(f'Installed {destination}, native architecture={host}, backup={backup}')

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--source',type=pathlib.Path,default=ROOT/'src-tauri/target/release/bundle/macos/LightPaste.app')
    parser.add_argument('--destination',type=pathlib.Path,default=pathlib.Path('/Applications/LightPaste.app'))
    args=parser.parse_args()
    install(args.source.resolve(),args.destination)
