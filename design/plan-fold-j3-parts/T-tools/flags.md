| Flag | Purpose |
|---|---|
| `[mr1 strings and ITEMs]...` | The card's mr1 strings, in the order of its chunks, and the ITEMs, in any order: root, hot, card, journal, @\<i\>, ms1@\<i\>, signer@\<i\>, mk1@\<i\> (\<i\> a card seat number), or the hot seat's parent by its letter as @\<L\>, ms1@\<L\> or signer@\<L\> |
| `--card <mr1>` | Another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card |
| `--network <NETWORK>` | Network: main (default; `mainnet` is accepted too), signet, testnet or regtest [default: main] |
| `--destroyed <ITEM>` | An item you know was destroyed (one ITEM per flag; repeat the flag for each). Name an item lost, stolen, compromised or of unknown fate plain, without this flag |
| `--root-letters <L,…>` | The letters this set's roots made, as every line "root … made letters …" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named |
| `--held <seats>...` | The seats whose seeds you hold now, as a plate or on a signer of yours (@\<i\>,@\<j\>, seats of the positional card), or none. Reads every value up to the next flag, and may be repeated |
| `--height <H>` | The tip's block height (`blocks` in your node's `bitcoin-cli getblockchaininfo`); no tip check runs |
| `--time <T>` | The tip's median time past, unix seconds (`mediantime` in your node's `bitcoin-cli getblockchaininfo`) |
