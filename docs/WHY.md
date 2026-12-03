# Why verirun

verirun runs a finite task graph and writes a content-addressed record of what executed and what bytes came out.

## The problem

Evaluation scripts and agent pipelines often reread whatever the last run left on disk. A later run can pick up a different machine path, a different locale, or a file someone edited by hand. The record of what happened is then a log that cannot be checked. Two machines that ran the same job can disagree about the output, and nobody can point at a digest and say which store is wrong.

## Why it matters now

Claims about a score or a pipeline result are only useful if a second machine can rerun the same graph and get the same digest, or can detect a one-byte change in a stored artifact. verirun is built for that check. It is not a cluster scheduler and it is not a monorepo build system.

## Mechanism

A run starts from a JSON spec that lists tasks, their inputs, and their outputs. The graph is checked for cycles and colliding paths before anything is written. Each task runs in a scrubbed environment with a fixed locale and timezone. Outputs land in a local content-addressed store under their SHA-256 digest. The run then writes a canonical RFC 8785 manifest whose digest commits to every task record and every blob. `verirun verify` re-reads that manifest and exits 2 when a blob does not match.

## Measured results

The output below was captured on 2026-12-03 from this repository on macOS aarch64, using a debug build of the CLI. Hosted throughput figures live in the [root README](../README.md) and were not re-measured here.

### The same graph in two stores

Build the CLI, then run the repeat-digest example. It starts two cold runs of the same two-task graph in separate stores, checks that the manifest digests match, verifies both stores, and diffs the two digests.

```sh
cargo build --locked -p verirun-cli --bin verirun
sh examples/repeat_digest.sh
```

Captured output

```text
[1/4] run A manifest:      423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee
[2/4] run B manifest:      423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee
[3/4] manifests match:     yes
[4/4] verify A and B:      verified=true, verified=true
      diff A vs B:         {"differences":[],"equivalent":true,"first":"423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee","second":"423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee"}
```

The two cold runs wrote the same 64-hex manifest digest `423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee`. That is also the digest printed by `examples/run_and_verify.sh` for this graph and these inputs. `verirun diff` reported `equivalent` as true with an empty difference list. The script's wall clock on this machine was 0.63 seconds, covering both runs, both verifies, and the diff, including process startup.

### The three-task evaluation pipeline

The committed Python example also reruns cleanly on this tree.

```sh
python3 examples/reproducible_eval_pipeline.py
```

Captured output

```text
[1/4] cold pinned manifest:      476bae254443e9356d69050aed255b0fee9eb10727abb1b76112257546c061f2
      merkle root:               18e90f5d845dc67bfbb0e0bb183a28ff9302e681e8ee4452b0e4d97b28d9fb00
[2/4] parallel cold (jobs=4):    476bae254443e9356d69050aed255b0fee9eb10727abb1b76112257546c061f2 (matches cold)
      warm cached (jobs=4):      a2b122c1539856226f583ba20d4954ce360d6661eb9106c45d333672568bf505 (all 3 tasks cached)
[3/4] threshold diff (80 vs 90): exit_code=1, prepare_dataset cached, downstream artifacts updated
[4/4] 1-byte tamper convicted:   exit_code=2, kind=blob_mismatch
```

Step 2 produced the same cold manifest at `jobs=4` as the `jobs=1` run in step 1. Step 4 convicted a one-byte edit of a stored artifact at exit code 2 with `kind=blob_mismatch`.
