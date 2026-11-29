#!/usr/bin/env python3
import re,glob,os,json,collections
R='/scratch/code/shibboleth/mr-w14s2-r1s2-scratch/results'
rows={}
for d in sorted(glob.glob(R+'/*/')):
    name=os.path.basename(d.rstrip('/'))
    suite=[];probe=[];pend=False;ran=False;summ=''
    for f in ('pub.log','lib.log','extra.log'):
        p=d+f
        if not os.path.exists(p): continue
        t=open(p,errors='replace').read()
        if 'could not compile' in t or re.search(r'^error\[E\d+\]',t,re.M): rows[name]=('COMPILE-ERROR',[],[]);ran=None;break
        s=re.findall(r'Summary.*',t)
        if not s: pend=True;continue
        ran=True; summ=s[-1]
        for suiteName,tn in set(re.findall(r'^\s+FAIL \[[^\]]*\] \(\s*\d+/\d+\) (\S+) (\S+)',t,re.M)):
            short=tn.split('::')[-1]
            if short=='every_test_file_is_listed': continue
            (probe if short.startswith('probe_') else suite).append(short)
    if ran is None: continue
    rows[name]=('PENDING' if pend and not ran else ('KILLED' if suite else ('PROBE-ONLY' if probe else 'SURVIVED')),sorted(set(suite)),sorted(set(probe)))
cnt=collections.Counter(v[0] for v in rows.values())
print(dict(cnt))
for st in ('SURVIVED','PROBE-ONLY','PENDING'):
    print('\n##',st)
    for n,v in rows.items():
        if v[0]==st: print(' ',n,'<-',','.join(v[2]))
json.dump(rows,open(R+'/killmap2.json','w'),indent=1)
