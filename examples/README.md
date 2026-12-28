# Runnable verirun examples

Self-contained examples demonstrating `verirun` from both the typed Python 3.10+ SDK and the POSIX command line interface. All five scripts run inside temporary directories, clean up after themselves on exit, and execute on every pull request in `.github/workflows/ci.yml`.

## Prerequisites

Build the `verirun` binary from the workspace root (or install a release binary onto `PATH` / set `VERIRUN_BIN`):

```sh
cargo build --locked -p verirun-cli --bin verirun
```

## Examples in this directory

| Script | Surface | What it demonstrates |
| --- | --- | --- |
| `reproducible_eval_pipeline.py` | Python SDK (`verirun.PipelineBuilder`) | Builds a 3-task evaluation DAG (`prepare_dataset` -> `score_candidates` -> `summarize_report`), proves cold worker-count determinism (`jobs=1` vs `jobs=4`), exercises verified warm `by-exec` caching, runs a threshold-modified graph with `verirun.diff(...)`, and convicts a 1-byte blob corruption on an unpinned store copy with `VerirunError` (`exit_code == 2`). |
| `model_regression_gate.py` | Python SDK (`PipelineBuilder` + `VRB1` bundles) | Executes a baseline evaluation DAG across worker counts, packages and verifies a portable `VRB1` bundle across isolated stores (`export_bundle`, `verify_bundle`, `import_bundle`), catches threshold regression via `verirun.diff(...)`, and convicts 1-byte bundle tampering at exit code `2`. |
| `ml_eval_provenance.py` | Python SDK (`add_python_script`, `attest`, `explain`, `graph`) | Builds a 3-stage pure-Python DAG with automatic producer-to-consumer edge wiring, streams `RunEvent` lifecycle events, renders Mermaid DAG structure, emits DSSE SLSA Provenance v1.0 attestations, and previews cache invalidation via `pipeline.explain(...)`. |
| `run_and_verify.sh` | CLI (`verirun --json`) | Stages a host input file and a 2-task JSON specification in a `mktemp -d` sandbox, then runs `verirun run --pin --json`, `verirun show --json`, `verirun verify --json`, and `verirun gc --dry-run --json`. |
| `repeat_digest.sh` | CLI (`verirun --json`) | Runs the same 2-task graph twice in separate stores, confirms the manifest digests match, verifies both stores, and diffs the two digests. |

## Running locally

```sh
python3 examples/reproducible_eval_pipeline.py
python3 examples/model_regression_gate.py
python3 examples/ml_eval_provenance.py
```

Captured output:

```text
[1/4] cold pinned manifest:      476bae254443e9356d69050aed255b0fee9eb10727abb1b76112257546c061f2
      merkle root:               18e90f5d845dc67bfbb0e0bb183a28ff9302e681e8ee4452b0e4d97b28d9fb00
[2/4] parallel cold (jobs=4):    476bae254443e9356d69050aed255b0fee9eb10727abb1b76112257546c061f2 (matches cold)
      warm cached (jobs=4):      a2b122c1539856226f583ba20d4954ce360d6661eb9106c45d333672568bf505 (all 3 tasks cached)
[3/4] threshold diff (80 vs 90): exit_code=1, prepare_dataset cached, downstream artifacts updated
[4/4] 1-byte tamper convicted:   exit_code=2, kind=blob_mismatch
```

`model_regression_gate.py`:

```text
[1/4] baseline manifest (jobs=1 & jobs=2): db48f74a94f690a6...
[2/4] VRB1 bundle exported (1273B), offline verified, pinned in audit CAS
[3/4] regression diff detected: ['regression_gate', 'score_model']
[4/4] 1-byte bundle tamper convicted: exit_code=2, kind=bundle_truncated
```

`ml_eval_provenance.py`:

```text
[1/4] dag order + edges:   prepare_split, score_predictions, gate_release (2 edges)
[2/4] cold manifest + events: 81e571f1002130173c301b24384de3faf8053dda6ea3c60512d00040fa61ac9f (6 events, gate=PASS)
[3/4] dsse slsa provenance: format=dsse, subjects=4
[4/4] explain + rerun delta: prepare=spec_or_input_changed, gate=FAIL, diff_tasks=3
```

```sh
sh examples/run_and_verify.sh
```

Captured output:

```text
[1/4] run --pin --json:    {"exit_code":0,"failures":[],"manifest":"423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee","pinned":true,"tasks":[{"exit_code":0,"status":"succeeded","task_id":"line_count"},{"exit_code":0,"status":"succeeded","task_id":"normalize"}]}
[2/4] show --json:         {"manifest":"423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee","merkle_root":"bc914d26ad0a84979c6e0e059d7b1042fa958f2a3cb34f7a616e9dc86e672d23","tasks":[{"artifacts":[{"bytes":2,"digest":"4b96537429a67ce6fe102bd129861e298afdf279768df669cf8a286608c3338f","executable":false,"path":"lines.txt"}],"exec_digest":"4afbd7bb272fd812a5a8af21a9464861f641bdabfbd629c1f931e73b14ea6f6a","exit_code":0,"status":"succeeded","stderr":"c3dff712aede7ebba7f46332df054028d907425b80e8aff38caf8117e1d58e1f","stdout":"c3dff712aede7ebba7f46332df054028d907425b80e8aff38caf8117e1d58e1f","task_id":"line_count"},{"artifacts":[{"bytes":17,"digest":"5eec37b85b8f285e57f433a1c20bc6afe2177b4e53c9b3e63ee322c0437b4b17","executable":false,"path":"upper.txt"}],"exec_digest":"6b2ca56541f4a27027d1dec302d3a5ef511d35f0e041672532d6a10cb8a1db27","exit_code":0,"status":"succeeded","stderr":"c3dff712aede7ebba7f46332df054028d907425b80e8aff38caf8117e1d58e1f","stdout":"c3dff712aede7ebba7f46332df054028d907425b80e8aff38caf8117e1d58e1f","task_id":"normalize"}]}
[3/4] verify --json:       {"manifest":"423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee","merkle_root":"bc914d26ad0a84979c6e0e059d7b1042fa958f2a3cb34f7a616e9dc86e672d23","verified":true}
[4/4] gc --dry-run --json: {"dry_run":true,"object_bytes":0,"objects":0,"reachable":6,"tmp_bytes":0,"tmp_files":0}
```

```sh
sh examples/repeat_digest.sh
```

Captured output:

```text
[1/4] run A manifest:      423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee
[2/4] run B manifest:      423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee
[3/4] manifests match:     yes
[4/4] verify A and B:      verified=true, verified=true
      diff A vs B:         {"differences":[],"equivalent":true,"first":"423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee","second":"423f867f88c0d32cb9c5add81f60ae579b7c93186c249f66469a4fb397b4a0ee"}
```

Or run all five together alongside the crate-level Rust examples via `Makefile`:

```sh
make examples
```

## Crate-level Rust examples

For Rust library consumers embedding `verirun-core` or `verirun-store` directly:

```sh
cargo run --locked -p verirun-core --example canonical_and_digests
```

```text
canonical form: {"a":1,"b":[true,null]}
blob digest under the teaching hash: c8f666a73b3ba6c66ef3980a04297c7249f7c56b5ad04f895c3ce2fd1e9af398
digests are framed by domain tag, so a blob and an exec record
over the same bytes can never collide in the store's address space.
```

```sh
cargo run --locked -p verirun-store --example store_roundtrip
```

```text
stored 6a67e7afcfcc56dbbc6d367951208d0d7bd623ca8db193fc193cb2c758ec2b20 and 453f6d3801d5a5b480aac362f11350b6cb377b92a4cbff8b65bbc7630a0c5cd0
read back verified, and the digest matches the blob framing
dry run: 2 objects would be swept, 0 reachable
collected 2 objects (42 bytes); the store now holds the first object: false
```
