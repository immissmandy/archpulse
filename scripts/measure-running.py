#!/usr/bin/env python3
"""Measure a known running app PID without touching configuration or system state."""
import os,time,json,sys
from pathlib import Path
pid=int(sys.argv[1]);seconds=20

def stat(p):
 try:
  fields=Path(f'/proc/{p}/stat').read_text().rsplit(')',1)[1].split()
  return {'ppid':int(fields[1]),'ticks':int(fields[11])+int(fields[12]),'identity':fields[19],'rss':int(fields[21])*os.sysconf('SC_PAGE_SIZE')}
 except (OSError,ValueError,IndexError):return None

def tree():
 allp={int(p.name):stat(int(p.name)) for p in Path('/proc').iterdir() if p.name.isdigit()};allp={p:s for p,s in allp.items() if s}
 included={pid}
 for _ in range(10):
  children={p for p,s in allp.items() if s['ppid'] in included}
  if children<=included:break
  included|=children
 return {p:allp[p] for p in included if p in allp}
a=tree();start=time.monotonic();time.sleep(seconds);elapsed=time.monotonic()-start;b=tree();common={p for p in a.keys()&b.keys() if a[p]['identity']==b[p]['identity']}
result={'seconds':elapsed,'parent_pid':pid,'parent_cpu_percent_of_one_core':100*(b[pid]['ticks']-a[pid]['ticks'])/os.sysconf('SC_CLK_TCK')/elapsed,'tree_cpu_percent_of_one_core':100*sum(b[p]['ticks']-a[p]['ticks'] for p in common)/os.sysconf('SC_CLK_TCK')/elapsed,'parent_rss_bytes':b[pid]['rss'],'tree_rss_sum_bytes':sum(s['rss'] for s in b.values()),'processes':len(b),'note':'RSS sums double-count shared pages. A short local sample is not a certified idle benchmark.'}
Path('artifacts/release-resources.json').write_text(json.dumps(result,indent=2));print(json.dumps(result,indent=2))
