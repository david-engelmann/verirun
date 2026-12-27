#!/usr/bin/env python3
"""Zero-shell Python DAG with SLSA Provenance and pre-run cache explanation.

Demonstrates:
1. Building a 3-stage deterministic ML evaluation pipeline using
   ``PipelineBuilder.add_python_script`` (whose ``auto_depends`` defaults to
   ``True``) without any shell wrapper strings.
2. Streaming live task lifecycle events (``events=True``), verifying the
   manifest, rendering the DAG to Mermaid (``pipeline.graph()``), and emitting
   a deterministic DSSE SLSA Provenance v1.0 attestation (``verirun.attest``).
3. Modifying an input file and calling ``pipeline.explain(against=...)`` to
   inspect which tasks are cached, invalidated directly (``spec_or_input_changed``),
   or rebuilt downstream (``upstream_changed``) before executing.
"""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
import sys
import tempfile

REPO_ROOT = Path(__file__).resolve().parents[1]
if importlib.util.find_spec("verirun") is None:
    sys.path.insert(0, str(REPO_ROOT / "python"))

import verirun  # noqa: E402


def build_ml_pipeline(pass_accuracy: float) -> verirun.PipelineBuilder:
    """Construct a 3-stage Python evaluation DAG with inferred edges."""
    return (
        verirun.PipelineBuilder()
        .add_python_script(
            "prepare_split",
            """
            import json, pathlib
            rows = json.loads(pathlib.Path("inputs/eval_rows.json").read_text())
            clean = sorted(rows, key=lambda r: r["id"])
            pathlib.Path("outputs/clean_eval.json").write_text(
                json.dumps(clean, separators=(",", ":"))
            )
            """,
            inputs=["eval_rows.json"],
            outputs=["clean_eval.json"],
        )
        .add_python_script(
            "score_predictions",
            f"""
            import json, pathlib
            rows = json.loads(pathlib.Path("inputs/clean_eval.json").read_text())
            correct = sum(1 for r in rows if r["pred"] == r["label"])
            acc = round(correct / len(rows), 4)
            pathlib.Path("outputs/metrics.json").write_text(
                json.dumps({{"total": len(rows), "correct": correct, "accuracy": acc, "min_accuracy": {pass_accuracy}}}, separators=(",", ":"))
            )
            """,
            inputs=["clean_eval.json"],
            outputs=["metrics.json"],
        )
        .add_python_script(
            "gate_release",
            """
            import json, pathlib
            m = json.loads(pathlib.Path("inputs/metrics.json").read_text())
            gate = "PASS" if m["accuracy"] >= m["min_accuracy"] else "FAIL"
            pathlib.Path("outputs/verdict.json").write_text(
                json.dumps({"gate": gate, "accuracy": m["accuracy"]}, separators=(",", ":"))
            )
            """,
            inputs=["metrics.json"],
            outputs=["verdict.json"],
        )
    )


def main() -> int:
    with tempfile.TemporaryDirectory(prefix="verirun-ml-prov-") as tmp:
        root = Path(tmp)
        cas = root / "cas"
        rows_v1 = root / "eval_rows_v1.json"
        rows_v1.write_text(
            json.dumps(
                [
                    {"id": "ex2", "pred": 1, "label": 1},
                    {"id": "ex0", "pred": 1, "label": 1},
                    {"id": "ex3", "pred": 0, "label": 0},
                    {"id": "ex1", "pred": 0, "label": 1},
                ]
            ),
            encoding="utf-8",
        )

        pipeline = build_ml_pipeline(pass_accuracy=0.75)
        order = pipeline.validate()
        assert order == ("prepare_split", "score_predictions", "gate_release")

        rendered = pipeline.graph(fmt="mermaid")
        assert rendered.format == "mermaid"
        assert len(rendered.edges) == 2

        cold = pipeline.run(
            cas=cas,
            work=root / "work-1",
            inputs={"eval_rows.json": rows_v1},
            events=True,
            pin_manifest=True,
            check=True,
        )
        assert len(cold.events) == 6
        verirun.verify(cold.manifest, cas=cas)
        verdict_v1 = json.loads(
            verirun.read_artifact(
                cold.manifest, "gate_release", "verdict.json", cas=cas
            ).decode("utf-8")
        )
        assert verdict_v1["gate"] == "PASS", verdict_v1

        dsse = verirun.attest(
            cold.manifest,
            cas=cas,
            builder_id="https://github.com/david-engelmann/verirun/examples/ml-eval",
            dsse=True,
        )
        assert dsse.format == "dsse"
        assert dsse.subject_count == 4

        rows_v2 = root / "eval_rows_v2.json"
        rows_v2.write_text(
            json.dumps(
                [
                    {"id": "ex2", "pred": 0, "label": 1},
                    {"id": "ex0", "pred": 1, "label": 1},
                    {"id": "ex3", "pred": 0, "label": 0},
                    {"id": "ex1", "pred": 0, "label": 1},
                ]
            ),
            encoding="utf-8",
        )
        plan = pipeline.explain(
            cas=cas, against=cold.manifest, inputs={"eval_rows.json": rows_v2}
        )
        dispositions = {t.task_id: t.disposition for t in plan.tasks}
        assert dispositions == {
            "prepare_split": "spec_or_input_changed",
            "score_predictions": "upstream_changed",
            "gate_release": "upstream_changed",
        }, dispositions

        rerun = pipeline.run(
            cas=cas,
            work=root / "work-2",
            inputs={"eval_rows.json": rows_v2},
            check=True,
        )
        verdict_v2 = json.loads(
            verirun.read_artifact(
                rerun.manifest, "gate_release", "verdict.json", cas=cas
            ).decode("utf-8")
        )
        assert verdict_v2["gate"] == "FAIL", verdict_v2
        delta = verirun.diff(cold.manifest, rerun.manifest, cas=cas)
        assert not delta.equivalent and delta.exit_code == 1

        print(f"[1/4] dag order + edges:   {', '.join(rendered.order)} ({len(rendered.edges)} edges)")
        print(f"[2/4] cold manifest + events: {cold.manifest} ({len(cold.events)} events, gate={verdict_v1['gate']})")
        print(f"[3/4] dsse slsa provenance: format={dsse.format}, subjects={dsse.subject_count}")
        print(f"[4/4] explain + rerun delta: prepare={dispositions['prepare_split']}, gate={verdict_v2['gate']}, diff_tasks={len(delta.differences)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
