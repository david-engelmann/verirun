# Performance Baselines

`verirun` uses zero-dependency `std::time::Instant` throughput benchmarks across all three library/CLI crates (`verirun-core`, `verirun-store`, `verirun-cli`). Reproduce locally or in CI with:

```sh
cargo bench --workspace --locked
```

Smoke-test mode (used in `make bench` and pull-request CI) runs each workload for one iteration via `-- --test`:

```sh
cargo bench --workspace --locked -- --test
```

## Hosted Linux Runner Baselines

Previously recorded on hosted GitHub Actions Ubuntu Linux runners (documented in the root `README.md`). Provenance: GitHub Actions runs `45612720915` and `45613022911`, the recorded hosted benchmark runs behind these figures.

| Workload | Benchmark | Throughput |
| --- | --- | --- |
| RFC 8785 canonical JSON encoding | `crates/verirun-core/benches/canonical_bench.rs` (`bench_encode_throughput`) | `340.5 MiB/s` |
| Hashing and storing distinct `4 MiB` blobs | `crates/verirun-store/benches/cas_bench.rs` (`bench_hash_throughput`) | `143.5 MiB/s` |
| Crash-safe puts of `64 KiB` blobs (write, `fsync`, rename, dir sync) | `crates/verirun-store/benches/cas_bench.rs` (`bench_put_throughput`) | `1,191.4 puts/s` |
| Verified reads of a `4 MiB` blob (stream and re-hash) | `crates/verirun-store/benches/cas_bench.rs` (`bench_verify_throughput`) | `1,471.8 MiB/s` |

## Local macOS `aarch64` Reference Measurement

Measured directly via `cargo bench --workspace --locked` on Apple Silicon macOS (`aarch64`, Rust `1.88.0`, working branch `p0-perfection` on base `4c3d8d34`, warm APFS filesystem):

| Workload | Benchmark | Observed Result |
| --- | --- | --- |
| RFC 8785 canonical JSON encoding | `crates/verirun-core/benches/canonical_bench.rs` (`bench_encode_throughput`) | `193,835 bytes x 200 in 0.132s = 280.4 MiB/s` |
| End-to-end 128-task (`~32 MiB`) manifest verification | `crates/verirun-cli/benches/verify_bench.rs` (`bench_verify_manifest`) | `20 verifications in 0.341s = 58.62 verifications/s` |
| Distinct `4 MiB` blob puts (`write + sync_all + rename + dir sync`) | `crates/verirun-store/benches/cas_bench.rs` (`bench_hash_throughput`) | `4 MiB x 20 in 0.891s = 89.8 MiB/s` |
| Distinct `64 KiB` crash-safe puts | `crates/verirun-store/benches/cas_bench.rs` (`bench_put_throughput`) | `500 puts in 22.755s = 22.0 puts/s` |
| Repeat `64 KiB` deduplicated puts (`contains` + dir syncs) | `crates/verirun-store/benches/cas_bench.rs` (`bench_put_repeat_throughput`) | `500 puts in 1.937s = 258.1 puts/s` |
| Verified streaming `4 MiB` blob reads | `crates/verirun-store/benches/cas_bench.rs` (`bench_verify_throughput`) | `4 MiB x 50 in 0.267s = 748.4 MiB/s` |

> **Why macOS `puts/s` is lower than Linux:** On APFS, `File::sync_all` flushes disk barriers (`F_FULLFSYNC` semantics across file, shard directory, and `objects/` directory), so uncached `64 KiB` crash-safe writes reflect physical barrier latency rather than page-cache buffering. Verified reads stream at `748.4 MiB/s` without fsync overhead.
