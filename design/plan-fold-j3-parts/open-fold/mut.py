import pathlib, subprocess, sys, os
W="/scratch/code/shibboleth/mr-j3-fold-dev"
env=dict(os.environ); env["PATH"]=os.path.expanduser("~/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:~/.cargo/bin:")+env["PATH"]; env["MR_REQUIRE_TOOLS"]="1"
M=[
("Q2 mk1 arm dropped","crates/mr-cli/src/lost_or_stolen.rs","            Item::Mk1(i) if usize::from(*i) >= n => {","            Item::Mk1(i) if usize::from(*i) >= 255 + n => {"),
("Q3 script unmapped","crates/mr-cli/src/member.rs","    let mut member: Vec<String> = describe::member_lines(ev, e, s)?\n        .into_iter()\n        .map(|l| shape.in_card_seats(&l))","    let mut member: Vec<String> = describe::member_lines(ev, e, s)?\n        .into_iter()\n        .map(|l| if l.starts_with(\"script: \") { l } else { shape.in_card_seats(&l) })"),
("Q7 hint after line 5","crates/mr-cli/src/lost_or_stolen/succ.rs","    if (!seats.is_empty() || new_parent) && run.siblings.is_empty() {\n        out.push(lost_text::AT47_SIBLING_HINT);\n    }\n    // Lines 3 to 5.\n    for &i in &seats {\n        out.push(lost_text::at47_seat(i, took[&i]));\n    }\n    if let (true, Some(q)) = (new_parent, p_new) {\n        out.push(lost_text::at47_new_parent(q));\n    }\n    if !seats.is_empty() || new_parent {\n        out.push(lost_text::AT47_LOAD);\n","    // Lines 3 to 5.\n    for &i in &seats {\n        out.push(lost_text::at47_seat(i, took[&i]));\n    }\n    if let (true, Some(q)) = (new_parent, p_new) {\n        out.push(lost_text::at47_new_parent(q));\n    }\n    if !seats.is_empty() || new_parent {\n        out.push(lost_text::AT47_LOAD);\n        if run.siblings.is_empty() { out.push(lost_text::AT47_SIBLING_HINT); }\n"),
("Q7 siblings out of letter set","crates/mr-cli/src/lost_or_stolen/succ.rs","        .chain(run.siblings.iter())\n","        .chain(run.siblings.iter().take(0))\n"),
("Q7 hint always","crates/mr-cli/src/lost_or_stolen/succ.rs","    if (!seats.is_empty() || new_parent) && run.siblings.is_empty() {\n        out.push(lost_text::AT47_SIBLING_HINT);","    if true {\n        out.push(lost_text::AT47_SIBLING_HINT);"),
("Q7 hint never","crates/mr-cli/src/lost_or_stolen/succ.rs","    if (!seats.is_empty() || new_parent) && run.siblings.is_empty() {\n        out.push(lost_text::AT47_SIBLING_HINT);","    if false {\n        out.push(lost_text::AT47_SIBLING_HINT);"),
("Q7 hint ignores --sibling","crates/mr-cli/src/lost_or_stolen/succ.rs","    if (!seats.is_empty() || new_parent) && run.siblings.is_empty() {\n","    if !seats.is_empty() || new_parent {\n"),
("Q7 predicate lacks hint","crates/mr-cli/tests/fj3_common/mod.rs","        \"these letters leave out only what the cards given to this run name\",\n","        \"next:\",\n"),
("Q7 no value_parser","crates/mr-cli/src/lost_or_stolen.rs","    #[arg(long, value_name = \"mr1\", value_parser = crate::common::CardString { mr1_only: true, md1: false })]","    #[arg(long, value_name = \"mr1\")]"),
("Q7 prefix dropped","crates/mr-cli/src/lost_or_stolen.rs","                    f.message = format!(\"sibling {}: {}\", k + 1, f.message);","                    f.message = format!(\"{}{}\", k * 0, f.message);"),
("Q8 joiner","crates/mr-codec/src/lost_text.rs","        .join(\" or \")\n}","        .join(\" / \")\n}"),
("Q9 header","crates/mr-codec/src/handout.rs","device or of a compromised seed can spend, in this order:","device can spend, in this order:"),
("Q9 (a)","crates/mr-codec/src/handout.rs","no compromised seed (a \\\n         stolen one, or a child","no child"),
("Q9 (b)","crates/mr-codec/src/handout.rs","(`mr lost-or-stolen`, given every item that is \\\n         lost or stolen, prints its command)","(`mr lost-or-stolen` with `hot` prints its command)"),
]
sel=sys.argv[1:] 
for name,f,old,new in M:
    if sel and not any(x in name for x in sel): continue
    p=pathlib.Path(W)/f; s=p.read_text()
    if s.count(old)!=1: print(name,"ANCHOR",s.count(old)); continue
    p.write_text(s.replace(old,new))
    try:
        r=subprocess.run(["cargo","nextest","run","--locked","--no-fail-fast","-E","test(/(^|::)fj3_/)"],cwd=W,env=env,capture_output=True,text=True)
        out=r.stdout+r.stderr
        fails=sorted({l.split("::")[-1].strip() for l in out.splitlines() if l.strip().startswith("FAIL [")})
        summ=[l.strip() for l in out.splitlines() if l.strip().startswith("Summary")]
        err="" if summ else out[-1500:]
        print(f"{name}: {summ[-1] if summ else 'NO SUMMARY'}; fail {fails}{err}",flush=True)
    finally:
        p.write_text(s)
