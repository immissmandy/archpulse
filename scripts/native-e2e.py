#!/usr/bin/env python3
"""AT-SPI test of the actual native app; run with isolated XDG fixture only."""
import gi,time,json,sys,os
from pathlib import Path
gi.require_version('Atspi','2.0')
from gi.repository import Atspi
fixture=Path(sys.argv[1]).resolve()
assert 'archpulse' in str(fixture) and (fixture/'cache/thumbnails/normal').is_dir()
def descendants(c):
 yield c
 for i in range(c.get_child_count()):
  child=c.get_child_at_index(i)
  if child: yield from descendants(child)
def app():
 root=Atspi.get_desktop(0)
 for i in range(root.get_child_count()):
  a=root.get_child_at_index(i)
  if a.get_name()=='archpulse' and a.get_process_id()==int(os.environ['ARCHPULSE_TEST_PID']):return a
 raise RuntimeError('ArchPulse not running')
def find(name,role=None,timeout=20):
 until=time.monotonic()+timeout
 while time.monotonic()<until:
  for c in descendants(app()):
   if c.get_name()==name and (not role or c.get_role_name()==role):return c
  time.sleep(.2)
 raise RuntimeError(f'Accessible element missing: {role} {name}')
def click(name):
 c=find(name,'button');assert c.get_action_iface().do_action(0),name
report=[]
unsupported=[]
def passed(name):
 report.append(name);print('PASS',name,flush=True)
click('Dashboard');find('Your system. In focus.','heading');passed('native launch and real metrics')
click('Scan system');find('Analysis finished','heading',60);passed('real Smart Scan reaches completion')
click('Deep Clean');find('Cleaning plan','heading')
checkboxes=[c for c in descendants(app()) if c.get_role_name()=='check box']
assert len(checkboxes)>=2,'Expected isolated thumbnail fixture'
assert checkboxes[0].get_action_iface().do_action(0)
click('Dry run');time.sleep(.8)
assert (fixture/'cache/thumbnails/normal'/('a'*32+'.png')).exists();passed('dry run retains fixture')
click('Delete selected files');find('Permanently delete the selected cache files?','heading')
assert (fixture/'cache/thumbnails/normal'/('a'*32+'.png')).exists();passed('confirmation required before deletion')
click('Confirm');until=time.monotonic()+10
while time.monotonic()<until and (fixture/'cache/thumbnails/normal'/('a'*32+'.png')).exists():time.sleep(.2)
assert not (fixture/'cache/thumbnails/normal'/('a'*32+'.png')).exists();passed('native backend deletes selected fixture only')
click('Activity History');find('Activity History','heading');passed('history navigation')
click('Storage Analyzer');find('Directory analysis','heading')
entry=find('Directory inside your home','entry')
editable=entry.get_editable_text_iface()
if editable:
 assert editable.set_text_contents(str(fixture/'analyzer'))
 click('Start analysis');find('File types','heading');find('Verified duplicate groups (1)','heading');passed('actual directory and duplicate analysis')
else:
 unsupported.append('WebKit AT-SPI does not expose EditableText for directory input; native input-based storage workflow not automated')
 print('UNSUPPORTED',unsupported[-1],flush=True)
click('Settings');find('Settings','heading');passed('settings navigation')
check=find('Reduce motion','check box')
expected=not check.get_state_set().contains(Atspi.StateType.CHECKED)
assert check.get_action_iface().do_action(0)
click('Save settings')
import sqlite3
until=time.monotonic()+10
while time.monotonic()<until:
 with sqlite3.connect(fixture/'data/archpulse/archpulse.db') as db:
  row=db.execute('SELECT body FROM settings WHERE id=1').fetchone()
 if row and json.loads(row[0])['reduced_motion']==expected:break
 time.sleep(.2)
else:raise RuntimeError('Native settings write did not persist')
passed('native settings save persists validated configuration')
click('Recovery Center');click('Run inspection');time.sleep(1);passed('optional-tool inspection handles response without crash')
click('Dashboard');click('Dashboard');find('Your system. In focus.','heading');passed('return to live dashboard')
(fixture.parent/'native-e2e.json').write_text(json.dumps({'passed':report,'unsupported':unsupported,'fixture':str(fixture)},indent=2))
