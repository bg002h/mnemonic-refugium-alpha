# W-14 stage 1 spec: every walk 2b vector the spec publishes, run twice.
#
# Usage, from the repository root:
#   python3 -I design/w14-tools/stage1vectors.py            # both runs, compared
#   python3 -I design/w14-tools/stage1vectors.py --python   # run 1 only
#
# Walk 2b (design note §4.1; spec §5c *Root mode*, "Walk 2b"): child(P,
# coin, L) is the first BIP-85 24-word child of P at index i >= BASE(coin)
# = 270028 + 4096*coin whose letter (entropy byte 0 >> 4) is L.
#
# Run 1: pure Python (secp256k1, BIP-32, BIP-39 and BIP-85 of maskcheck.py,
# which reproduces the spec's published chain first links, design note §4.3).
# Run 2: the toolkit's own BIP-85 code, `mnemonic derive-child --application
# bip39 --length 24 --index i` and `mnemonic convert --to fingerprint`
# (mnemonic-toolkit, a separate Rust code base on the `bitcoin` crate), the
# letter read from word 1 of each child (its BIP-39 index >> 7). The two
# share only the BIP-39 English word list. Each root is first rebuilt from
# its definition (mask and tail, or the published entropy) and checked
# against the words and master fingerprint the spec publishes for it.
#
# What it does not cover: run 2 does not test a child's own master key for
# validity (BIP-32's invalid-key case, probability below 2^-127; run 1
# does); a passphrase is used only for the TREZOR vector; the FX fixture
# roots of crates/mr-cli/tests/root_fixtures (no spec text shows them; the
# build re-captures them).
import hashlib
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
exec(open(os.path.join(HERE, 'maskcheck.py')).read().split("for name,mask in")[0])
B58 = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz'
LET = 'ABCDEFGHIJKLMNOP'
TEST_XPRV = ('xprv9s21ZrQH143K2LBWUUQRFXhucrQqBpKdRRxNVq2zBqsx8HVqFk2uYo8kmbaLLHRdqtQpUm98'
             'uKfu3vca1LqdGhUtyoFnCNkfmXRyPXLjbKb')


def xprv(s):
    n = 0
    for ch in s:
        n = n * 58 + B58.index(ch)
    raw = n.to_bytes(82, 'big')
    data = raw[:-4]
    assert hashlib.sha256(hashlib.sha256(data).digest()).digest()[:4] == raw[-4:]
    return int.from_bytes(data[46:78], 'big'), data[13:45]


def entropy(mask, tail_bits):
    """Letter A, the 15-bit mask, then 237 tail bits (an int), as §5c."""
    v = (mask << 237) | tail_bits
    return v.to_bytes(32, 'big')


def master_pw(ent, pw):
    seed = hashlib.pbkdf2_hmac('sha512', ' '.join(mnemonic(ent)).encode(),
                               ('mnemonic' + pw).encode(), 2048)
    I = hmac.new(b'Bitcoin seed', seed, hashlib.sha512).digest()
    return int.from_bytes(I[:32], 'big'), I[32:]


def child_ok(ent32):
    seed = hashlib.pbkdf2_hmac('sha512', ' '.join(mnemonic(ent32)).encode(), b'mnemonic', 2048)
    I = hmac.new(b'Bitcoin seed', seed, hashlib.sha512).digest()
    k = int.from_bytes(I[:32], 'big')
    return 0 < k < N


def run1(k, c, coin, letters):
    base = 270028 + 4096 * coin
    out = {}
    for L in letters:
        for i in range(base, base + 4096):
            h = bip85_ent(k, c, i)
            if h is None or h[0] >> 4 != L or not child_ok(h[:32]):
                continue
            km, _ = master(h[:32])
            out[L] = (i, fp(km))
            break
        else:
            out[L] = None
    return out


def tk(args, stdin):
    r = subprocess.run(['mnemonic'] + args, input=stdin, capture_output=True, text=True)
    if r.returncode != 0:
        raise SystemExit('toolkit failed: %s: %s' % (args, r.stderr))
    return r.stdout


def tk_child(src, pw, i):
    node, value = src
    args = ['derive-child', '--from', node + '=-', '--application', 'bip39', '--length', '24',
            '--index', str(i)]
    if pw:
        args += ['--passphrase', '@env:W14_PW']
        os.environ['W14_PW'] = pw
    return tk(args, value + '\n').split('\n')[0].strip()


def tk_fp(words):
    o = tk(['convert', '--from', 'phrase=-', '--to', 'fingerprint', '--template', 'bip84'], words + '\n')
    return o.split('fingerprint:')[1].split()[0]


def run2(src, pw, coin, letters):
    base = 270028 + 4096 * coin
    want = set(letters)
    out = {}
    step = 64
    i = base
    with ThreadPoolExecutor(max_workers=24) as ex:
        while want and i < base + 4096:
            idx = list(range(i, min(i + step, base + 4096)))
            kids = list(ex.map(lambda j: tk_child(src, pw, j), idx))
            for j, w in zip(idx, kids):
                L = WL.index(w.split()[0]) >> 7
                if L in want:
                    out[L] = (j, w)
                    want.discard(L)
            i += step
        fps = dict(zip(out, ex.map(lambda L: tk_fp(out[L][1]), list(out))))
    return {L: (out[L][0], fps[L]) for L in out}


def bits_of(words):
    v = 0
    for w in words:
        v = (v << 11) | WL.index(w)
    return v


# The roots the spec publishes (§5c *Root mode*), each with its letters and
# the words and master fingerprint the spec gives for it.
pills22 = bits_of(WL[0:22])           # 242 bits; the tail is the first 237
dice_sha = hashlib.sha256(('123456' * 16 + '123').encode()).digest()
coins = 0
for n in range(237):
    coins = (coins << 1) | (n % 2)
ROOTS = [
    # name, entropy or 'xprv', passphrase, letters, published head/tail words, published fp
    ('BIP-85 test xprv', 'xprv', '', range(1, 16), None, '627ef3a6'),
    ('abandon x23 art', bytes(32), '', range(1, 16), ('abandon', 'art'), '5436d724'),
    ('mask {B, D} (zero tail)', entropy(0x5000, 0), '', (2 - 1, 4 - 1), ('anxiety', 'actual'), 'e99e4776'),
    ('mask {B ... H} (zero tail)', entropy(0x7f00, 0), '', range(1, 8), ('avocado', 'awful'), '35086045'),
    ('mask {B ... P} (zero tail)', entropy(0x7fff, 0), '', range(1, 16), ('avocado', 'apart'), '919d98ca'),
    ('--from coins {B, D}', entropy(0x5000, coins), '', (1, 3), ('anxiety', 'evoke'), '67db4865'),
    ('--from dice {B, D}', entropy(0x5000, int.from_bytes(dice_sha, 'big') >> 19), '', (1, 3),
     ('anxiety', 'joy'), '432124d8'),
    ('--from dice {B, D}, passphrase TREZOR', entropy(0x5000, int.from_bytes(dice_sha, 'big') >> 19),
     'TREZOR', (1, 3), ('anxiety', 'joy'), 'a80f1dc9'),
    ('--from pills {B, D}', entropy(0x5000, pills22 >> 5), '', (1, 3), ('anxiety', 'bind'), '7a39df0e'),
    ('--from pills {B ... H}', entropy(0x7f00, pills22 >> 5), '', range(1, 8), ('avocado', 'arm'), '128017c0'),
]
PUBLISHED_ENTROPY = {
    '--from coins {B, D}': '0a000aaa',
    '--from dice {B, D}': '0a000ab11a6c617a33ec6eb6f7b2448af5e69d538e9e0100eacd439f011c88bb',
    '--from pills {B, D}': '0a000000008020060100280600e0200480a0160300680e01e040088120260500',
}


def main():
    both = '--python' not in sys.argv
    bad = 0
    for name, e, pw, letters, ends, pfp in ROOTS:
        if e == 'xprv':
            k, c = xprv(TEST_XPRV)
            src = ('xprv', TEST_XPRV)
        else:
            ws = mnemonic(e)
            if ends and (ws[0], ws[-1]) != ends:
                print('ROOT MISMATCH', name, ws[0], ws[-1]); bad += 1
            pe = PUBLISHED_ENTROPY.get(name)
            if pe and not e.hex().startswith(pe):
                print('ENTROPY MISMATCH', name, e.hex()); bad += 1
            k, c = master_pw(e, pw)
            src = ('phrase', ' '.join(ws))
        if fp(k) != pfp:
            print('FP MISMATCH', name, fp(k), pfp); bad += 1
        print('%s (master fp %s)' % (name, fp(k)))
        for coin in (0, 1):
            r1 = run1(k, c, coin, letters)
            line = '; '.join('%s %d %s' % (LET[L], *r1[L]) for L in letters)
            print('  coin %d: %s' % (coin, line))
            if both:
                r2 = run2(src, pw, coin, letters)
                diff = [LET[L] for L in letters if r1[L] != r2.get(L)]
                if diff:
                    print('  RUN 2 DIFFERS at', diff, {LET[L]: r2.get(L) for L in letters}); bad += 1
    print('run 2 (toolkit) ' + ('agrees with run 1 on every value' if both and not bad else
                                 'not run' if not both else 'DIFFERS: %d' % bad))
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
