#!/usr/bin/env python3
"""Portable ML/eval regression gate with ``verirun`` VRB1 bundle transport.

Uses only the Python 3.10+ standard library and the ``verirun`` SDK:
1. Builds and executes a baseline evaluation pipeline into store A (`cas_a`),
   proving identical manifest digests across `jobs=1` and `jobs=2`.
2. Exports a canonical ``VRB1`` bundle, verifies it offline (`verify_bundle`),
   and imports + pins it into an isolated air-gapped audit store (`cas_b`).
3. Runs a regressed candidate threshold in `cas_b` and asserts `verirun.diff`
   catches the metric delta (`exit_code == 1`) while detecting single-byte
   bundle tampering cleanly (`exit_code == 2`).
"""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
if importlib.util.find_spec("verirun") is None:
    sys.path.insert(0, str(ROOT / "python"))

import verirun  # noqa: E402


def _eval_cmd(threshold: float) -> str:
    return (
        f"awk -v thr='{threshold}' "
        "'NR>1 { total++; if (($2 + 0) >= (thr + 0)) passed++ } "
        "END { printf \"{\\\"threshold\\\":%s,\\\"total\\\":%d,\\\"passed\\\":%d}\\n\", thr, total, passed }' "
        "inputs/dataset.tsv > outputs/metrics.json"
    )


def _gate_cmd() -> str:
    return (
        "passed=$(sed -n 's/.*\"passed\":\\([0-9]*\\).*/\\1/p' inputs/metrics.json); "
        "if [ \"$passed\" -ge 3 ]; then gate=PASS; else gate=FAIL; fi; "
        "printf '{\"gate\":\"%s\",\"passed\":%s}\\n' \"$gate\" \"$passed\" > outputs/verdict.json"
    )


def _build_pipeline(threshold: float) -> verirun.PipelineBuilder:
    return (
        verirun.PipelineBuilder()
        .add_task(
            task_id="score_model",
            executable="sh",
            args=["-c", _eval_cmd(threshold)],
            inputs=["dataset.tsv"],
            outputs=["metrics.json"],
            timeout_ms=15_000,
        )
        .add_task(
            task_id="regression_gate",
            executable="sh",
            args=["-c", _gate_cmd()],
            inputs=["metrics.json"],
            outputs=["verdict.json"],
            depends_on=["score_model"],
            timeout_ms=15_000,
        )
    )


def main() -> int:
    with tempfile.TemporaryDirectory(prefix="verirun-ml-gate-") as tmp:
        root = Path(tmp)
        dataset = root / "dataset.tsv"
        dataset.write_text(
            "id\tscore\nq1\t0.91\nq2\t0.84\nq3\t0.78\nq4\t0.62\n",
            encoding="utf-8",
        )
        cas_a = root / "cas-dev"
        cas_b = root / "cas-prod"
        work_a = root / "work-dev"
        work_b = root / "work-prod"
        bundle_path = root / "baseline.vrb"

        baseline_1 = _build_pipeline(0.75).run(
            cas=cas_a,
            work=work_a / "j1",
            inputs={"dataset.tsv": dataset},
            jobs=1,
            check=True,
        )
        baseline_2 = _build_pipeline(0.75).run(
            cas=root / "cas-dev-2",
            work=work_a / "j2",
            inputs={"dataset.tsv": dataset},
            jobs=2,
            check=True,
        )
        assert baseline_1.manifest == baseline_2.manifest
        print(f"[1/4] baseline manifest (jobs=1 & jobs=2): {baseline_1.manifest[:16]}...")

        exported = verirun.export_bundle(
            baseline_1.manifest, cas=cas_a, output=bundle_path
        )
        verified = verirun.verify_bundle(bundle_path)
        assert verified.verified and verified.manifest == baseline_1.manifest
        imported = verirun.import_bundle(bundle_path, cas=cas_b, pin=True)
        assert imported.pinned
        print(
            f"[2/4] VRB1 bundle exported ({exported.bundle_bytes}B), offline verified, pinned in audit CAS"
        )

        candidate = _build_pipeline(0.85).run(
            cas=cas_b,
            work=work_b,
            inputs={"dataset.tsv": dataset},
            jobs=2,
            check=True,
        )
        diff = verirun.diff(baseline_1.manifest, candidate.manifest, cas=cas_b)
        assert not diff.equivalent and diff.exit_code == 1
        print(f"[3/4] regression diff detected: {[d.task_id for d in diff.differences]}")

        bad_bundle = root / "tampered.vrb"
        raw = bytearray(bundle_path.read_bytes())
        raw[-1] ^= 0x01
        bad_bundle.write_bytes(bytes(raw))
        try:
            verirun.verify_bundle(bad_bundle)
            raise AssertionError("expected exit 2 conviction")
        except verirun.VerirunError as exc:
            assert exc.exit_code == 2
            print(f"[4/4] 1-byte bundle tamper convicted: exit_code={exc.exit_code}, kind={exc.kind}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
