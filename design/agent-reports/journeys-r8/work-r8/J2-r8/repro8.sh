# usage: bash repro8.sh N1|N2   (run from /home/claude/journeys/work/J2-r8)
MR=/home/claude/mnemonic-refugium/target/debug/mr; MK=/home/claude/tools/bin/mk
case "$1" in
N1)
  # each holder exported at their TYPED number's path and minted their own plate (stub 4e50fe02, the card's (0,0) stub)
  i=0; while IFS= read -r l; do j=${l%%=*}; r=${l#*=}; fp=${r:1:8}; path=$(echo "$r" | sed -E 's/^\[[0-9a-f]{8}\/([^]]*)\].*/\1/'); x=${r##*]}
    $MK encode --xpub "$x" --origin-fingerprint $fp --origin-path "m/$path" --policy-id-stub 4e50fe02 2>/dev/null | grep '^mk1' | paste -sd' ' > tp_${j#@}.txt; done < kc_typedpaths.keys
  B=(create --network testnet "$(cat tmpl.txt)" --height 916000 --time 1759300000 --slots slots_c.txt --delta-blocks 65536 --no-other-cards-on-these-paths --seeds "$(cat seedsc.txt)" --role alice=creator:C --role bob=cosigner:I --role carol=cosigner:E --role heidi=heir:A --role victor=heir:J --reorder-slot --far-slot --lockup-slot)
  echo "== bound by the holders' typed numbers:"; $MR "${B[@]}" --keys "@0=$(cat tp_0.txt)" "@1=$(cat tp_1.txt)" "@2=$(cat tp_2.txt)" "@3=$(cat tp_3.txt)" "@4=$(cat tp_4.txt)" 2>&1 | tail -1
  echo "== following the lead (rebind):"; $MR "${B[@]}" --keys "@1=$(cat tp_0.txt)" "@2=$(cat tp_1.txt)" "@0=$(cat tp_2.txt)" "@4=$(cat tp_3.txt)" "@3=$(cat tp_4.txt)" 2>/dev/null | sed -n '/^role table/,/^from now/p' | grep '@[34] (typed'; echo "exit=${PIPESTATUS[0]}" ;;
N2)
  S=(create --network testnet "$(cat tsmall.txt)" --height 916000 --time 1759300000 --keys-file ksmall.keys --delta-blocks 65536 --no-other-cards-on-these-paths --seat-map C,A,J --role alice=creator:C --role heidi=heir:A --role victor=heir:J --slots rsmall.txt)
  $MR "${S[@]}" 2>&1 | grep "ends at\|^set id"; echo "== --check-all-epochs"; $MR "${S[@]}" --check-all-epochs 2>&1 | tail -1
  echo "== hand-out at epoch 7613 slot 1"; $MR address "$(cat cards.txt)" --network testnet --epoch 7613 --slot 1 --index 0 --height 916000 --time 1759300000 --beyond-horizon --seeds "$(cat seed_alice.txt),$(cat seed_heidi.txt),$(cat seed_victor.txt)" 2>&1 | tail -1 ;;
esac
