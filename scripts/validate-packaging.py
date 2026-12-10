#!/usr/bin/env python3
from pathlib import Path
import json,xml.etree.ElementTree as ET,subprocess
root=Path(__file__).resolve().parents[1]
for p in ['packaging/polkit/org.archpulse.policy','packaging/dbus/org.archpulse.Maintenance1.conf']: ET.parse(root/p)
config=json.loads((root/'apps/desktop/src-tauri/tauri.conf.json').read_text())
assert "object-src 'none'" in config['app']['security']['csp']
cap=json.loads((root/'apps/desktop/src-tauri/capabilities/main.json').read_text())
assert cap['permissions']==['core:event:allow-listen','core:event:allow-unlisten']
policy=ET.parse(root/'packaging/polkit/org.archpulse.policy')
assert policy.find('.//allow_active').text=='auth_admin'
assert policy.find('.//allow_any').text=='no'
assert 'ReadWritePaths=-/var/cache/pacman/pkg' in (root/'packaging/systemd/archpulse-daemon.service').read_text()
subprocess.run(['bash','-n',str(root/'packaging/arch/PKGBUILD')],check=True)
print('Packaging XML, CSP, capabilities, Polkit and shell syntax: PASS')
