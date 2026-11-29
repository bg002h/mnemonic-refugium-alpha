# W-14 design helper: secp256k1, BIP-32, BIP-39 and BIP-85 in pure Python (grown2b.py loads the part before the demo loop).
import hashlib, hmac, struct
# secp256k1
P=0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFC2F
N=0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
G=(0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8)
def add(p,q):
    if p is None: return q
    if q is None: return p
    if p[0]==q[0] and (p[1]+q[1])%P==0: return None
    if p==q: l=(3*p[0]*p[0]*pow(2*p[1],P-2,P))%P
    else: l=((q[1]-p[1])*pow(q[0]-p[0],P-2,P))%P
    x=(l*l-p[0]-q[0])%P; return (x,(l*(p[0]-x)-p[1])%P)
def mul(k):
    r=None; a=G
    while k:
        if k&1: r=add(r,a)
        a=add(a,a); k>>=1
    return r
def pub(k):
    x,y=mul(k); return bytes([2+(y&1)])+x.to_bytes(32,'big')
def fp(k): return hashlib.new('ripemd160',hashlib.sha256(pub(k)).digest()).digest()[:4].hex()
import os
words=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','vendor','bip39','src','language','english.rs')).read()
import re
WL=re.findall(r'"([a-z]+)"',words)
assert len(WL)==2048, len(WL)
def mnemonic(ent):
    cs=hashlib.sha256(ent).digest()[0]
    bits=int.from_bytes(ent,'big')<<8|cs
    return [WL[(bits>>(11*(23-i)))&2047] for i in range(24)]
def master(ment,pw=''):
    seed=hashlib.pbkdf2_hmac('sha512',' '.join(mnemonic(ment)).encode(),('mnemonic'+pw).encode(),2048)
    I=hmac.new(b'Bitcoin seed',seed,hashlib.sha512).digest()
    k=int.from_bytes(I[:32],'big'); assert 0<k<N
    return k,I[32:]
def ckdh(k,c,i):
    I=hmac.new(c,b'\x00'+k.to_bytes(32,'big')+struct.pack('>I',i|0x80000000),hashlib.sha512).digest()
    il=int.from_bytes(I[:32],'big'); kk=(il+k)%N
    if il>=N or kk==0: return None
    return kk,I[32:]
def bip85_ent(k,c,idx):
    for i in (83696968,39,0,24,idx):
        r=ckdh(k,c,i); 
        if r is None: return None
        k,c=r
    return hmac.new(b'bip-entropy-from-k',k.to_bytes(32,'big'),hashlib.sha512).digest()
def root(mask):
    e=bytearray(32)
    for l in range(1,16):
        if mask&(1<<(15-l)):
            b=3+l; e[b//8]|=1<<(7-b%8)
    return bytes(e)
for name,mask in (('{B,D}',0x5000),('{B..H}',0x7f00),('{B..P}',0x7fff)):
    e=root(mask); k,c=master(e)
    print(name, ' '.join(mnemonic(e)[:2]), 'fp', fp(k))
    # first B-child at/after 270028 (chain's first link = 2b's first link)
    for base in (270028,278220):
        i=base
        while True:
            h=bip85_ent(k,c,i)
            if h and h[0]>>4==1: break
            i+=1
        print('   first B >= %d: index %d  child ent[0:4]=%s'%(base,i,h[:4].hex()))
    h=bip85_ent(k,c,278220); print('   child at 278220 ent[0:4]=%s letter=%d'%(h[:4].hex(),h[0]>>4))
