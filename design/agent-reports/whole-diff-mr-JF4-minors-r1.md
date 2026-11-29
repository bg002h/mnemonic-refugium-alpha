# Whole-diff review: JF4 Minors batches P1 and P2, r1
Range 5bb4eea..7b6b7ef (+ ae91c65 spot check). Verdict: C=0 I=0 M=6 N=4
See the handback message of the reviewer for the full text; findings:
M1 upgrade: a damaged string in a positional chunked md1 card is reported as "holds strings of 2 md1 cards ... --witness-md1" (regression; before: BCH checksum failed). upgrade.rs md1_card_count / uprun.rs:76.
M2 R4-18 advice `mr export MR1_CARD --next 0:A/24/0:86:0` does not run as printed (no --network, no --seeds: "export needs the keys").
M3 Checklist quotes "RECORDS_OR_PLATES_FOR_EVERY_SEAT" as one --keys value; filling it with several keys inside the quotes hits P1's own R4-4 refusal; EVERY_EXTRA_PLATE left unquoted.
M4 R4-8a: card as first value of --seeds/--keys no longer hoisted: deviates from spec text (moved to positional); not listed as owner choice; with no positional card clap says "required arguments: <mr1>".
M5 ae91c65: hot child kit line "type seed K's words" is ambiguous (K is the child's own letter; no seed K exists among the user's seeds).
M6 R4-6d: strings joined by ',' when the groups are space-separated ("..xxxx,mk1q yyyy") still "invalid HRP".
