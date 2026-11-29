from pathlib import Path
wt = Path("/scratch/code/shibboleth/mr-j3-sec-H"); src = Path("/scratch/code/shibboleth/mr-j3-parts/H-src")
t = (wt/"crates/mr-codec/src/lost_text.rs").read_text(); i = t.index("\n// ---- step H:"); (src/"lost_text_h.rs").write_text(t[i:])
t = (wt/"crates/mr-codec/src/lost.rs").read_text(); i = t.index("\n// ---- step H:"); (src/"lost_h.rs").write_text(t[i:])
t = (wt/"crates/mr-cli/src/lost_or_stolen/sweep.rs").read_text(); i = t.index("use mr_codec::lost::"); (src/"sweep.rs").write_text(t[i:])
print("synced")
