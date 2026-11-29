## Loss and theft (fold J, slice J3)

When a plate, a signer, a card copy, an mk1 plate, the journal or the root plate is lost,
stolen, destroyed, or may have been tampered with, start with `mr lost-or-stolen` (above)
and `mr procedure something-is-lost-or-stolen-first-steps`; the pages it leads to are under
`mr procedure` above. **Assumption: a thief can spend even when a passphrase protects the
item.** What each loss calls for:

| item | stolen | lost |
|---|---|---|
| a card copy, or an mk1 plate copy | documentation only (privacy: it shows the template, and with Pubkeys or an mk1 plate, xpubs and balances); an optional successor with new rounds for the exposed seats | urged to treat as stolen; the user decides |
| an ms1 seed plate | an urgent successor replacing that seat; sweep the shapes that use it | urged to treat as stolen; if the user declines: a successor when convenient, or a new ms1 plate |
| a signer holding a seed (the creator's or anyone's) | an urgent successor replacing that seat; sweep the shapes that use it | urged to treat as stolen; if the user declines: restore a signer from the seed's ms1 plate, or, for a seed a root made, from the root plate on the offline computer |
| the root plate | an urgent successor replacing every root-made seat (in effect a new seed set), with ordinary seeds or a new root | urged to treat as stolen, also when its whereabouts are unknown; if the user declines because it is known destroyed: re-back-up or move now |
| the root's passphrase, forgotten | n/a | documentation and a journal entry ("A forgotten passphrase" above) |

For every lost item the procedure **urges** the user to treat it as stolen; the user may decline. It is advice, not a refusal: `mr` refuses nothing because of it, and the user's choice and its date go in the journal. **Only "destroyed" is said differently**: an item lost, stolen, compromised (a signer or plate that may have been tampered with) or of unknown fate is named to `mr lost-or-stolen` plain, and urged as stolen; only an item the user knows was destroyed takes `--destroyed`. An item not named is presumed available.

### I lost my root plate

Run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`); it tells you whether this is an emergency. Name the item plain if it is lost, stolen or compromised (it is then treated as stolen), and with `--destroyed` only if you know it was destroyed.
Then follow `mr procedure something-is-lost-or-stolen-first-steps` and
`mr procedure the-root-plate-is-stolen`.

### I lost a seed plate

Run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`); it tells you whether this is an emergency. Name the item plain if it is lost, stolen or compromised (it is then treated as stolen), and with `--destroyed` only if you know it was destroyed.
Then follow `mr procedure something-is-lost-or-stolen-first-steps` and
`mr procedure a-seed-plate-or-signer-is-stolen`.

### I lost a signer

Run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`); it tells you whether this is an emergency. Name the item plain if it is lost, stolen or compromised (it is then treated as stolen), and with `--destroyed` only if you know it was destroyed.
Then follow `mr procedure something-is-lost-or-stolen-first-steps` and
`mr procedure a-seed-plate-or-signer-is-stolen`.

### A plate or signer may have been tampered with

Run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`); it tells you whether this is an emergency. Name the item plain if it is lost, stolen or compromised (it is then treated as stolen), and with `--destroyed` only if you know it was destroyed.
Then follow `mr procedure something-is-lost-or-stolen-first-steps` and
`mr procedure a-seed-plate-or-signer-is-stolen` (for the root plate,
`mr procedure the-root-plate-is-stolen`).

### The hot device, per shape

§7a *Hot device lost or stolen*, per shape: a lost child X compromises only the shapes that use a seat X fills; a successor replacing the hot seat (`--replace @<h>`, a new child, H-K, or, with the parent's seat, H-S) carries every other shape over; only the compromised shapes are swept, by the recipe's destination rule, whose (b) is now that successor.
The waypoint is the destination rule's (c), on a fresh seed. `mr lost-or-stolen` with `hot`
prints the successor's command (AT47); `member --compromised --for-spend` prints the
destination rule's (b) and (c) lines (under `mr member` above).

### Kit notes

On every card `create` or `upgrade` makes, each kit's notes end with these lines, after
every line the earlier rules print, in this order, each when its condition holds. **AT72**,
in each kit whose role is `creator`, on a card whose kit notes print the newer-card steps
(AT53: room above 0, or a later card):

```text
Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
```

**AT52**, in each kit whose role is `cosigner`, when the run has a `creator` role
(\<creator\> the `creator` role's name (the first such role in `--role` order) and \<heir\> each `heir` role's name, in `--role` order, joined as a list with "or" in place of "and" ("tell Bob or Carol"); with no `heir` role the
second sentence is left out):

```text
If any plate or signer of yours is lost or stolen, tell <creator> the same day, even if you rarely sign. If you cannot reach <creator>, tell <heir>
```

**AT73**, in every kit, when the run has a `creator` role:

```text
<creator>'s journal is kept with <creator>'s kit notes and a card copy. If something is lost or stolen, read its first page
```

---
