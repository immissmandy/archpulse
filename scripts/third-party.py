#!/usr/bin/env python3
import json,subprocess
from pathlib import Path
root=Path(__file__).resolve().parents[1]
meta=json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1','--filter-platform','x86_64-unknown-linux-gnu'],cwd=root))
crates=sorted([(p['name'],p['version'],p.get('license') or 'See upstream license file',p.get('repository') or '') for p in meta['packages'] if p.get('source')],key=lambda x:x[0])
lock=json.loads((root/'apps/desktop/package-lock.json').read_text());js=sorted([(name.removeprefix('node_modules/'),p['version'],p.get('license','See upstream license'),p.get('resolved','')) for name,p in lock['packages'].items() if name])
text='# Third-party dependency licenses\n\nGenerated from resolved Cargo metadata and npm package-lock.json. Includes build/dev and platform dependencies; not every entry is shipped as a linked runtime component. Consult original upstream source for license text and notices. No external fonts or stock imagery are bundled.\n\n## Rust\n\n| Dependency | Version | Declared SPDX license | Upstream |\n|---|---|---|---|\n'
for name,version,license,repo in crates:text+=f'| {name} | {version} | {license} | {repo} |\n'
text+='\n## JavaScript\n\n| Dependency | Version | Declared license |\n|---|---|---|\n'
for name,version,license,_ in js:text+=f'| {name} | {version} | {license} |\n'
(root/'docs/THIRD_PARTY.md').write_text(text)
print(f'License inventory: {len(crates)} Rust, {len(js)} npm entries')
# Preserve actual license/notice texts for distributable bundled dependencies.
notices=['ArchPulse third-party notices\nGenerated from local resolved source packages. System shared-library licenses are provided by their distro packages.\n']
missing=[]
def collect(name,version,directory):
 candidates=[]
 for child in directory.iterdir():
  if child.is_file() and child.name.upper().startswith(('LICENSE','LICENCE','COPYING','NOTICE')):candidates.append(child)
  elif child.is_dir() and child.name.lower() in ('licenses','licences'):
   candidates.extend(p for p in child.rglob('*') if p.is_file() and p.stat().st_size<200000)
 if not candidates:missing.append(name+' '+version);return
 notices.append('\n'+'='*72+'\n'+name+' '+version+'\n'+'='*72+'\n')
 for file in sorted(candidates):
  try:text=file.read_text()
  except (UnicodeError,OSError):continue
  notices.append('\n--- '+file.name+' ---\n'+text+'\n')
for p in meta['packages']:
 if p.get('source'):collect(p['name'],p['version'],Path(p['manifest_path']).parent)
for name,p in lock['packages'].items():
 directory=root/'apps/desktop'/name
 if name and directory.is_dir():collect(name.removeprefix('node_modules/'),p['version'],directory)
(root/'docs/THIRD_PARTY_NOTICES.txt').write_text(''.join(notices))
print('License/notice text inventory generated; packages without a separately named license file:',len(missing))
(root/'docs/THIRD_PARTY.md').write_text((root/'docs/THIRD_PARTY.md').read_text()+'\nFull collected texts: THIRD_PARTY_NOTICES.txt. Packages without a separately named local license/notice file (consult the linked upstream declarations): '+', '.join(missing)+'\n')
