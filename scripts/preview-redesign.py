#!/usr/bin/env python3
"""Launch the actual desktop with isolated settings for visual review (no fake data)."""
import os, subprocess
from pathlib import Path
root=Path(__file__).resolve().parents[1]
fixture=root/'artifacts/design-review'
for directory in ['config','data','state','cache']:
 (fixture/directory).mkdir(parents=True,exist_ok=True)
env=os.environ.copy()
env.update({'GDK_BACKEND':'x11','LC_ALL':'C.UTF-8',**{f'XDG_{key.upper()}_HOME':str(fixture/key) for key in ['config','data','state','cache']}})
with (fixture/'native.log').open('w') as log:
 process=subprocess.Popen([str(root/'target/release/archpulse')],cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
 (fixture/'pid').write_text(str(process.pid))
 print(process.pid,flush=True)
 process.wait()
