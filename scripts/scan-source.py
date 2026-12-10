#!/usr/bin/env python3
"""Small explicit source-only credential guard; not a full secret-scanner replacement."""
from pathlib import Path
import subprocess,re
root=Path(__file__).resolve().parents[1]
files=subprocess.check_output(['git','ls-files','--cached','--others','--exclude-standard','-z'],cwd=root).decode().split('\0')
patterns=[rb'AKIA[0-9A-Z]{16}',rb'ghp_[A-Za-z0-9]{36}',rb'-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----']
flagged=[]
for name in files:
 p=root/name
 if not name or not p.is_file():continue
 body=p.read_bytes()
 if b'\0' in body:continue
 if any(re.search(pattern,body) for pattern in patterns):flagged.append(name)
assert not flagged,'Potential credential in files: '+', '.join(flagged)
print('Source-only common credential patterns: PASS (limited pattern scan)')
