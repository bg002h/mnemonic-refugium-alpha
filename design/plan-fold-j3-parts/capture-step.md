**1.3 The kit guard's base capture** (Build impact (9); step K explains
the guard row): it runs on today's `mr`, before any GREEN step, once.

```sh
FJ3_CAPTURE=1 cargo nextest run --locked --run-ignored only -E 'test(/fj3_capture_kit_base$/)' > target/gate/capture-fj3.log 2>&1; echo "capture exit $?"
ls -l crates/mr-cli/tests/fj3_base/
sha256sum crates/mr-cli/tests/fj3_base/kits.json
```

Expected: `capture exit 0`; one file, `kits.json`, `8716` bytes, sha256
`02002d3a8dc18cb562a27e58693a880cdc8cc7064abdcd8aee64f550e37f0a56`
(measured twice: on the skeleton `2abac883` with R700 and R701 alone, and
on `c54b294f` with every section K block of step 1; the capture records
the kit notes of 18 fixture runs, the text of 12 `create` snapshot files
and 13 kit vectors, each as a SHA-256, so wave 1's GREEN steps leave it
unchanged). Never re-capture after this commit. Any other size or hash:
stop and ask.
