# Fold: Coldcard signs as the first matching wallet (2026-10-03)

Source: the M15 signet rehearsal thread's device finding (Coldcard Mk5,
6.6.1X EDGE, private signet), relayed with the operator's approval, and the
E49 build review's Nit on §7 `address` ("fills no seat" with several keys).

Verified against Coldcard firmware at tag `2026-08-31T1606-v6.6.1X`
(`shared/psbt.py`, `wallet.py`, `usb.py`, `actions.py`, `flow.py`, `auth.py`)
and the HWI 3.2.0 wheel (reviews r81, r82).

Changes in design/SPEC_refugium_mr1.md:
- New status entry "Device finding: a Coldcard signs as the first matching
  wallet", with build impact.
- §7 "The closing checklist": the Coldcard line after the Jade line.
- §7a "Rehearse before mainnet": the rehearsal signs a member whose script
  differs from the first-registered one's, and a multi-member spend as one
  PSBT per member.
- §9 Q4: the Coldcard device run is recorded.
- §7 `address`: "or to a card on which none of <keys> fills a seat".

Reviews: r81 (0/3/4/5, folded), r82 (0/0/1/4, folded), r83 (0/0/0/0).
