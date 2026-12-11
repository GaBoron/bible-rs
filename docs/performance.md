# Performance

Use one `Replay` when requesting more than one chapter in the same process.
The forward cursor keeps one World rather than copying a snapshot for every
chapter. A backwards seek starts over; it never applies a historical event a
second time to a later World. An isolated chapter still pays for prerequisites.

```sh
cargo run --release --locked --example replay_bench
```

An initial cloud Linux test (Rust 1.100.1, release, medians of five in-process
runs) measured 782 ms to independently reconstruct all 1,189 chapters vs
1.92 ms for one canonical sweep. Across the same deterministic 256 mixed
requests, independent reconstruction took 175 ms vs 95 ms with one cursor.
This does not measure process startup, and it does not claim a comparable
speedup for one random chapter. No semantically significant step is skipped.

One clean release-build sample of the initial edition and post-migration
Numbers/Leviticus reconciliation measured 8.75 s and 7.39 s, respectively.
Stripped binaries were 6,846,456 and 6,982,392 bytes: about 2% larger, not a
size win. These are single cold-build samples, not a stable compile-time
regression threshold. Peak RSS, clean-build variability, incremental builds,
and long random-access runs should be profiled separately before tuning.
