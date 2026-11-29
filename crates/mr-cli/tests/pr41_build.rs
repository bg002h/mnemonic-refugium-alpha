//! Spec PR 41 and spec PR 42 at the CLI (§7 "Input and output"): a card
//! string typed as the first value of `--keys`, `--seeds` or
//! `--sibling-keys` with no other card is refused by `upgrade` too, naming
//! the flag, in both spellings, exit 2, never echoed. Each test is one
//! TRACE row.

use crate::m11_common;

use m11_common::*;

/// A public md1 string (the (0, 0) md1 card of a test card).
const MD1: &str =
    "md15z874anyywql6hkvs3cel40veprj5qqcyntjsd9y4qhe3apzkk799hnktfndfg9c7jststeh4rff28";

/// §7 "Input and output" (spec PR 42 (1)): "with none the verb (`upgrade`
/// included) refuses, exit 2 and the value never echoed, \"no card was
/// given: the value of `<flag>` is an mr1 or md1 card string (not echoed),
/// and a card is the verb's own argument, not a value of a flag: give it
/// before the flags, or after them with another value\" … in the `--flag
/// value` and `--flag=value` spellings alike".
#[test]
fn pr42_upgrade_card_first_value_no_card() {
    for flag in ["--keys", "--seeds", "--sibling-keys"] {
        for eq in [false, true] {
            let mut a = vec![
                "upgrade".to_owned(),
                "--network".to_owned(),
                "testnet".to_owned(),
            ];
            if eq {
                a.push(format!("{flag}={MD1}"));
            } else {
                a.push(flag.to_owned());
                a.push(MD1.to_owned());
            }
            // Run as typed (no `--seeds -` conversion): the card check
            // comes before the seeds' own refusal (errata E92).
            let o = crate::seeds_stdin::run_raw(&a, "");
            let e = err(&o);
            assert_eq!(o.status.code(), Some(2), "{flag} {eq}: {e}");
            assert!(
                e.contains(&format!(
                    "no card was given: the value of `{flag}` is an mr1 or md1 card string (not echoed), and a card is the verb's own argument, not a value of a flag: give it before the flags, or after them with another value"
                )),
                "{flag} {eq}: {e}"
            );
            assert!(
                !e.contains("required arguments were not provided"),
                "{flag} {eq}: {e}"
            );
            assert!(!e.contains(MD1), "{flag} {eq}: echoed: {e}");
        }
    }
}
