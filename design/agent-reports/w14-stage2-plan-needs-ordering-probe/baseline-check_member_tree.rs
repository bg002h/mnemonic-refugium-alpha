pub fn check_member_tree(tree: &Node, slot: usize, epoch: u64) -> Result<(), Error> {
    // A bare `sh()` body Core does not parse, first among the causes (spec
    // §5a, build readings of PRs 48 and 49, item 10): the slot's own
    // refusal, the same at every epoch.
    if crate::eval::bare_sh_refused(tree) {
        return Err(Error::BareShBody { slot });
    }
    let mut ids = Ids(0);
    let e = crate::tree::from_md1(tree, &mut ids)?;
    let value = |k: AbsKind, v: AfterVal| match v {
        AfterVal::Template { h, .. } => i64::from(h),
        _ => k.minimum(),
    };
    let paths = tree_paths(&e, u32::MAX, &BTreeSet::new(), &value)?;
    if paths.is_empty() {
        return Err(Error::NoSpendingPath { slot });
    }
    let has = |p: &Path, k: LockKind| p.locks.iter().any(|l| l.kind == k);
    if paths.iter().any(|p| {
        (has(p, LockKind::Height) && has(p, LockKind::Time))
            || (has(p, LockKind::Blocks) && has(p, LockKind::Seconds))
    }) {
        return Err(Error::RowCreatesMix { slot, epoch });
    }
    let refuse = |reason: String| Error::RowCheck {
        slot,
        epoch,
        reason,
    };
    if sorted_fragment_misplaced(tree) {
        return Err(refuse(
            "a sortedmulti or sortedmulti_a other than as the whole of a wsh() / sh() body or \
             of a tap leaf"
                .to_owned(),
        ));
    }
    let a = member_analysis(tree);
    match a.size_kind {
        Some(ScriptSize::P2sh) => return Err(Error::RowScriptSizeP2sh { slot, epoch }),
        Some(ScriptSize::P2wsh) => return Err(Error::RowScriptSize { slot, epoch }),
        None => {}
    }
    if let Some(t) = a.type_error {
        return Err(refuse(format!("not well-typed: {t}")));
    }
    if let Some(t) = a.sanity_error {
        return Err(refuse(format!("not sane miniscript: {t}")));
    }
    Ok(())
}
