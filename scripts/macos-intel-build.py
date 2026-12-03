import os,pathlib,subprocess
root=pathlib.Path(__file__).resolve().parents[1]
env=os.environ.copy();env['RUSTUP_HOME']=str(root/'.tools/rustup');env['CARGO_HOME']=str(root/'.tools/cargo');env['PATH']=str(root/'.tools/cargo/bin')+os.pathsep+env['PATH']
subprocess.run(['npm','run','tauri','build','--','--target','x86_64-apple-darwin','--bundles','app,dmg'],cwd=root,env=env,check=True)
