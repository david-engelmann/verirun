//! End-to-end integration tests for P1 CLI commands (`attest`, `explain`, `graph`,
//! and `run --events`).

#![forbid(unsafe_code)]

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn fresh_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "verirun-p1-{tag}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn remove_tree(root: &Path) {
    fn clear(path: &Path) {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() && !entry_path.is_symlink() {
                    clear(&entry_path);
                } else if let Ok(meta) = fs::metadata(&entry_path) {
                    let mut perms = meta.permissions();
                    #[allow(
                        clippy::permissions_set_readonly_false,
                        reason = "test cleanup must remove read-only fixtures"
                    )]
                    perms.set_readonly(false);
                    let _ = fs::set_permissions(&entry_path, perms);
                }
            }
        }
    }
    clear(root);
    let _ = fs::remove_dir_all(root);
}

fn make_writable(path: &Path) {
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o644)).expect("make writable");
    #[cfg(windows)]
    {
        let mut perms = fs::metadata(path).expect("object exists").permissions();
        #[allow(
            clippy::permissions_set_readonly_false,
            reason = "corruption oracle overwrites CAS object"
        )]
        perms.set_readonly(false);
        fs::set_permissions(path, perms).expect("make writable");
    }
}

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_verirun"))
        .args(args)
        .env_remove("SIM_SEED")
        .output()
        .expect("spawn verirun")
}

fn code(output: &Output) -> i32 {
    output.status.code().expect("process exited with status")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout utf8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr utf8")
}

fn count_cas_objects(cas: &Path) -> usize {
    let objects_dir = cas.join("objects");
    if !objects_dir.exists() {
        return 0;
    }
    let mut total = 0;
    for entry in fs::read_dir(&objects_dir)
        .expect("read objects dir")
        .flatten()
    {
        if entry.path().is_dir() {
            total += fs::read_dir(entry.path()).expect("read shard").count();
        }
    }
    total
}

fn two_stage_spec_json() -> String {
    serde_json::json!({
        "tasks": [
            {
                "task_id": "prepare",
                "executable": "sh",
                "args": ["-c", "cp inputs/raw.txt outputs/mid.txt"],
                "env": {},
                "inputs": ["raw.txt"],
                "outputs": ["mid.txt"],
                "depends_on": []
            },
            {
                "task_id": "score",
                "executable": "sh",
                "args": ["-c", "cat inputs/mid.txt > outputs/report.txt"],
                "env": {},
                "inputs": ["mid.txt"],
                "outputs": ["report.txt"],
                "depends_on": ["prepare"]
            }
        ]
    })
    .to_string()
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "covers Statement v1, DSSE envelope, blank builder, and tampered manifest"
)]
fn attest_emits_deterministic_in_toto_and_dsse_and_detects_tamper() {
    let root = fresh_dir("attest");
    let cas = root.join("cas");
    let raw = root.join("raw.txt");
    fs::write(&raw, "alpha\nbeta\n").expect("write input");
    let spec_path = root.join("pipeline.json");
    fs::write(&spec_path, two_stage_spec_json()).expect("write spec");

    let run_out = invoke(&[
        "run",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--work",
        root.join("work").to_str().expect("utf8"),
        "--input",
        &format!("raw.txt={}", raw.display()),
        "--json",
    ]);
    assert_eq!(code(&run_out), 0, "stderr: {}", stderr(&run_out));
    let run_json: serde_json::Value = serde_json::from_str(&stdout(&run_out)).expect("run json");
    let manifest_hex = run_json["manifest"].as_str().expect("manifest hex");

    let att1 = invoke(&[
        "attest",
        manifest_hex,
        "--cas",
        cas.to_str().expect("utf8"),
        "--json",
    ]);
    let att2 = invoke(&[
        "attest",
        manifest_hex,
        "--cas",
        cas.to_str().expect("utf8"),
        "--json",
    ]);
    assert_eq!(code(&att1), 0, "stderr: {}", stderr(&att1));
    assert_eq!(code(&att2), 0, "stderr: {}", stderr(&att2));
    assert_eq!(
        att1.stdout, att2.stdout,
        "attestation output must be deterministic"
    );

    let att_json: serde_json::Value = serde_json::from_str(&stdout(&att1)).expect("attest json");
    assert_eq!(att_json["manifest"], manifest_hex);
    assert_eq!(att_json["format"], "in-toto");
    assert_eq!(att_json["subject_count"], 3);
    assert_eq!(
        att_json["attestation"]["_type"],
        "https://in-toto.io/Statement/v1"
    );
    assert_eq!(
        att_json["attestation"]["predicateType"],
        "https://slsa.dev/provenance/v1"
    );

    let out_file = root.join("provenance.dsse.json");
    let dsse_out = invoke(&[
        "attest",
        manifest_hex,
        "--cas",
        cas.to_str().expect("utf8"),
        "--dsse",
        "--builder-id",
        "https://example.org/ci/runner",
        "--output",
        out_file.to_str().expect("utf8"),
        "--json",
    ]);
    assert_eq!(code(&dsse_out), 0, "stderr: {}", stderr(&dsse_out));
    let dsse_meta: serde_json::Value =
        serde_json::from_str(&stdout(&dsse_out)).expect("dsse summary");
    assert_eq!(dsse_meta["format"], "dsse");
    assert_eq!(dsse_meta["builder_id"], "https://example.org/ci/runner");

    let envelope: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&out_file).expect("read dsse"))
            .expect("valid dsse json");
    assert_eq!(envelope["payloadType"], "application/vnd.in-toto+json");
    assert!(envelope["payload"].as_str().is_some_and(|s| !s.is_empty()));
    assert_eq!(envelope["signatures"], serde_json::json!([]));

    // The DSSE form is deterministic too: the identical
    // invocation a second time produces byte-identical
    // summary output and a byte-identical envelope.
    let first_envelope = fs::read(&out_file).expect("read dsse");
    let dsse_out2 = invoke(&[
        "attest",
        manifest_hex,
        "--cas",
        cas.to_str().expect("utf8"),
        "--dsse",
        "--builder-id",
        "https://example.org/ci/runner",
        "--output",
        out_file.to_str().expect("utf8"),
        "--json",
    ]);
    assert_eq!(code(&dsse_out2), 0, "stderr: {}", stderr(&dsse_out2));
    assert_eq!(dsse_out.stdout, dsse_out2.stdout);
    assert_eq!(
        first_envelope,
        fs::read(&out_file).expect("read dsse again"),
        "DSSE envelope must be deterministic"
    );

    let bad_builder = invoke(&[
        "attest",
        manifest_hex,
        "--cas",
        cas.to_str().expect("utf8"),
        "--builder-id",
        "   ",
        "--json",
    ]);
    assert_eq!(code(&bad_builder), 3);

    // Corrupt manifest blob and ensure attest fails with exit 2.
    let obj_path = cas
        .join("objects")
        .join(&manifest_hex[..2])
        .join(manifest_hex);
    let mut bytes = fs::read(&obj_path).expect("read manifest object");
    bytes[0] ^= 0xff;
    make_writable(&obj_path);
    fs::write(&obj_path, bytes).expect("corrupt manifest");
    let corrupt_att = invoke(&[
        "attest",
        manifest_hex,
        "--cas",
        cas.to_str().expect("utf8"),
        "--json",
    ]);
    assert_eq!(code(&corrupt_att), 2);

    remove_tree(&root);
}

#[test]
#[allow(
    clippy::too_many_lines,
    reason = "covers cache hits, input mutations, cascades, new/removed tasks, and tamper errors"
)]
fn explain_reports_hits_input_changes_cascades_new_and_removed_without_cas_writes() {
    let root = fresh_dir("explain");
    let cas = root.join("cas");
    let raw = root.join("raw.txt");
    fs::write(&raw, "v1\n").expect("write raw v1");
    let spec_path = root.join("pipeline.json");
    fs::write(&spec_path, two_stage_spec_json()).expect("write spec");

    let run_out = invoke(&[
        "run",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--work",
        root.join("work").to_str().expect("utf8"),
        "--input",
        &format!("raw.txt={}", raw.display()),
        "--json",
    ]);
    assert_eq!(code(&run_out), 0);
    let run_json: serde_json::Value = serde_json::from_str(&stdout(&run_out)).expect("run json");
    let baseline = run_json["manifest"].as_str().expect("baseline");
    let objects_before = count_cas_objects(&cas);

    // Identical spec + inputs -> both tasks cache_hit.
    let exp_hit = invoke(&[
        "explain",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--against",
        baseline,
        "--input",
        &format!("raw.txt={}", raw.display()),
        "--json",
    ]);
    assert_eq!(code(&exp_hit), 0, "stderr: {}", stderr(&exp_hit));
    let hit_json: serde_json::Value = serde_json::from_str(&stdout(&exp_hit)).expect("json");
    assert_eq!(hit_json["tasks"][0]["task_id"], "prepare");
    assert_eq!(hit_json["tasks"][0]["disposition"], "cache_hit");
    assert_eq!(hit_json["tasks"][1]["task_id"], "score");
    assert_eq!(hit_json["tasks"][1]["disposition"], "cache_hit");
    assert_eq!(hit_json["removed_tasks"], serde_json::json!([]));
    assert_eq!(
        count_cas_objects(&cas),
        objects_before,
        "explain must not write to CAS"
    );

    // Mutate raw.txt -> prepare is spec_or_input_changed, score is upstream_changed.
    let raw_v2 = root.join("raw-v2.txt");
    fs::write(&raw_v2, "v2\n").expect("write raw v2");
    let exp_changed = invoke(&[
        "explain",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--against",
        baseline,
        "--input",
        &format!("raw.txt={}", raw_v2.display()),
        "--json",
    ]);
    assert_eq!(code(&exp_changed), 0, "stderr: {}", stderr(&exp_changed));
    let chg_json: serde_json::Value = serde_json::from_str(&stdout(&exp_changed)).expect("json");
    assert_eq!(chg_json["tasks"][0]["disposition"], "spec_or_input_changed");
    assert_eq!(chg_json["tasks"][1]["disposition"], "upstream_changed");
    assert_eq!(count_cas_objects(&cas), objects_before);

    // Modified spec: drop `score`, add `summary` depending on `prepare`.
    let spec_v2 = root.join("pipeline-v2.json");
    fs::write(
        &spec_v2,
        serde_json::json!({
            "tasks": [
                {
                    "task_id": "prepare",
                    "executable": "sh",
                    "args": ["-c", "cp inputs/raw.txt outputs/mid.txt"],
                    "env": {},
                    "inputs": ["raw.txt"],
                    "outputs": ["mid.txt"],
                    "depends_on": []
                },
                {
                    "task_id": "summary",
                    "executable": "sh",
                    "args": ["-c", "wc -l < inputs/mid.txt > outputs/count.txt"],
                    "env": {},
                    "inputs": ["mid.txt"],
                    "outputs": ["count.txt"],
                    "depends_on": ["prepare"]
                }
            ]
        })
        .to_string(),
    )
    .expect("write v2 spec");
    let exp_new = invoke(&[
        "explain",
        spec_v2.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--against",
        baseline,
        "--input",
        &format!("raw.txt={}", raw.display()),
        "--json",
    ]);
    assert_eq!(code(&exp_new), 0, "stderr: {}", stderr(&exp_new));
    let new_json: serde_json::Value = serde_json::from_str(&stdout(&exp_new)).expect("json");
    assert_eq!(new_json["tasks"][0]["disposition"], "cache_hit");
    assert_eq!(new_json["tasks"][1]["task_id"], "summary");
    assert_eq!(new_json["tasks"][1]["disposition"], "new_task");
    assert_eq!(new_json["removed_tasks"], serde_json::json!(["score"]));

    // Missing input exits 3; unknown/corrupt baseline exits 2.
    let exp_missing = invoke(&[
        "explain",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--against",
        baseline,
        "--json",
    ]);
    assert_eq!(code(&exp_missing), 3);

    let obj_path = cas.join("objects").join(&baseline[..2]).join(baseline);
    let mut bytes = fs::read(&obj_path).expect("read baseline");
    bytes[0] ^= 0x01;
    make_writable(&obj_path);
    fs::write(&obj_path, bytes).expect("corrupt baseline");
    let exp_corrupt = invoke(&[
        "explain",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--against",
        baseline,
        "--input",
        &format!("raw.txt={}", raw.display()),
        "--json",
    ]);
    assert_eq!(code(&exp_corrupt), 2);

    remove_tree(&root);
}

#[test]
fn explain_reports_uncached_same_digest_for_a_failed_baseline_task() {
    let root = fresh_dir("explain-failed");
    let cas = root.join("cas");
    let spec_path = root.join("pipeline.json");
    fs::write(
        &spec_path,
        serde_json::json!({
            "tasks": [
                {
                    "task_id": "boom",
                    "executable": "sh",
                    "args": ["-c", "exit 3"],
                    "env": {},
                    "inputs": [],
                    "outputs": [],
                    "depends_on": []
                }
            ]
        })
        .to_string(),
    )
    .expect("write spec");

    let run_out = invoke(&[
        "run",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--work",
        root.join("work").to_str().expect("utf8"),
        "--json",
    ]);
    assert_eq!(code(&run_out), 1, "stderr: {}", stderr(&run_out));
    let run_json: serde_json::Value = serde_json::from_str(&stdout(&run_out)).expect("run json");
    let baseline = run_json["manifest"].as_str().expect("baseline");

    // The baseline task failed, so no by-exec cache entry covers
    // its digest: the predicted digest matches the baseline and
    // the disposition is uncached_same_digest, not cache_hit.
    let exp = invoke(&[
        "explain",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--against",
        baseline,
        "--json",
    ]);
    assert_eq!(code(&exp), 0, "stderr: {}", stderr(&exp));
    let exp_json: serde_json::Value = serde_json::from_str(&stdout(&exp)).expect("json");
    assert_eq!(exp_json["tasks"][0]["task_id"], "boom");
    assert_eq!(exp_json["tasks"][0]["disposition"], "uncached_same_digest");

    remove_tree(&root);
}

#[test]
fn graph_renders_mermaid_dot_and_json_and_rejects_cycles() {
    let root = fresh_dir("graph");
    let spec_path = root.join("pipeline.json");
    fs::write(&spec_path, two_stage_spec_json()).expect("write spec");

    let mmd = invoke(&["graph", spec_path.to_str().expect("utf8")]);
    assert_eq!(code(&mmd), 0, "stderr: {}", stderr(&mmd));
    let mmd_text = stdout(&mmd);
    assert!(mmd_text.starts_with("flowchart LR\n"));
    assert!(mmd_text.contains("\"prepare\""));
    assert!(mmd_text.contains("\"mid.txt\""));

    let dot = invoke(&[
        "graph",
        spec_path.to_str().expect("utf8"),
        "--format",
        "dot",
    ]);
    assert_eq!(code(&dot), 0);
    let dot_text = stdout(&dot);
    assert!(dot_text.starts_with("digraph verirun {"));
    assert!(dot_text.contains("\"prepare\" -> \"score\" [label=\"mid.txt\"]"));

    let json_out = invoke(&["graph", spec_path.to_str().expect("utf8"), "--json"]);
    assert_eq!(code(&json_out), 0);
    let parsed: serde_json::Value = serde_json::from_str(&stdout(&json_out)).expect("graph json");
    assert_eq!(parsed["format"], "mermaid");
    assert_eq!(parsed["order"], serde_json::json!(["prepare", "score"]));
    assert_eq!(parsed["edges"][0]["from"], "prepare");
    assert_eq!(parsed["edges"][0]["to"], "score");
    assert_eq!(
        parsed["edges"][0]["artifacts"],
        serde_json::json!(["mid.txt"])
    );

    let cycle_path = root.join("cycle.json");
    fs::write(
        &cycle_path,
        serde_json::json!({
            "tasks": [
                {"task_id": "a", "executable": "true", "args": [], "env": {}, "inputs": [], "outputs": [], "depends_on": ["b"]},
                {"task_id": "b", "executable": "true", "args": [], "env": {}, "inputs": [], "outputs": [], "depends_on": ["a"]}
            ]
        })
        .to_string(),
    )
    .expect("write cycle");
    let bad = invoke(&["graph", cycle_path.to_str().expect("utf8"), "--json"]);
    assert_eq!(code(&bad), 3);

    remove_tree(&root);
}

#[test]
fn run_with_events_emits_ndjson_to_stderr_while_preserving_stdout_json() {
    let root = fresh_dir("events");
    let cas = root.join("cas");
    let raw = root.join("raw.txt");
    fs::write(&raw, "hello\n").expect("write raw");
    let spec_path = root.join("pipeline.json");
    fs::write(&spec_path, two_stage_spec_json()).expect("write spec");

    let out = invoke(&[
        "run",
        spec_path.to_str().expect("utf8"),
        "--cas",
        cas.to_str().expect("utf8"),
        "--work",
        root.join("work").to_str().expect("utf8"),
        "--input",
        &format!("raw.txt={}", raw.display()),
        "--events",
        "--json",
    ]);
    assert_eq!(code(&out), 0, "stderr: {}", stderr(&out));
    let summary: serde_json::Value =
        serde_json::from_str(&stdout(&out)).expect("valid stdout json");
    assert_eq!(summary["exit_code"], 0);

    let events: Vec<serde_json::Value> = stderr(&out)
        .lines()
        .filter(|line| line.trim_start().starts_with('{'))
        .map(|line| serde_json::from_str(line).expect("ndjson event line"))
        .collect();
    assert_eq!(events.len(), 4);
    assert_eq!(events[0]["event"], "task_started");
    assert_eq!(events[1]["event"], "task_completed");
    assert_eq!(events[1]["status"], "succeeded");
    assert_eq!(events[2]["event"], "task_started");
    assert_eq!(events[3]["event"], "task_completed");
    assert_eq!(events[3]["status"], "succeeded");

    // Stdout is byte-identical to the same run without
    // --events: the flag adds the stderr stream and changes
    // nothing else.
    let plain_root = fresh_dir("events-plain");
    let plain_cas = plain_root.join("cas");
    let plain_raw = plain_root.join("raw.txt");
    fs::write(&plain_raw, "hello\n").expect("write raw");
    let plain_spec = plain_root.join("pipeline.json");
    fs::write(&plain_spec, two_stage_spec_json()).expect("write spec");
    let plain = invoke(&[
        "run",
        plain_spec.to_str().expect("utf8"),
        "--cas",
        plain_cas.to_str().expect("utf8"),
        "--work",
        plain_root.join("work").to_str().expect("utf8"),
        "--input",
        &format!("raw.txt={}", plain_raw.display()),
        "--json",
    ]);
    assert_eq!(code(&plain), 0, "stderr: {}", stderr(&plain));
    assert_eq!(
        out.stdout, plain.stdout,
        "stdout must not change when --events is added"
    );
    remove_tree(&plain_root);

    // A task skipped after an upstream failure never starts:
    // it emits only its task_completed, with status skipped
    // (INV-CLI-9).
    let fail_root = fresh_dir("events-skipped");
    let fail_cas = fail_root.join("cas");
    let fail_spec = fail_root.join("pipeline.json");
    fs::write(
        &fail_spec,
        serde_json::json!({
            "tasks": [
                {
                    "task_id": "boom",
                    "executable": "sh",
                    "args": ["-c", "exit 3"],
                    "env": {},
                    "inputs": [],
                    "outputs": [],
                    "depends_on": []
                },
                {
                    "task_id": "downstream",
                    "executable": "sh",
                    "args": ["-c", "true"],
                    "env": {},
                    "inputs": [],
                    "outputs": [],
                    "depends_on": ["boom"]
                }
            ]
        })
        .to_string(),
    )
    .expect("write spec");
    let fail_out = invoke(&[
        "run",
        fail_spec.to_str().expect("utf8"),
        "--cas",
        fail_cas.to_str().expect("utf8"),
        "--work",
        fail_root.join("work").to_str().expect("utf8"),
        "--events",
        "--json",
    ]);
    assert_eq!(code(&fail_out), 1, "stderr: {}", stderr(&fail_out));
    let fail_events: Vec<serde_json::Value> = stderr(&fail_out)
        .lines()
        .filter(|line| line.trim_start().starts_with('{'))
        .map(|line| serde_json::from_str(line).expect("ndjson event line"))
        .collect();
    assert_eq!(fail_events.len(), 3);
    assert_eq!(fail_events[0]["event"], "task_started");
    assert_eq!(fail_events[0]["task_id"], "boom");
    assert_eq!(fail_events[1]["event"], "task_completed");
    assert_eq!(fail_events[1]["task_id"], "boom");
    assert_eq!(fail_events[1]["status"], "failed");
    assert_eq!(fail_events[2]["event"], "task_completed");
    assert_eq!(fail_events[2]["task_id"], "downstream");
    assert_eq!(fail_events[2]["status"], "skipped");
    remove_tree(&fail_root);

    remove_tree(&root);
}
