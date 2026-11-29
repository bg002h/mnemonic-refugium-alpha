#!/bin/bash
# W-14 design §2.2, §5.5, §6.3, §6.4, §6.7: `mr create` on regtest with the regtest probe's test keys
# and seeds (BIP-39 test vectors). Usage: bash design/w14-tools/mrc.sh TEMPLATE [more create args]
# MR (environment) names the binary, default `mr`.
TPL="$1"; shift
exec "${MR:-mr}" create "$TPL" --network regtest --height 973352 --time 1793000000 --no-other-cards-on-these-paths --preset none --accept-12-word 1 --accept-12-word 2 --role alice=creator:A --role bob=heir:H --keys "@0=[73c5da0a/270028'/1'/0']tpubDCmd3DF5NCwVU66Y91PuGZPQTX2syRoWJ7uKava8bwmUEQii1FbxG3A15or8SqKqRL46RRd2jdy95CkoUNXFZ5e7bqHh4nMQvefXGQ8hC39" "@1=[b8688df1/270028'/1'/1']tpubDDBaBg1mkcLSAHWW7W3VH5hHaXpugFPDdvbYM1hXFgsyxsw8HJsuDWaTGkk8JthcLHojk6CZwxoMWq2KfNRcgsctVFjXeh4BoVv4h3YveNa" --seeds "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about,legal winner thank year wave sausage worth useful legal winner thank yellow" "$@"
