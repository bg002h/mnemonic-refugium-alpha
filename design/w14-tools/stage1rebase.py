# W-14 stage 1 build: the fold J guards' bases under walk 2b (spec §11.1
# *Vectors and tests that change*, Build impact (2); spec fold r4).
#
# Usage, from the root of the build's tree, after the four base files have
# been re-captured at their fold J commits with probe a and copied in, as
# §11.1 says:
#   python3 -I design/w14-tools/stage1rebase.py
# It (1) checks each base file's SHA-256 and exits 1 naming any file that
# differs, and (2) rewrites in crates/mr-cli/tests/fj1_guard.rs the 18
# values walk 2b changes in two literal tables: J3_CARD_SEAT_HASHED_LINES
# (j3's card id and two shape ids) and SEAT_CHECK_LINES (three xpubs and
# twelve seat checks of j3 and j4). Each old value must occur exactly as
# often as listed; a second run finds only the new values and changes
# nothing. On success it prints
#   stage1rebase: 4 bases match; fj1_guard.rs: 18 values walk 2b's
#
# Measured 2026-10-28 (fold r4): the four files, captured as §11.1 says by
# review r4 S2 and again by fold r4 from separate scratch clones, are
# byte-identical; each capture test run there without probe a rewrites its
# committed base byte for byte. On 55978b3c with probe a (walk 2b's loop
# alone), these four files and these 18 values make
# fj1_first_card_bytes_unchanged, fj1_first_card_outputs_gain_only_j1_lines,
# fj2_root_outputs_gain_only_j2_lines and fj3_kit_outputs_gain_only_j3_lines
# pass.
#
# What it does not cover: it captures nothing (§11.1's per-base commands
# do); it changes no guard's comparison, only these values; the guards'
# handling of stage 1's new texts (they are also among the 74 tests of
# probe c) is the stage 1 plan's.
import hashlib
import os
import sys

GUARD = 'crates/mr-cli/tests/fj1_guard.rs'

# (path, walk 2b SHA-256, the fold J base's SHA-256)
BASES = [
    ('crates/mr-cli/tests/fj1_base/runs.json',
     '6a276545f346866ecbd274c0878a23671429c99fa7464a1af2ded942bd4c4879',
     'fa40a9294209a574f67c8d08a486f6c7de46709f1a1829d9722cdee828294b4b'),
    ('crates/mr-cli/tests/fj1_base/cards.json',
     'df7dda221100d9ae8619ae66eef1353095a2af225ad8cd2534d03df508b83ebe',
     'e52534d62b581c304aae300eef0b1ec375e4280b3efda03ed7e06d2c0fecd757'),
    ('crates/mr-cli/tests/fj2_base/runs.json',
     'b7225955f4a0f13de74e0797322843e0927bb84eb9c23f12da5fbc366adc994a',
     '24db0033bc03e2b274d2db13727189b4395b7771635e81f3f64f0f3cf440bfee'),
    ('crates/mr-cli/tests/fj3_base/kits.json',
     'd06519e591799825d3c2ee029ac8778afcc173404543c6cb2e5e428de45d9786',
     '02002d3a8dc18cb562a27e58693a880cdc8cc7064abdcd8aee64f550e37f0a56'),
]

# (fold J value, walk 2b value, occurrences in fj1_guard.rs)
VALUES = [
    # J3_CARD_SEAT_HASHED_LINES: j3's card id, shape 1's id, shape 2's id
    ('51b62c5e', '172aeef0', 4),
    ('f73e2a07', '1dfd4ae0', 2),
    ('4bf89142', '2ba4d2da', 2),
    # SEAT_CHECK_LINES: j3 seats @0 to @3, then j4 seats @0 and @1; per seat
    # its xpub when walk 2b changes it, then the base's and the head's seat check
    (
        'sc:a3c0-184e-d864-0ab7-55b0-6360-fd1d-7de7',
        'sc:a1fc-a99c-afe5-c7b8-6729-d88d-a070-e5a6',
        1,
    ),
    (
        'sc:a3c0-184e-d864-0ab7-10a2-8e3a-c243-2d9b',
        'sc:a1fc-a99c-afe5-c7b8-b142-de70-eac0-09e5',
        1,
    ),
    (
        'tpubDD2Q1ioNEWWWEpNPDd6VfGwjmnQYENSgijtJa5hJq3NBMj8i7v1CNchz8GDmrFtmEqguhWL7TKmqKyDgYyZ5AydCy2GoKLBJKJbs3tmhsFp',
        'tpubDCwom2f9c1jpJz26r2veM4R2afgkr7q9m1FpXhAmyJxJ6uXMrNdshYqKMssERUoav9NhzeAcULnmgtwaXCV4Wqv4LpUEcF327yLtjVan282',
        2,
    ),
    (
        'sc:cfb2-05b1-48e5-0731-0c61-911a-a5dd-104c',
        'sc:2f65-4e04-9141-329a-ae6b-2b60-6af5-7a81',
        1,
    ),
    (
        'sc:cfb2-05b1-48e5-0731-c183-69ad-03f8-c88d',
        'sc:2f65-4e04-9141-329a-bd31-38da-2206-214b',
        1,
    ),
    (
        'sc:732d-8a5b-f1c1-d7f2-64d8-0cba-1ec0-494b',
        'sc:7db4-a6a8-04cb-030b-32e5-18e0-b0aa-10bf',
        1,
    ),
    (
        'sc:732d-8a5b-f1c1-d7f2-9e16-adf2-8004-88c5',
        'sc:7db4-a6a8-04cb-030b-379d-7394-e32c-307d',
        1,
    ),
    (
        'tpubDD4juGKpR7zNUMXi4U1n1wXtd8WikZA5zuLe5muqJjfkYaNHMJTEyqr8GpcbXSDe6hGcBvme7AGDRyqGTEH7Vp3DGPSsU8anXmvDoVb5pp7',
        'tpubDCnVmXwkSsptWjeBBVPE2Dw5nqkVa4jLarZXasGPVUYwkYzxbuZPgCTmPeBhmUhvGPeHxvoNq2WHSsw7EnW4WBPGEXogjUwiiBsUdrCt5m1',
        2,
    ),
    (
        'sc:ba5f-bd45-ba09-58ae-7bdd-a082-2b30-8744',
        'sc:d356-2cc1-dc68-d6f9-8d45-b7f5-9761-f3ce',
        1,
    ),
    (
        'sc:ba5f-bd45-ba09-58ae-51b6-f067-b527-df69',
        'sc:d356-2cc1-dc68-d6f9-b039-df18-d0e0-6444',
        1,
    ),
    (
        'sc:cb98-0b18-e0b3-b8e4-0f8d-d0d6-2795-3a33',
        'sc:0ae2-c785-a7c7-4699-ed73-e034-c542-286f',
        1,
    ),
    (
        'sc:cb98-0b18-e0b3-b8e4-9c10-b3ab-f0aa-2766',
        'sc:0ae2-c785-a7c7-4699-3e7b-d7f8-21f0-be46',
        1,
    ),
    (
        'tpubDCqg5YEwxgJG4EAN1yfEXmNoTiCXQjg6nd8thGZaxYHdsDamVsbkVGxeE8545mRwxn77P8oppE7HPXgCBuTv3BAejGGSGuPdBimrVHfSpb2',
        'tpubDC6dDj85nGwmN9agYt8kWTn5nXp59M1UEXJjT5VcsYys4XSnmxZS3YD3ygHsXLWuGh48yS34DJHg3GCcyVg146Xdddzyc2KN6rzbwxjB6VH',
        2,
    ),
    (
        'sc:3701-a046-d53e-92aa-0916-5df0-78bc-616f',
        'sc:bf89-233a-29c4-45f2-18fb-1181-a1df-8154',
        1,
    ),
    (
        'sc:3701-a046-d53e-92aa-1ef0-45e7-cef3-9437',
        'sc:bf89-233a-29c4-45f2-9ac9-6176-3ca0-a4ae',
        1,
    ),
]


def main():
    if not os.path.isfile(GUARD):
        sys.exit('stage1rebase: run from the root of the build tree (%s not found)' % GUARD)
    bad = []
    for path, want, old in BASES:
        got = hashlib.sha256(open(path, 'rb').read()).hexdigest()
        if got == old:
            bad.append('%s: still the fold J base; re-capture it as spec §11.1 says' % path)
        elif got != want:
            bad.append('%s: SHA-256 %s, want %s; re-capture it as spec §11.1 says' % (path, got, want))
    if bad:
        sys.exit('stage1rebase: ' + '\n'.join(bad))
    s = open(GUARD, encoding='utf-8').read()
    for old, new, n in VALUES:
        o, w = s.count(old), s.count(new)
        if o == n and w == 0:
            s = s.replace(old, new)
        elif not (o == 0 and w == n):
            sys.exit('stage1rebase: %s: %s found %d times and %s %d times, want %d of one and 0 of the other'
                     % (GUARD, old, o, new, w, n))
    open(GUARD, 'w', encoding='utf-8').write(s)
    print('stage1rebase: 4 bases match; fj1_guard.rs: %d values walk 2b\'s' % len(VALUES))


if __name__ == '__main__':
    main()
