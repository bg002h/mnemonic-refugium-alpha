# IDEA — Tiered, deniable Refugium wallet file

> Idea note, 2026-09-27, from the operator. Not a spec, not reviewed. The
> file lives with the Refugium wallet software, never on a plate
> (operator, 2026-09-27).

## What the operator wants

Three tiers of one wallet file, each opened by its own password, where a
higher password also opens every lower tier, and where someone holding the
file and a lower password cannot tell whether higher tiers exist:

| tier | holds | opened by |
|---|---|---|
| 1 | labels, account xpubs: a watch-only view | password 1, 2 or 3 |
| 2 | descriptors, wallet policies, the `mr1` card | password 2 or 3 |
| 3 | seeds, xprvs, other spending secrets | password 3 |

## What is not worth encrypting in tiers

Epochs and slots. Every member is derived deterministically from the `mr1`
card and the account xpubs, so anyone who can read tier 2 can derive every
member. Hiding some epochs behind another password hides nothing. For the
same reason, tier 1's xpubs plus an `mr1` card from elsewhere (a plate)
reveal what tier 2 holds; tier 2 protects against someone who has the file
but not the card.

## Sketch: nested key wrapping in a fixed-size container

- **Keys.** Each tier's section is sealed (AEAD, e.g. XChaCha20-Poly1305)
  with its own random key K₁, K₂, K₃. Each password goes through Argon2id to
  a password key P₁, P₂, P₃.
- **Wrapping.** P₁ wraps K₁. P₂ wraps K₂ and K₁. P₃ wraps K₃, K₂ and K₁.
  So password 2 opens tiers 1 and 2, password 3 opens all three, and a weak
  tier-1 password can never reveal a higher tier.
- **One fixed-size container.** Every file has the same size and layout
  whether it has one, two or three tiers: a header, tier 1's sealed
  section, and a region of random bytes. Format version and KDF parameters
  are identical for all files.
- **Hidden tiers.** Tiers 2 and 3 live in the random region. Each password
  derives, besides its key, a slot position there (with a salt read from a
  fixed offset of the region); the slot holds that tier's wrapped keys and
  its sealed section. Without the password, a slot is indistinguishable
  from the random fill every file carries, so nothing reveals how many
  tiers exist.
- **Opening.** Given any password, the app runs the same KDFs, tries tier
  1's header and every possible slot, and opens whatever authenticates; a
  failed check looks the same as "no such tier". The work is the same
  whichever password is given.

## Why deniability is plausible here

In a Refugium set the owners usually sign on hardware signers, so a file
without tier 3, or showing only tier 1, is the normal state, not a
suspicious one.

## What breaks deniability (to design against)

- **Writes.** Saving the file with only a lower tier open must never touch
  the random region, or it destroys a hidden tier; saving with higher tiers
  open must rewrite the region so its bytes stay random-looking. (The same
  problem as VeraCrypt hidden volumes.)
- **Size or timing.** Constant size; constant work on open.
- **Side channels outside the file.** App logs, recent-files lists, swap,
  crash dumps, a signing history showing spends a lower tier could not have
  made, or a coordinator that remembers a spend capability.
- **Related passwords.** A higher password must not be a lower one plus a
  few characters, or it is guessable from the lower one; each needs enough
  entropy on its own.
- **Coercion realism.** Deniability protects against someone who cannot
  prove more exists; it does not protect against someone who assumes it
  does.

## Open

1. What exactly goes in tier 3 for a hardware-signer setup.
2. Whether the random region also carries decoy data by default.
3. Whether tier 1 should be optional (a file whose visible tier is empty).
