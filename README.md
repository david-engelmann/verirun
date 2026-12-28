<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/verirun/main/docs/media/verirun-lockup-dark.svg">
    <img alt="verirun" src="https://raw.githubusercontent.com/david-engelmann/verirun/main/docs/media/verirun-lockup-light.svg" height="58">
  </picture>
  <p><strong>Hermetic task-DAG runner, crash-safe SHA-256 content-addressed store, and RFC 8785 Merkle manifest verifier.</strong></p>
  <p>
    <a href="https://github.com/david-engelmann/verirun/actions/workflows/ci.yml"><img src="https://github.com/david-engelmann/verirun/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
    <a href="https://crates.io/crates/verirun-cli"><img src="https://img.shields.io/crates/v/verirun-cli?label=verirun-cli" alt="verirun-cli on crates.io"></a>
    <a href="https://crates.io/crates/verirun-core"><img src="https://img.shields.io/crates/v/verirun-core?label=verirun-core" alt="verirun-core on crates.io"></a>
    <a href="https://pypi.org/project/verirun/"><img src="https://img.shields.io/pypi/v/verirun?label=pypi%20verirun" alt="verirun on PyPI"></a>
    <a href="https://docs.rs/verirun-core"><img src="https://img.shields.io/docsrs/verirun-core?label=docs.rs" alt="docs.rs"></a>
    <a href="https://github.com/david-engelmann/verirun/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue" alt="MIT OR Apache-2.0"></a>
  </p>
  <p>
    <a href="https://david-engelmann.github.io/verirun/">Documentation Book</a> ·
    <a href="https://david-engelmann.github.io/verirun/playground/index.html">Live WASM Playground</a> ·
    <a href="https://github.com/david-engelmann/verirun/blob/main/docs/TUTORIAL.md">Tutorial</a> ·
    <a href="https://github.com/david-engelmann/verirun/blob/main/docs/ARCHITECTURE.md">Architecture</a> ·
    <a href="https://github.com/david-engelmann/verirun/blob/main/docs/INVARIANTS.md">Invariants</a> ·
    <a href="https://github.com/david-engelmann/verirun/blob/main/docs/COMPARISON.md">Comparison</a> ·
    <a href="https://github.com/david-engelmann/verirun/tree/main/examples">Examples</a>
  </p>
</div>

<p align="center">
  <img src="https://raw.githubusercontent.com/david-engelmann/verirun/main/docs/media/money-shot.gif" alt="verirun hermetic task execution, verified by-exec cache hit, manifest diff, and exit-2 single-byte tamper conviction" width="880">
</p>

`verirun` executes finite task DAGs in scrubbed sandboxes, stores every input, log, and artifact in a crash-safe SHA-256 content-addressed store (CAS), and seals the run in an RFC 8785 canonical Merkle manifest. Export any run into one self-contained `.vrb` proof bundle that anyone can verify offline via the CLI or the zero-upload [browser WASM `.vrb` verifier](https://david-engelmann.github.io/verirun/playground/index.html) with single-byte tamper conviction (`exit 2`).

> **Check this site's own proof in your browser:** Open the [Live WASM Proof & Verifier](https://david-engelmann.github.io/verirun/playground/index.html). It automatically verifies a real `site-proof.vrb` bundle built from two independent cold `verirun` runs (`jobs=1` and `jobs=4`), displays the verified numbers, Merkle tree, and SLSA Provenance v1.0 DSSE envelope, and lets you flip any single byte to watch it turn red (`exit 2`).

Given the same JSON spec, input bytes, and deterministic tasks, `verirun` produces the byte-identical manifest digest from any working directory and any `--jobs` worker count.

## 30-second run from a clone

Build the CLI and run the three-stage reproducible evaluation pipeline inside a self-cleaning temporary directory:

```sh
git clone https://github.com/david-engelmann/verirun
cd verirun
cargo build -q --locked -p verirun-cli --bin verirun
python3 examples/reproducible_eval_pipeline.py
```

Captured output from a clean clone:

```text
[1/4] cold pinned manifest:      476bae254443e9356d69050aed255b0fee9eb10727abb1b76112257546c061f2
      merkle root:               18e90f5d845dc67bfbb0e0bb183a28ff9302e681e8ee4452b0e4d97b28d9fb00
[2/4] parallel cold (jobs=4):    476bae254443e9356d69050aed255b0fee9eb10727abb1b76112257546c061f2 (matches cold)
      warm cached (jobs=4):      a2b122c1539856226f583ba20d4954ce360d6661eb9106c45d333672568bf505 (all 3 tasks cached)
[3/4] threshold diff (80 vs 90): exit_code=1, prepare_dataset cached, downstream artifacts updated
[4/4] 1-byte tamper convicted:   exit_code=2, kind=blob_mismatch
```

Step `[2/4]` runs the same three-task graph across four workers in a separate store and produces the identical `476bae25...` manifest digest, then serves a warm `by-exec` cache hit where every task status flips from `"succeeded"` to `"cached"`. Step `[4/4]` flips one byte in a stored artifact on an unpinned copy and confirms `verirun verify` convicts it at exit code `2` (`blob_mismatch`). You can also experiment with RFC 8785 canonicalization, Merkle commitments, and single-byte `"VRB1"` tamper conviction directly in the browser on the [live WASM playground](https://david-engelmann.github.io/verirun/playground/index.html).

## Scope

The workspace solves local hermetic DAG execution, content-addressed artifact storage, and offline cryptographic manifest verification. Full boundary rules live in [`docs/ARCHITECTURE.md`](https://github.com/david-engelmann/verirun/blob/main/docs/ARCHITECTURE.md) section 1 and [`docs/COMPARISON.md`](https://github.com/david-engelmann/verirun/blob/main/docs/COMPARISON.md).

| In scope | Out of scope |
| --- | --- |
| Finite task DAG validation with Kahn ordering and upfront collision refusal (`INV-LAT-4`) | Multi-host cluster scheduling or distributed worker queues |
| Scrubbed task environments, process-group / Job Object timeouts, and no-follow output collection (`INV-RUN-1..4`, `INV-SBX-3`) | Kernel syscall sandboxing, containers, or network namespaces |
| 4-step crash-safe local SHA-256 content-addressed storage with verified `by-exec` caching (`INV-CAS-1..9`, `INV-RUN-7`) | Remote HTTP/gRPC cache servers or multi-tenant object stores |
| Strict JSON parsing, RFC 8785 canonical encoding, and domain-separated Merkle manifests (`INV-CAN-1..7`, `INV-MAN-1..6`) | Floating-point JSON numbers outside IEEE-754 safe integers or cyclic graphs |
| Pin-aware garbage collection with grace windows and `verirun` CLI + Python 3.10+ SDK (`INV-GC-1..6`, `INV-CLI-1..10`) | Implicit file-watcher rebuilds or ambient host environment inheritance |

---

## Define, Run, and Verify a Pipeline

Install the precompiled CLI or the zero-dependency Python 3.10+ SDK:

```sh
# Prebuilt Linux / macOS tarball verified against SHA256SUMS
curl -fsSL https://raw.githubusercontent.com/david-engelmann/verirun/main/install.sh | sh

# Prebuilt Windows archive in PowerShell, verified against SHA256SUMS
irm https://raw.githubusercontent.com/david-engelmann/verirun/main/install.ps1 | iex

# Python 3.10+ wheel (bundles native verirun binary + PipelineBuilder SDK)
pip install verirun

# Cargo / cargo-binstall
cargo install verirun-cli
```

Build and verify a two-stage pipeline in Python (or pass an equivalent `run.json` directly to `verirun run`):

```python
from pathlib import Path
import verirun

pipeline = (
    verirun.PipelineBuilder()
    .add_task(
        task_id="greet",
        executable="sh",
        args=["-c", "printf 'hello world\\n' > outputs/greeting.txt"],
        outputs=["greeting.txt"],
    )
    .add_task(
        task_id="shout",
        executable="sh",
        args=["-c", "tr 'a-z' 'A-Z' < inputs/greeting.txt > outputs/loud.txt"],
        inputs=["greeting.txt"],
        outputs=["loud.txt"],
        depends_on=["greet"],
    )
)

pipeline.validate()  # Kahn topological + path checks before touching the filesystem
run_res = pipeline.run(cas=Path("./cas"), work=Path("./work"), jobs=4, pin_manifest=True)
check = verirun.verify(run_res.manifest, cas=Path("./cas"))
assert check.verified
```

Or drive the full lifecycle (run, inspect artifacts/logs, diff runs, package/verify portable `.vrb` proof bundles, and garbage-collect) from the shell with strict 4-code exit separation:

```sh
verirun run run.json --cas ./cas --work ./work --jobs 4 --pin --events --json
verirun verify <manifest_digest> --cas ./cas --json
verirun explain run.json --cas ./cas --against <manifest_digest> --json
verirun graph run.json --format mermaid
verirun attest <manifest_digest> --cas ./cas --dsse --output provenance.dsse.json
verirun diff <manifest_a> <manifest_b> --cas ./cas --ignore-cache-status --json
verirun cat <manifest_digest> --cas ./cas --task shout --artifact loud.txt
verirun logs <manifest_digest> --cas ./cas --task shout --stream both --json
verirun extract <manifest_digest> --cas ./cas --out ./dist
verirun export <manifest_digest> --cas ./cas --output run.vrb
verirun verify-bundle run.vrb
verirun import run.vrb --cas ./other-cas --pin
verirun gc --cas ./cas --grace-secs 3600 --dry-run --json
```

| Exit code | Meaning | Raised when |
| --- | --- | --- |
| `0` | Success / verified / equivalent | All tasks succeeded or hit verified cache, `verify` / `verify-bundle` passed every hash check, or `diff` found zero differences. |
| `1` | Task failure or manifest diff | A task exited nonzero, timed out (`timed_out`), was skipped after an upstream failure (`skipped`), or `diff` found changed records. |
| `2` | Cryptographic / store integrity failure | Manifest blob mismatch, non-canonical JSON bytes, Merkle root mismatch, missing store/object, blob hash mismatch, or artifact byte-length mismatch. |
| `3` | Invalid input, spec, or setup | CLI usage error (overriding clap's default `2`), JSON syntax or `> 2^53 - 1` number error, DAG cycle, colliding output path, reserved `env` key, or cross-device `tmp/`. |

---

## Execution & Crash-Safe Store Pipeline

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/verirun/main/docs/media/execution-cas-pipeline-dark.svg">
    <img alt="How verirun validates JSON task graphs upfront, resolves verified by-exec cache hits, runs hermetic sandboxes on misses, and commits blobs via the 4-step atomic CAS protocol" src="https://raw.githubusercontent.com/david-engelmann/verirun/main/docs/media/execution-cas-pipeline-light.svg" width="920">
  </picture>
</p>

1. **Upfront spec validation before side effects (`INV-LAT-4`).** `verirun-core` parses `run.json` with a strict recursive-descent parser (rejecting duplicate keys, depth `> 128`, lone surrogates, and integral values outside IEEE-754 safe integers `[-9007199254740991, 9007199254740991]`), checks normalized and case-folded path collisions, rejects reserved `env` keys (`PATH`, `HOME`, `TMPDIR`, `TZ`, `LC_ALL`, `SOURCE_DATE_EPOCH`), and runs Kahn cycle detection before opening `--cas` or `--work`.
2. **Verified `by-exec` cache lookup (`INV-RUN-7`).** Each task's `exec_digest` commits to its executable, ordered args, canonical environment, and sorted input digests and output paths, excluding `--jobs`, host working directory, and temporary directory paths. Before serving a hit from `by-exec/<xx>/<exec_digest>`, `verirun` verifies that every referenced artifact and stream object exists on disk and matches its recorded byte length. Cached runs record `status: "cached"` rather than `"succeeded"` while preserving identical artifact and log digests.
3. **Scrubbed environment, process-tree containment, and no-follow output collection.** Cache misses execute in an isolated task directory with an empty environment populated only with declared `env` pairs plus `LC_ALL=C`, `TZ=UTC`, `SOURCE_DATE_EPOCH=0`, and a private `TMPDIR`. Timeouts kill the entire Unix process group (`SIGKILL` on `-pgid`) or Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, `INV-RUN-4`). Declared outputs are collected component by component relative to open directory handles (`openat` with `O_NOFOLLOW` on Unix, `NtCreateFile` reparse-point rejection on Windows, `INV-SBX-3`).
4. **4-step crash-safe atomic CAS put (`INV-CAS-1..9`).** Every input, output, `stdout`, `stderr`, and manifest streams in `64 KiB` chunks into `<cas>/tmp/`, calls `sync_all`, sets read-only permissions (`0o444`), atomically renames into `objects/<xx>/<digest>`, and syncs the destination shard directory.

---

## Domain-Separated Hashing & Merkle Tamper Conviction

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/david-engelmann/verirun/main/docs/media/merkle-domain-tree-dark.svg">
    <img alt="Domain-separated SHA-256 framing tree in verirun-core from raw blob streams up to the canonical RFC 8785 manifest and exit-2 tamper conviction" src="https://raw.githubusercontent.com/david-engelmann/verirun/main/docs/media/merkle-domain-tree-light.svg" width="920">
  </picture>
</p>

Every SHA-256 digest in `verirun` writes an ASCII domain tag followed by `0x00` before any payload bytes (`Pattern S` for raw byte streams; `Pattern T` with little-endian `u64` length prefixes for structured tuples):

| Domain tag | Framing | Committed payload |
| --- | --- | --- |
| `verirun/v1/blob` | Pattern S | Raw bytes of inputs, outputs, `stdout`, `stderr`, and canonical manifest JSON (deduplicated across roles). |
| `verirun/v1/input` | Pattern T | Normalized relative input path + 32-byte `blob` digest. |
| `verirun/v1/env` | Pattern T | Sorted `(key, value)` count and pairs for the effective task environment (excluding host `TMPDIR`). |
| `verirun/v1/exec` | Pattern T | `executable`, `args`, `env` digest, `input` digests sorted by relative path, and sorted declared `output` paths. |
| `verirun/v1/artifact` | Pattern T | Relative path, `blob` digest, `byte_len: u64`, and `is_executable: bool`. |
| `verirun/v1/task` | Pattern T | `task_id`, `exec` digest, status byte (`0..=4`), exit code presence byte plus `i32` when present, `stdout`/`stderr` digests, artifact count, and `artifact` digests in path order. |
| `verirun/v1/node` | Pattern T | `left_digest (32B) || right_digest (32B)` for binary Merkle interior nodes. |
| `verirun/v1/empty` | Pattern S | Empty payload used as the `merkle_root` of a zero-task manifest. |

`verirun verify <manifest_digest>` re-hashes the manifest blob, parses and re-encodes its RFC 8785 bytes, recomputes every `verirun/v1/task` leaf and `verirun/v1/node` root, and streams every distinct referenced blob to check both its SHA-256 digest and recorded `byte_len` (`INV-MAN-3..6`).

---

## How verirun compares

See [`docs/COMPARISON.md`](https://github.com/david-engelmann/verirun/blob/main/docs/COMPARISON.md) for architectural trade-offs and non-goals.

| System | Content-addressed receipts & offline `.vrb` verify | Host path / worker invariance | Failure conviction (`exit 2` vs `1` vs `3`) | Single-binary zero-service setup |
| --- | --- | --- | --- | --- |
| **verirun** | Yes (RFC 8785 manifest + `VRB1` bundle) | Yes (`exec_digest` + scrubbed env) | Yes | Yes (`std`-only core) |
| **Make** | No (mtime timestamps) | No | No | Yes |
| **Snakemake** | Partial (local metadata, no portable cryptographic bundle) | Partial (depends on container/conda flags) | No | Python runtime + plugins |
| **DVC** | Data/stage cache, no single-file Merkle wire proof or offline browser verifier | Partial | No | Git + DVC workspace |

---

## Throughput Baselines & Workspace Layout

Measured on hosted Linux runners (see [`docs/PERFORMANCE.md`](https://github.com/david-engelmann/verirun/blob/main/docs/PERFORMANCE.md) for hosted Linux and local macOS arm64 baselines and exact runner/commit provenance). Reproduce locally with `cargo bench --workspace --locked`:

| Workload | Benchmark | Throughput |
| --- | --- | --- |
| RFC 8785 canonical JSON encoding | `crates/verirun-core/benches/canonical_bench.rs` (`bench_encode_throughput`) | 340.5 MiB/s |
| Hashing and storing distinct 4 MiB blobs | `crates/verirun-store/benches/cas_bench.rs` (`bench_hash_throughput`) | 143.5 MiB/s |
| Crash-safe puts of 64 KiB blobs (write, fsync, rename, directory sync) | `crates/verirun-store/benches/cas_bench.rs` (`bench_put_throughput`) | 1,191.4 puts/s |
| Verified reads of a 4 MiB blob (stream and re-hash) | `crates/verirun-store/benches/cas_bench.rs` (`bench_verify_throughput`) | 1,471.8 MiB/s |

| Crate | External runtime deps | Responsibility |
| --- | --- | --- |
| [`verirun-core`](https://github.com/david-engelmann/verirun/blob/main/crates/verirun-core/README.md) | None (`std` only, `#![forbid(unsafe_code)]`) | Strict JSON parser, RFC 8785 encoder, domain-separated digest framing, Kahn DAG validator, and Merkle manifest model. |
| [`verirun-platform`](https://github.com/david-engelmann/verirun/blob/main/crates/verirun-platform/README.md) | `libc` (Unix), `windows-sys` (Windows) | Narrow OS FFI boundary for `ProcessGroup` / Job Objects, no-follow `DirHandle`, and atomic `rename_replace`. |
| [`verirun-store`](https://github.com/david-engelmann/verirun/blob/main/crates/verirun-store/README.md) | `sha2` | Sharded filesystem CAS, hermetic subprocess runner, deterministic Kahn worker pool, `by-exec` cache, and `gc`. |
| [`verirun-cli`](https://github.com/david-engelmann/verirun/blob/main/crates/verirun-cli/README.md) | `clap`, `serde_json` | `verirun` binary and pipeline API (`run`, `verify`, `show`, `diff`, `explain`, `graph`, `attest`, `cat`, `logs`, `extract`, `pin`, `unpin`, `export`, `verify-bundle`, `import`, `gc`, `completions`). |

## Documentation

| Document | What it covers |
| --- | --- |
| [Documentation book](https://david-engelmann.github.io/verirun/) | End-to-end handbook, CLI reference, and Python SDK guide rendered from `book/` |
| [`docs/WHY.md`](https://github.com/david-engelmann/verirun/blob/main/docs/WHY.md) | Short briefing on the problem, why it matters now, the mechanism, and measured two-store repeat-digest results |
| [`docs/TUTORIAL.md`](https://github.com/david-engelmann/verirun/blob/main/docs/TUTORIAL.md) | Step-by-step CLI walkthrough of `run`, `verify`, `show`, `diff`, `pin`, and `gc` |
| [`docs/ARCHITECTURE.md`](https://github.com/david-engelmann/verirun/blob/main/docs/ARCHITECTURE.md) | Crate boundaries, RFC 8785 canonical JSON, Pattern S/T hashing, 4-step CAS puts, and Merkle manifests |
| [`docs/INVARIANTS.md`](https://github.com/david-engelmann/verirun/blob/main/docs/INVARIANTS.md) | Formal invariant catalog (`INV-*`) and 1-to-1 test traceability matrix |
| [`docs/PERFORMANCE.md`](https://github.com/david-engelmann/verirun/blob/main/docs/PERFORMANCE.md) | Recorded throughput baselines with exact runner and commit provenance |
| [`docs/COMPARISON.md`](https://github.com/david-engelmann/verirun/blob/main/docs/COMPARISON.md) | Architectural trade-offs against build systems, workflow orchestrators, and container runners |
| [`docs/FAQ.md`](https://github.com/david-engelmann/verirun/blob/main/docs/FAQ.md) | Hermeticity, cold vs warm manifest digests, concurrent CAS sharing, and operational edge cases |
| [`docs/README.md`](https://github.com/david-engelmann/verirun/blob/main/docs/README.md) | Full documentation and crate index |
| [`examples/`](https://github.com/david-engelmann/verirun/tree/main/examples) · [`fuzz/`](https://github.com/david-engelmann/verirun/tree/main/fuzz) | Runnable Python SDK and POSIX CLI pipelines plus standalone `cargo-fuzz` targets |
| [`AGENTS.md`](https://github.com/david-engelmann/verirun/blob/main/AGENTS.md) · [`SECURITY.md`](https://github.com/david-engelmann/verirun/blob/main/SECURITY.md) | AI agent integration guide and vulnerability disclosure policy |

## Related projects

Other open source repositories by the same author:

- [chronicle-lob](https://github.com/david-engelmann/chronicle-lob) is a zero-allocation deterministic limit order book with a CRC32C write-ahead log and bounded-memory crash recovery.
- [simraft-kv](https://github.com/david-engelmann/simraft-kv) is a sans-I/O Raft consensus engine, single-seed chaos simulator, and durable TCP key-value store.
- [perishables](https://github.com/david-engelmann/perishables) is a zero-dependency point-in-time trust auditor for Open Knowledge Format bundles and seven analytics semantic layers.

## License

Licensed under either of [Apache License, Version 2.0](https://github.com/david-engelmann/verirun/blob/main/LICENSE-APACHE) or [MIT License](https://github.com/david-engelmann/verirun/blob/main/LICENSE-MIT), at your option.
