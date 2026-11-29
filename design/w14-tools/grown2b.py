# W-14 design §4.3. Usage, from the repository root: python3 -I design/w14-tools/grown2b.py art|xprv
# Walk 2b at BASE(coin)=270028+4096*coin (R3 revised), letters B..P; independent check, pure Python.
import hashlib, hmac, struct, re, sys
import os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'maskcheck.py')).read().split("for name,mask in")[0])
B58='123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz'
def b58dec(s):
    n=0
    for ch in s: n=n*58+B58.index(ch)
    b=n.to_bytes(82,'big'); return b[-82:]
def xprv(s):
    raw=b58dec(s)[-82:]; raw=raw[-82:]
    data=raw[:-4]; assert hashlib.sha256(hashlib.sha256(data).digest()).digest()[:4]==raw[-4:]
    return int.from_bytes(data[46:78],'big'), data[13:45]
def child_fp(ent32):
    k,c=master(ent32); return fp(k)
def grown(k,c,coin,L):
    base=270028+4096*coin
    for i in range(base,base+4096):
        h=bip85_ent(k,c,i)
        if h is None: continue
        if h[0]>>4!=L: continue
        return i, h[:32]
def show(name,k,c):
    print(name,'master fp',fp(k))
    for coin in (0,1):
        out=[]
        for L in range(1,16):
            i,e=grown(k,c,coin,L)
            out.append('%s %d %s'%('ABCDEFGHIJKLMNOP'[L],i,child_fp(e)))
        print('  coin',coin,'; '.join(out))
which=sys.argv[1]
if which=='art':
    e=bytes(32); k,c=master(e); assert ' '.join(mnemonic(e)).endswith('art'); show('abandon x23 art',k,c)
elif which=='xprv':
    k,c=xprv('xprv9s21ZrQH143K2LBWUUQRFXhucrQqBpKdRRxNVq2zBqsx8HVqFk2uYo8kmbaLLHRdqtQpUm98uKfu3vca1LqdGhUtyoFnCNkfmXRyPXLjbKb'); show('BIP-85 test xprv',k,c)
