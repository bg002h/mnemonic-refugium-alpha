//! CLI half of the signature stub (`scripts/api-stub-check.sh` mounts it as
//! `mod api_stub_cli;` in `mr-cli`'s `main.rs`): B1's `take_request`, `request`
//! and `view` on the clap twins, with their real bodies, so the compiler checks
//! that each request mirrors its twin field for field (the destructuring
//! patterns name every field, with no `..`), and B2's `TerminalIo`.
//! What it does NOT check: the delegating wrappers B1-6 adds (in the stub they
//! would collide with the twins' own methods, which B1-4 moves away), the
//! heir-file half of `TerminalIo` (it needs B2-5's visibility change), and
//! `run_args` (its body calls the API with the real, moved types).
#![allow(dead_code, unused_imports, unused_variables)]

use mr_codec::api_stub::app::io::Io;
use mr_codec::api_stub::app::request::*;
use std::mem::take;

impl crate::create::CreateArgs {
    /// B1-2: moves every field into a `CreateRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> CreateRequest {
        let crate::create::CreateArgs { template, template_preset, shapes, room, addendum_to, supersedes, replace, card, no_other_addenda, no_other_retired_cards, shape_flag_order, root, root_label_set_id, root_first_card, root_letters, grown, epochs, delta_blocks, delta_seconds, height, time, keys, round, sibling, sibling_keys, no_other_cards_on_these_paths, min_lead, accept_deadline, small_delta, accept_stub_mismatch, accept_tip, slots, preset, anchor_height, anchor_time, seat_map, word1, accept_typed_letter, same_seed, lockup_slot, lockup_no_window, reorder_slot, far_slot, open_slot, accept_set_end, accept_anchor, own_wallet, check_all_epochs, role, heir_card, seeds, passphrase, accept_12_word, no_fingerprints, horizon, min_deposit, bundle_card, bundle_account, hot_child, hot, hot_on, hot_record, hot_key, hot_parent_passphrase, hot_parent_fp, retire_child, first_hot_child, compromised, hot_cold_seed, heir_holds_hot_path, card_order, key_owner } = self;
        CreateRequest {
            template: take(template),
            template_preset: take(template_preset),
            shapes: take(shapes),
            room: take(room),
            addendum_to: take(addendum_to),
            supersedes: take(supersedes),
            replace: take(replace),
            card: take(card),
            no_other_addenda: take(no_other_addenda),
            no_other_retired_cards: take(no_other_retired_cards),
            shape_flag_order: take(shape_flag_order),
            root: take(root),
            root_label_set_id: take(root_label_set_id),
            root_first_card: take(root_first_card),
            root_letters: take(root_letters),
            grown: take(grown),
            epochs: take(epochs),
            delta_blocks: take(delta_blocks),
            delta_seconds: take(delta_seconds),
            height: take(height),
            time: take(time),
            keys: keys.take_request(),
            round: take(round),
            sibling: take(sibling),
            sibling_keys: take(sibling_keys),
            no_other_cards_on_these_paths: take(no_other_cards_on_these_paths),
            min_lead: take(min_lead),
            accept_deadline: take(accept_deadline),
            small_delta: take(small_delta),
            accept_stub_mismatch: take(accept_stub_mismatch),
            accept_tip: take(accept_tip),
            slots: take(slots),
            preset: take(preset),
            anchor_height: take(anchor_height),
            anchor_time: take(anchor_time),
            seat_map: take(seat_map),
            word1: take(word1),
            accept_typed_letter: take(accept_typed_letter),
            same_seed: take(same_seed),
            lockup_slot: take(lockup_slot),
            lockup_no_window: take(lockup_no_window),
            reorder_slot: take(reorder_slot),
            far_slot: take(far_slot),
            open_slot: take(open_slot),
            accept_set_end: take(accept_set_end),
            accept_anchor: take(accept_anchor),
            own_wallet: take(own_wallet),
            check_all_epochs: take(check_all_epochs),
            role: take(role),
            heir_card: take(heir_card),
            seeds: seeds.take_request(),
            passphrase: take(passphrase),
            accept_12_word: take(accept_12_word),
            no_fingerprints: take(no_fingerprints),
            horizon: take(horizon),
            min_deposit: take(min_deposit),
            bundle_card: take(bundle_card),
            bundle_account: take(bundle_account),
            hot_child: take(hot_child),
            hot: take(hot),
            hot_on: take(hot_on),
            hot_record: take(hot_record),
            hot_key: take(hot_key),
            hot_parent_passphrase: take(hot_parent_passphrase),
            hot_parent_fp: take(hot_parent_fp),
            retire_child: take(retire_child),
            first_hot_child: take(first_hot_child),
            compromised: take(compromised),
            hot_cold_seed: take(hot_cold_seed),
            heir_holds_hot_path: take(heir_holds_hot_path),
            card_order: take(card_order),
            key_owner: take(key_owner),
        }
    }
}

impl crate::verify::VerifyArgs {
    /// B1-2: moves every field into a `VerifyRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> VerifyRequest {
        let crate::verify::VerifyArgs { card, seat_lines, set_id, digest, against, keys, seeds, passphrase_stdin: _, passphrase_file: _, passphrase_flag, seat_checks, chain, hot_record, hot_key, hot_parent_passphrase, passphrase, hot_parent_fp, sibling, sibling_keys, bundle_card, retire_child, compromised, first_hot_child, hot_on, card_order, key_owner } = self;
        VerifyRequest {
            card: take(card),
            seat_lines: take(seat_lines),
            set_id: take(set_id),
            digest: take(digest),
            against: take(against),
            keys: keys.take_request(),
            seeds: seeds.take_request(),
            passphrase_flag: take(passphrase_flag),
            seat_checks: seat_checks.take_request(),
            chain: chain.take_request(),
            hot_record: take(hot_record),
            hot_key: take(hot_key),
            hot_parent_passphrase: take(hot_parent_passphrase),
            passphrase: take(passphrase),
            hot_parent_fp: take(hot_parent_fp),
            sibling: take(sibling),
            sibling_keys: take(sibling_keys),
            bundle_card: take(bundle_card),
            retire_child: take(retire_child),
            compromised: take(compromised),
            first_hot_child: take(first_hot_child),
            hot_on: take(hot_on),
            card_order: take(card_order),
            key_owner: take(key_owner),
        }
    }
}

impl crate::export::ExportArgs {
    /// B1-2: moves every field into a `ExportRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> ExportRequest {
        let crate::export::ExportArgs { card, more, keys, seeds, passphrase_stdin: _, passphrase_file: _, passphrase, passphrase_flag, height, time, horizon, epochs, exhaustive, next, history, child, try_seatings, heir_file, no_child_discovery, accept_unconfirmed_seeds, seat_checks } = self;
        ExportRequest {
            card: take(card),
            more: take(more),
            keys: keys.take_request(),
            seeds: seeds.take_request(),
            passphrase: take(passphrase),
            passphrase_flag: take(passphrase_flag),
            height: take(height),
            time: take(time),
            horizon: take(horizon),
            epochs: take(epochs),
            exhaustive: take(exhaustive),
            next: take(next),
            history: take(history),
            // The stub has its own `ChildArg`; after C7 both twins name the moved one.
            child: take(child).into_iter().map(|c| mr_codec::api_stub::app::export::ChildArg { n: c.n, parent: c.parent, length: c.length, index: c.index }).collect(),
            try_seatings: take(try_seatings),
            heir_file: take(heir_file),
            no_child_discovery: take(no_child_discovery),
            accept_unconfirmed_seeds: take(accept_unconfirmed_seeds),
            seat_checks: seat_checks.take_request(),
        }
    }
}

impl crate::address::AddressArgs {
    /// B1-2: moves every field into a `AddressRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> AddressRequest {
        let crate::address::AddressArgs { card, epoch, slot, shape, index, keys, seeds, passphrase_stdin: _, passphrase_file: _, passphrase, passphrase_flag, tip, change, guards, accept_stub_mismatch, accept_unconfirmed_seeds, seat_checks, min_deposit, compromised, chain, kits_updated } = self;
        AddressRequest {
            card: take(card),
            epoch: take(epoch),
            slot: take(slot),
            shape: take(shape),
            index: take(index),
            keys: keys.take_request(),
            seeds: seeds.take_request(),
            passphrase: take(passphrase),
            passphrase_flag: take(passphrase_flag),
            tip: tip.take_request(),
            change: take(change),
            guards: guards.take_request(),
            accept_stub_mismatch: take(accept_stub_mismatch),
            accept_unconfirmed_seeds: take(accept_unconfirmed_seeds),
            seat_checks: seat_checks.take_request(),
            min_deposit: take(min_deposit),
            compromised: take(compromised),
            chain: chain.take_request(),
            kits_updated: take(kits_updated),
        }
    }
}

impl crate::seat::SeedArgs {
    /// B1-2: moves every field into a `SeedRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> SeedRequest {
        let crate::seat::SeedArgs { seeds, seed_language, accept_seed_language } = self;
        SeedRequest {
            seeds: take(seeds),
            seed_language: take(seed_language),
            accept_seed_language: take(accept_seed_language),
        }
    }

    /// B1-3: the seeds, borrowed.
    pub fn view(&self) -> SeedView<'_> {
        SeedView {
            seeds: &self.seeds,
            seed_language: &self.seed_language,
            accept_seed_language: &self.accept_seed_language,
        }
    }
}

impl crate::seat::KeyArgs {
    /// B1-2: moves every field into a `KeyRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> KeyRequest {
        let crate::seat::KeyArgs { keys, keys_file } = self;
        KeyRequest {
            keys: take(keys),
            keys_file: take(keys_file),
        }
    }

    /// B1-3: a copy as a `KeyRequest` (public values only).
    pub fn request(&self) -> KeyRequest {
        let crate::seat::KeyArgs { keys, keys_file } = self;
        KeyRequest {
            keys: keys.clone(),
            keys_file: keys_file.clone(),
        }
    }
}

impl crate::seat::SeatCheckArgs {
    /// B1-2: moves every field into a `SeatCheckRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> SeatCheckRequest {
        let crate::seat::SeatCheckArgs { seat_check } = self;
        SeatCheckRequest {
            seat_check: take(seat_check),
        }
    }

    /// B1-3: a copy as a `SeatCheckRequest` (public values only).
    pub fn request(&self) -> SeatCheckRequest {
        let crate::seat::SeatCheckArgs { seat_check } = self;
        SeatCheckRequest {
            seat_check: seat_check.clone(),
        }
    }
}

impl crate::common::ChainArgs {
    /// B1-2: moves every field into a `ChainRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> ChainRequest {
        let crate::common::ChainArgs { card } = self;
        ChainRequest {
            card: take(card),
        }
    }

}

impl crate::handout::TipArgs {
    /// B1-2: moves every field into a `TipRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> TipRequest {
        let crate::handout::TipArgs { height, time, accept_tip } = self;
        TipRequest {
            height: take(height),
            time: take(time),
            accept_tip: take(accept_tip),
        }
    }

    /// B1-3: a copy as a `TipRequest` (public values only).
    pub fn request(&self) -> TipRequest {
        let crate::handout::TipArgs { height, time, accept_tip } = self;
        TipRequest {
            height: *height,
            time: *time,
            accept_tip: *accept_tip,
        }
    }
}

impl crate::handout::GuardArgs {
    /// B1-2: moves every field into a `GuardRequest` (the secrets moved, never copied),
    /// leaving this empty.
    pub fn take_request(&mut self) -> GuardRequest {
        let crate::handout::GuardArgs { open_slot, accept_clamped, reorder_slot, lockup_slot, lockup_no_window, accept_deadline, beyond_horizon, min_lead } = self;
        GuardRequest {
            open_slot: take(open_slot),
            accept_clamped: take(accept_clamped),
            reorder_slot: take(reorder_slot),
            lockup_slot: take(lockup_slot),
            lockup_no_window: take(lockup_no_window),
            accept_deadline: take(accept_deadline),
            beyond_horizon: take(beyond_horizon),
            min_lead: take(min_lead),
        }
    }

    /// B1-3: a copy as a `GuardRequest` (public values only).
    pub fn request(&self) -> GuardRequest {
        let crate::handout::GuardArgs { open_slot, accept_clamped, reorder_slot, lockup_slot, lockup_no_window, accept_deadline, beyond_horizon, min_lead } = self;
        GuardRequest {
            open_slot: *open_slot,
            accept_clamped: *accept_clamped,
            reorder_slot: *reorder_slot,
            lockup_slot: *lockup_slot,
            lockup_no_window: *lockup_no_window,
            accept_deadline: *accept_deadline,
            beyond_horizon: *beyond_horizon,
            min_lead: *min_lead,
        }
    }
}

/// B2-4: `mr`'s `Io`: the terminal prompts of `common.rs` and the writer of
/// `out.rs`, unchanged.
#[derive(Default)]
pub struct TerminalIo {
    // B2-5: the `--heir-file` plan `heir_file_check` made, which
    // `heir_file_write` takes (`Option<crate::export::HeirPlan>` in the build).
    heir: Option<()>,
}

type Answer = Result<Option<zeroize::Zeroizing<String>>, mr_codec::api_stub::app::common::Failure>;

fn stub_failure(f: crate::common::Failure) -> mr_codec::api_stub::app::common::Failure {
    // The stub's `Failure` stands in for the moved one, which is this type.
    mr_codec::api_stub::app::common::Failure { code: f.code, message: f.message, keep: f.keep }
}

impl Io for TerminalIo {
    fn ask(&mut self, question: &str) -> Answer {
        crate::common::ask(question).map_err(stub_failure)
    }
    fn ask_until_empty(&mut self, question: &str) -> Answer {
        crate::common::ask_until_empty(question).map_err(stub_failure)
    }
    fn ask_secret(&mut self, question: &str) -> Answer {
        crate::common::ask_secret(question).map_err(stub_failure)
    }
    fn stderr_line(&mut self, line: &str) {
        crate::out::Sink::stderr().line(format_args!("{line}"));
    }
    fn stdout_is_terminal(&self) -> bool {
        crate::out::stdout_is_terminal()
    }
    fn heir_file_check(&mut self, path: &std::path::Path) -> Result<(), mr_codec::api_stub::app::common::Failure> {
        todo!("B2-5: self.heir = Some(crate::export::heir_check(path)?); Ok(())")
    }
    fn heir_file_write(&mut self, path: &std::path::Path, bytes: &[u8]) -> Result<bool, mr_codec::api_stub::app::common::Failure> {
        todo!("B2-5: crate::export::write_heir with the plan, its errors mapped as export.rs maps them today")
    }
}
