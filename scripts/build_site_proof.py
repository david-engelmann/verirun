#!/usr/bin/env python3
"""Build a real, deterministic self-verifying VRB1 site proof for GitHub Pages.

Runs the real ``verirun`` CLI across two independent cold stores (``jobs=1``
and ``jobs=4``), asserts identical manifest digests and warm-cache diff
behavior, exports ``site-proof.vrb``, verifies it offline with
``verirun verify-bundle``, emits a deterministic SLSA Provenance v1.0 DSSE
envelope (``site-proof.dsse.json``), and writes ``site-proof.meta.json``.

Standard library only (Python 3.10+).
"""

from __future__ import annotations

import argparse
import importlib.util
import json
from pathlib import Path
import sys
import tempfile

REPO_ROOT = Path(__file__).resolve().parents[1]
if importlib.util.find_spec("verirun") is None:
    sys.path.insert(0, str(REPO_ROOT / "python"))

import verirun  # noqa: E402

SAMPLE_EVAL_CSV = """\
scenario,category,score,latency_ms
canonical_jcs,core,98,12
dag_cycle_refusal,validation,100,4
by_exec_cache_hit,cache,96,9
worker_determinism,scheduler,99,18
vrb1_tamper_flip,integrity,100,7
edge_path_escape,sandbox,82,11
"""

PASS_THRESHOLD = 85


def build_site_proof_pipeline(threshold: int = PASS_THRESHOLD) -> verirun.PipelineBuilder:
    """Build a portable 3-stage pure-Python evaluation DAG (bare python3)."""
    return (
        verirun.PipelineBuilder()
        .add_python_script(
            "prepare_dataset",
            """
            import csv, io, pathlib
            raw = pathlib.Path("inputs/raw_eval.csv").read_text(encoding="utf-8")
            reader = csv.DictReader(io.StringIO(raw))
            rows = sorted(
                (
                    {
                        "scenario": r["scenario"].strip(),
                        "category": r["category"].strip(),
                        "score": int(r["score"].strip()),
                        "latency_ms": int(r["latency_ms"].strip()),
                    }
                    for r in reader
                    if r.get("scenario", "").strip()
                ),
                key=lambda item: item["scenario"],
            )
            buf = io.StringIO(newline="")
            writer = csv.DictWriter(
                buf,
                fieldnames=["scenario", "category", "score", "latency_ms"],
                lineterminator="\\n",
            )
            writer.writeheader()
            writer.writerows(rows)
            pathlib.Path("outputs/clean_eval.csv").write_text(buf.getvalue(), encoding="utf-8")
            """,
            inputs=["raw_eval.csv"],
            outputs=["clean_eval.csv"],
        )
        .add_python_script(
            "score_candidates",
            f"""
            import csv, io, json, pathlib
            threshold = {threshold}
            text = pathlib.Path("inputs/clean_eval.csv").read_text(encoding="utf-8")
            rows = list(csv.DictReader(io.StringIO(text)))
            verdicts = []
            scores = []
            latencies = []
            passed = 0
            for r in rows:
                score = int(r["score"])
                latency = int(r["latency_ms"])
                ok = score >= threshold
                if ok:
                    passed += 1
                scores.append(score)
                latencies.append(latency)
                verdicts.append({{
                    "scenario": r["scenario"],
                    "category": r["category"],
                    "score": score,
                    "latency_ms": latency,
                    "passed": ok,
                }})
            total = len(verdicts)
            payload = {{
                "threshold": threshold,
                "total": total,
                "passed": passed,
                "failed": total - passed,
                "pass_rate": round(passed / total, 4) if total else 0.0,
                "mean_score": round(sum(scores) / total, 2) if total else 0.0,
                "mean_latency_ms": round(sum(latencies) / total, 2) if total else 0.0,
                "verdicts": verdicts,
            }}
            pathlib.Path("outputs/scores.json").write_text(
                json.dumps(payload, indent=2, sort_keys=True) + "\\n",
                encoding="utf-8",
            )
            """,
            inputs=["clean_eval.csv"],
            outputs=["scores.json"],
        )
        .add_python_script(
            "seal_report",
            """
            import json, pathlib
            metrics = json.loads(pathlib.Path("inputs/scores.json").read_text(encoding="utf-8"))
            verdict = "PASS" if metrics["pass_rate"] >= 0.8 else "FAIL"
            report = {
                "pipeline": "verirun-site-proof",
                "schema_version": 1,
                "gate_verdict": verdict,
                "threshold": metrics["threshold"],
                "total_scenarios": metrics["total"],
                "passed_scenarios": metrics["passed"],
                "failed_scenarios": metrics["failed"],
                "pass_rate": metrics["pass_rate"],
                "mean_score": metrics["mean_score"],
                "mean_latency_ms": metrics["mean_latency_ms"],
                "lineage": [
                    "prepare_dataset:clean_eval.csv",
                    "score_candidates:scores.json",
                    "seal_report:proof_report.json",
                ],
                "note": "Real deterministic run verified offline via VRB1 bundle in CLI and browser WASM.",
            }
            pathlib.Path("outputs/proof_report.json").write_text(
                json.dumps(report, indent=2, sort_keys=True) + "\\n",
                encoding="utf-8",
            )
            """,
            inputs=["scores.json"],
            outputs=["proof_report.json"],
        )
    )


def generate_site_proof(out_dir: Path) -> dict[str, object]:
    """Execute the deterministic site-proof pipeline and write bundle, DSSE, and meta."""
    out_dir.mkdir(parents=True, exist_ok=True)
    binary = verirun.find_binary()
    cli_version = verirun.version(binary=binary)

    pipeline = build_site_proof_pipeline()
    order = pipeline.validate()
    if order != ("prepare_dataset", "score_candidates", "seal_report"):
        raise RuntimeError(f"unexpected topological order: {order}")

    rendered_graph = pipeline.graph(fmt="mermaid", binary=binary)

    with tempfile.TemporaryDirectory(prefix="verirun-site-proof-") as tmp:
        root = Path(tmp)
        raw_input = root / "raw_eval.csv"
        raw_input.write_text(SAMPLE_EVAL_CSV, encoding="utf-8")

        cas_a = root / "cas-a"
        cas_b = root / "cas-b"
        work_a = root / "work-a"
        work_b = root / "work-b"
        work_warm = root / "work-warm"

        # 1) Cold run A (jobs=1) and independent cold run B (jobs=4).
        cold_a = pipeline.run(
            cas=cas_a,
            work=work_a,
            inputs={"raw_eval.csv": raw_input},
            jobs=1,
            pin_manifest=True,
            check=True,
            binary=binary,
        )
        cold_b = pipeline.run(
            cas=cas_b,
            work=work_b,
            inputs={"raw_eval.csv": raw_input},
            jobs=4,
            pin_manifest=True,
            check=True,
            binary=binary,
        )
        if cold_a.manifest != cold_b.manifest:
            raise RuntimeError(
                f"cold digest mismatch across stores: jobs=1 {cold_a.manifest} != jobs=4 {cold_b.manifest}"
            )

        ver_a = verirun.verify(cold_a.manifest, cas=cas_a, binary=binary)
        ver_b = verirun.verify(cold_b.manifest, cas=cas_b, binary=binary)
        if not (ver_a.verified and ver_b.verified):
            raise RuntimeError("cold manifest verification failed")

        # 2) Warm cached run in cas_a (jobs=4) and diff checks.
        warm = pipeline.run(
            cas=cas_a,
            work=work_warm,
            inputs={"raw_eval.csv": raw_input},
            jobs=4,
            check=True,
            binary=binary,
        )
        all_cached = all(t.status == "cached" for t in warm.tasks)
        if not all_cached:
            raise RuntimeError(f"expected all tasks cached on warm rerun, got: {warm.tasks}")

        diff_strict = verirun.diff(
            cold_a.manifest,
            warm.manifest,
            cas=cas_a,
            ignore_cache_status=False,
            binary=binary,
        )
        diff_ignored = verirun.diff(
            cold_a.manifest,
            warm.manifest,
            cas=cas_a,
            ignore_cache_status=True,
            binary=binary,
        )
        if diff_strict.equivalent or diff_strict.exit_code != 1:
            raise RuntimeError(f"expected strict diff exit 1, got: {diff_strict}")
        if not diff_ignored.equivalent or diff_ignored.exit_code != 0:
            raise RuntimeError(f"expected ignore-cache-status diff exit 0, got: {diff_ignored}")

        # 3) Export VRB1 proof bundle and verify offline.
        bundle_path = out_dir / "site-proof.vrb"
        export_res = verirun.export_bundle(
            cold_a.manifest, cas=cas_a, output=bundle_path, binary=binary
        )
        bundle_ver = verirun.verify_bundle(bundle_path, binary=binary)
        if not bundle_ver.verified:
            raise RuntimeError("offline verify_bundle failed on exported site-proof.vrb")
        if bundle_ver.manifest != cold_a.manifest or bundle_ver.merkle_root != ver_a.merkle_root:
            raise RuntimeError("bundle manifest/merkle_root mismatch against verified store")

        # 4) Emit deterministic SLSA Provenance v1.0 DSSE envelope.
        dsse_path = out_dir / "site-proof.dsse.json"
        dsse_res = verirun.attest(
            cold_a.manifest,
            cas=cas_a,
            dsse=True,
            output=dsse_path,
            binary=binary,
        )

        # 5) Write site-proof metadata JSON.
        meta: dict[str, object] = {
            "verirun_version": cli_version,
            "manifest_digest": cold_a.manifest,
            "merkle_root": ver_a.merkle_root,
            "bundle_bytes": bundle_path.stat().st_size,
            "task_count": len(cold_a.tasks),
            "blob_count": export_res.blob_count,
            "subject_count": dsse_res.subject_count,
            "repeat_digest_check": {
                "jobs_1_manifest": cold_a.manifest,
                "jobs_4_manifest": cold_b.manifest,
                "equal": cold_a.manifest == cold_b.manifest,
            },
            "warm_cache_check": {
                "warm_manifest": warm.manifest,
                "diff_strict_exit": diff_strict.exit_code,
                "diff_ignore_cache_exit": diff_ignored.exit_code,
                "all_cached": all_cached,
            },
            "verify_command": "verirun verify-bundle site-proof.vrb",
            "mermaid_dag": rendered_graph.graph,
        }
        meta_path = out_dir / "site-proof.meta.json"
        meta_path.write_text(
            json.dumps(meta, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        return meta


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Generate deterministic self-verifying site-proof.vrb artifacts."
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=REPO_ROOT / "book" / "src" / "playground",
        help="Destination directory for site-proof.vrb, site-proof.dsse.json, and site-proof.meta.json",
    )
    args = parser.parse_args(argv)
    meta = generate_site_proof(args.out_dir.resolve())
    print(
        f"site-proof ok: manifest={meta['manifest_digest']} "
        f"merkle_root={meta['merkle_root']} "
        f"bundle_bytes={meta['bundle_bytes']} "
        f"blobs={meta['blob_count']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
