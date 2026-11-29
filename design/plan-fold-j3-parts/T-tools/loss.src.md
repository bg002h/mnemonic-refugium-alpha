## Loss and theft (fold J, slice J3)

When a plate, a signer, a card copy, an mk1 plate, the journal or the root plate is lost,
stolen, destroyed, or may have been tampered with, start with `mr lost-or-stolen` (above)
and `mr procedure something-is-lost-or-stolen-first-steps`; the pages it leads to are under
`mr procedure` above. **Assumption: a thief can spend even when a passphrase protects the
item.** What each loss calls for:

{{TABLE:| item | stolen | lost |}}

{{S:For every lost item the procedure **urges** the user to treat it as stolen; the user may decline.|An item not named is presumed available.}}

### I lost my root plate

{{QE:Run `mr lost-or-stolen` with every card in your kit|only if you know it was destroyed}}.
Then follow `mr procedure something-is-lost-or-stolen-first-steps` and
`mr procedure the-root-plate-is-stolen`.

### I lost a seed plate

{{QE:Run `mr lost-or-stolen` with every card in your kit|only if you know it was destroyed}}.
Then follow `mr procedure something-is-lost-or-stolen-first-steps` and
`mr procedure a-seed-plate-or-signer-is-stolen`.

### I lost a signer

{{QE:Run `mr lost-or-stolen` with every card in your kit|only if you know it was destroyed}}.
Then follow `mr procedure something-is-lost-or-stolen-first-steps` and
`mr procedure a-seed-plate-or-signer-is-stolen`.

### A plate or signer may have been tampered with

{{QE:Run `mr lost-or-stolen` with every card in your kit|only if you know it was destroyed}}.
Then follow `mr procedure something-is-lost-or-stolen-first-steps` and
`mr procedure a-seed-plate-or-signer-is-stolen` (for the root plate,
`mr procedure the-root-plate-is-stolen`).

### The hot device, per shape

§7a *Hot device lost or stolen*, per shape: {{S:a lost child X compromises only the shapes that use a seat X fills;|whose (b) is now that successor.}}
The waypoint is the destination rule's (c), on a fresh seed. `mr lost-or-stolen` with `hot`
prints the successor's command (AT47); `member --compromised --for-spend` prints the
destination rule's (b) and (c) lines (under `mr member` above).

### Kit notes

On every card `create` or `upgrade` makes, each kit's notes end with these lines, after
every line the earlier rules print, in this order, each when its condition holds. **AT72**,
in each kit whose role is `creator`, on a card whose kit notes print the newer-card steps
(AT53: room above 0, or a later card):

```text
{{Q:Yearly: run `mr export` with every card of this set, retired ones included|to the live card}}
```

**AT52**, in each kit whose role is `cosigner`, when the run has a `creator` role
({{S:<creator> the `creator` role's name|("tell Bob or Carol")}}; with no `heir` role the
second sentence is left out):

```text
{{Q:If any plate or signer of yours is lost or stolen|tell <heir>}}
```

**AT73**, in every kit, when the run has a `creator` role:

```text
{{Q:<creator>'s journal is kept with|read its first page}}
```

---
