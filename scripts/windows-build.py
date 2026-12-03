"""Project-local Windows MSVC cross build. Requires approved SDK license."""
import os
import pathlib
import subprocess
import sys

root = pathlib.Path(__file__).resolve().parents[1]
tools = root / '.tools'
bin_dir = tools / 'bin'
bin_dir.mkdir(exist_ok=True)
lld = tools / 'rustup/toolchains/stable-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin/rust-lld'
link = bin_dir / 'lld-link'
if not link.exists():
    link.symlink_to(lld)
env = os.environ.copy()
env.update({
    'RUSTUP_HOME': str(tools / 'rustup'),
    'CARGO_HOME': str(tools / 'cargo'),
    'XWIN_CACHE_DIR': str(tools / 'xwin'),
    'XWIN_ARCH': 'x86_64',
    'PATH': os.pathsep.join([str(tools/'cargo/bin'),str(bin_dir),str(tools/'python/bin'),'/opt/homebrew/opt/llvm/bin',env['PATH']]),
})
args = sys.argv[1:] or ['build','--release','--features','production','--manifest-path','src-tauri/Cargo.toml','--target','x86_64-pc-windows-msvc']
subprocess.run([str(tools/'python/bin/cargo-xwin'),*args],cwd=root,env=env,check=True)
if not sys.argv[1:]:
    import zipfile
    output=root/'src-tauri/target/x86_64-pc-windows-msvc/release'
    with zipfile.ZipFile(output/'LightPaste_0.1.0_windows_x64.zip','w',zipfile.ZIP_DEFLATED) as archive:
        archive.write(output/'lightpaste.exe','LightPaste.exe')
        archive.write(root/'README.md','README.md')
    print('Portable Windows package:',output/'LightPaste_0.1.0_windows_x64.zip')
