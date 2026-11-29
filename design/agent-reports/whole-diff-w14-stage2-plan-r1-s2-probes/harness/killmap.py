#!/usr/bin/env python3
import re,sys,glob,os,json,collections
R='/scratch/code/shibboleth/mr-w14s2-r1s2-scratch/results'
kills=collections.defaultdict(list); status={}
for d in sorted(glob.glob(R+'/*/')):
    name=os.path.basename(d.rstrip('/'))
    got={}
    for f in ('pub.log','lib.log','extra.log'):
        p=d+f
        if not os.path.exists(p): continue
        t=open(p,errors='replace').read()
        if 'could not compile' in t or re.search(r'^error\[E\d+\]',t,re.M): got[f]='COMPILE-ERROR'; continue
        fails=sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \(\s*\d+/\d+\) (\S+) (\S+)',t,re.M)))
        summ=re.findall(r'Summary.*',t)
        got[f]=(fails,summ[-1] if summ else 'NO-SUMMARY')
    status[name]=got
    for f,v in got.items():
        if v=='COMPILE-ERROR': continue
        for suite,tn in v[0]:
            kills[tn.split('::')[-1]].append(name)
json.dump({'status':{k:{f:(v if v=='COMPILE-ERROR' else [v[0],v[1]]) for f,v in g.items()} for k,g in status.items()},'kills':kills},open(R+'/killmap.json','w'),indent=1)
surv=[];ce=[];pend=[]
for n,g in status.items():
    ok=False
    if not g: continue
    if any(v!='COMPILE-ERROR' and v[1]=='NO-SUMMARY' for v in g.values()): pend.append(n); continue
    for f,v in g.items():
        if v=='COMPILE-ERROR': ce.append(n); ok=True; break
        if v[0]: ok=True
    if not ok: surv.append(n)
print('mutants with results:',len(status))
print('COMPILE-ERRORS:',ce)
print('PENDING/in-flight:',pend)
print('SURVIVORS:',len(surv)); print('\n'.join('  '+s for s in surv))
print('\nKILLS BY TEST:')
for tn,ms in sorted(kills.items()): print(f'  {tn}: {len(ms)}')
