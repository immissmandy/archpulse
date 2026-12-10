#!/usr/bin/env python3
import os,subprocess,time,json,sys
from pathlib import Path
import gi
gi.require_version('Atspi','2.0');from gi.repository import Atspi,GLib
root=Path(__file__).resolve().parents[1];fixture=root/'artifacts/native-fixture'
env=os.environ.copy();env.update({'GDK_BACKEND':'wayland','LC_ALL':'C.UTF-8','XDG_CONFIG_HOME':str(fixture/'config'),'XDG_DATA_HOME':str(fixture/'data'),'XDG_STATE_HOME':str(fixture/'state'),'XDG_CACHE_HOME':str(fixture/'cache')})
started=time.monotonic();log=(root/'artifacts/native-release.log').open('w');process=subprocess.Popen([str(root/'target/release/archpulse')],cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
def has_heading(c):
 try:
  if c.get_role_name()=='heading' and c.get_name()=='Your system. In focus.':return True
  for i in range(c.get_child_count()):
   x=c.get_child_at_index(i)
   if x and has_heading(x):return True
  return False
 except GLib.GError:
  # WebKit replaces accessible nodes while mounting the initial document. Retry the tree.
  return False
until=started+30
while time.monotonic()<until:
 if process.poll() is not None:raise RuntimeError('Native launch failed; inspect log')
 desktop=Atspi.get_desktop(0)
 for i in range(desktop.get_child_count()):
  app=desktop.get_child_at_index(i)
  if app.get_name()=='archpulse' and app.get_process_id()==process.pid and has_heading(app):
   result={'pid':process.pid,'launch_to_accessible_dashboard_seconds':time.monotonic()-started,'backend':'wayland','note':'Warm local launch, visible dashboard heading; not a cold-start certification.'};(root/'artifacts/release-startup.json').write_text(json.dumps(result,indent=2));print(json.dumps(result),flush=True);process.wait();sys.exit(process.returncode or 0)
 time.sleep(.1)
process.terminate();raise RuntimeError('Native dashboard not accessible before timeout')
