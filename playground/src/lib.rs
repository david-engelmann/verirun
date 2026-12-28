//! Pure-Rust WebAssembly workbench over `verirun-core` powering the interactive
//! 3-tab browser playground:
//! 1. Virtual 3-task DAG, verified `by-exec` cache, host-noise invariance, `diff`,
//!    and upfront `exit 3` spec validation.
//! 2. Portable `"VRB1"` wire inspector, 5-class tamper lab, `.vrb` download, and
//!    client-side offline drag-and-drop `.vrb` verifier.
//! 3. Strict RFC 8785 (JCS) parser + Pattern S SHA-256 verifier.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use sha2::Digest as _;
use verirun_core::bundle::{
    BUNDLE_HEADER_BYTES, BundleError, encode_bundle, manifest_blob_references, verify_bundle_bytes,
};
use verirun_core::canonical;
use verirun_core::dag::validate_run_spec;
use verirun_core::digest::{
    Digest, DomainTag, HasherFactory, StreamingHasher, TaskStatus, env_digest, exec_digest,
    hash_bytes, input_digest, node_digest,
};
use verirun_core::error::VerifyError;
use verirun_core::manifest::{
    ArtifactRecord, DiffOptions, Manifest, TaskDiffDetail, TaskDifference, TaskRecord,
    diff_task_details,
};
use verirun_core::parse::parse;
use verirun_core::value::Value;
use wasm_bindgen::prelude::*;

const FIXED_ENV: [(&str, &str); 3] = [("LC_ALL", "C"), ("SOURCE_DATE_EPOCH", "0"), ("TZ", "UTC")];

struct WasmHasher(sha2::Sha256);

impl StreamingHasher for WasmHasher {
    fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    fn finalize(self: Box<Self>) -> Digest {
        let raw: [u8; 32] = self.0.finalize().into();
        Digest::from_bytes(raw)
    }
}

struct WasmSha256Factory;

impl HasherFactory for WasmSha256Factory {
    fn new_hasher(&self, _tag: DomainTag) -> Box<dyn StreamingHasher> {
        Box::new(WasmHasher(sha2::Sha256::new()))
    }
}

fn escape_json(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 8);
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

fn escape_xml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

fn canonicalize_one(raw: &str) -> Result<(String, String), String> {
    let parsed = parse(raw.as_bytes()).map_err(|err| err.to_string())?;
    let bytes = canonical::to_vec(&parsed).map_err(|err| err.to_string())?;
    let canonical_text = String::from_utf8(bytes.clone()).map_err(|err| err.to_string())?;
    let digest = hash_bytes(&WasmSha256Factory, DomainTag::Blob, &bytes).to_hex();
    Ok((canonical_text, digest))
}

/// Parse two JSON inputs under `verirun-core`'s strict parser, encode both with
/// RFC 8785 (JCS), compute Pattern S SHA-256 `verirun/v1/blob` digests, and return JSON.
#[must_use]
#[wasm_bindgen]
pub fn inspect_canonical_json(input_a: &str, input_b: &str) -> String {
    let res_a = canonicalize_one(input_a);
    let res_b = canonicalize_one(input_b);
    let (ok_a, can_a, dig_a, err_a) = match res_a {
        Ok((c, d)) => (true, c, d, String::new()),
        Err(e) => (false, String::new(), String::new(), e),
    };
    let (ok_b, can_b, dig_b, err_b) = match res_b {
        Ok((c, d)) => (true, c, d, String::new()),
        Err(e) => (false, String::new(), String::new(), e),
    };
    let eq = ok_a && ok_b && can_a == can_b && dig_a == dig_b;
    format!(
        "{{\"ok_a\":{ok_a},\"canonical_a\":\"{}\",\"digest_a\":\"{}\",\"error_a\":\"{}\",\"ok_b\":{ok_b},\"canonical_b\":\"{}\",\"digest_b\":\"{}\",\"error_b\":\"{}\",\"equivalent\":{eq}}}",
        escape_json(&can_a),
        escape_json(&dig_a),
        escape_json(&err_a),
        escape_json(&can_b),
        escape_json(&dig_b),
        escape_json(&err_b),
    )
}

/// Validate a JSON run specification via `verirun_core::parse` + `validate_run_spec`,
/// returning structured topological order or exact exit-3 rejection diagnostic.
#[must_use]
#[wasm_bindgen]
pub fn validate_spec_json(spec_json: &str) -> String {
    let parsed = match parse(spec_json.as_bytes()) {
        Ok(v) => v,
        Err(err) => {
            return format!(
                "{{\"ok\":false,\"exit_code\":3,\"kind\":\"parse_error\",\"error\":\"{}\",\"order\":[]}}",
                escape_json(&err.to_string())
            );
        }
    };
    match validate_run_spec(&parsed) {
        Ok(dag) => {
            let mut order_json = String::from("[");
            for (idx, tid) in dag.order.iter().enumerate() {
                if idx > 0 {
                    order_json.push(',');
                }
                let _ = write!(order_json, "\"{}\"", escape_json(tid));
            }
            order_json.push(']');
            format!("{{\"ok\":true,\"exit_code\":0,\"order\":{order_json},\"error\":\"\"}}")
        }
        Err(err) => format!(
            "{{\"ok\":false,\"exit_code\":3,\"kind\":\"dag_error\",\"error\":\"{}\",\"order\":[]}}",
            escape_json(&err.to_string())
        ),
    }
}

/// Return a curated malformed spec JSON for Tab 1's hostile-spec preset buttons.
#[must_use]
#[wasm_bindgen]
pub fn hostile_spec_preset(kind: &str) -> String {
    match kind {
        "cycle" => r#"{"tasks":[
  {"task_id":"prepare_dataset","executable":"sh","args":["-c","true"],"env":{},"inputs":[],"outputs":["clean.csv"],"depends_on":["summarize_report"]},
  {"task_id":"summarize_report","executable":"sh","args":["-c","true"],"env":{},"inputs":["clean.csv"],"outputs":["report.json"],"depends_on":["prepare_dataset"]}
]}"#
        .to_string(),
        "duplicate_output" => r#"{"tasks":[
  {"task_id":"branch_a","executable":"sh","args":["-c","true"],"env":{},"inputs":[],"outputs":["scores.json"],"depends_on":[]},
  {"task_id":"branch_b","executable":"sh","args":["-c","true"],"env":{},"inputs":[],"outputs":["./scores.json"],"depends_on":[]}
]}"#
        .to_string(),
        "reserved_env" => r#"{"tasks":[
  {"task_id":"prepare_dataset","executable":"sh","args":["-c","true"],"env":{"Path":"/usr/local/bin"},"inputs":[],"outputs":["clean.csv"],"depends_on":[]}
]}"#
        .to_string(),
        "path_escape" => r#"{"tasks":[
  {"task_id":"score_candidates","executable":"sh","args":["-c","true"],"env":{},"inputs":["../secret.csv"],"outputs":["scores.json"],"depends_on":[]}
]}"#
        .to_string(),
        _ => r#"{"tasks":[
  {"task_id":"prepare_dataset","executable":"sh","args":["-c","prep"],"env":{},"inputs":["raw.csv"],"outputs":["clean.csv"],"depends_on":[]},
  {"task_id":"score_candidates","executable":"sh","args":["-c","score"],"env":{"THRESHOLD":"80"},"inputs":["clean.csv"],"outputs":["scores.json"],"depends_on":["prepare_dataset"]},
  {"task_id":"summarize_report","executable":"sh","args":["-c","summarize"],"env":{},"inputs":["scores.json"],"outputs":["report.txt"],"depends_on":["score_candidates"]}
]}"#
        .to_string(),
    }
}

fn build_merkle_levels(leaves: &[Digest]) -> Vec<Vec<Digest>> {
    if leaves.is_empty() {
        let empty = hash_bytes(&WasmSha256Factory, DomainTag::Empty, &[]);
        return vec![vec![empty]];
    }
    let mut levels = vec![leaves.to_vec()];
    let mut current = leaves.to_vec();
    while current.len() > 1 {
        let mut next = Vec::with_capacity(current.len().div_ceil(2));
        for pair in current.chunks(2) {
            if pair.len() == 2 {
                next.push(node_digest(&WasmSha256Factory, &pair[0], &pair[1]));
            } else {
                next.push(pair[0]);
            }
        }
        levels.push(next.clone());
        current = next;
    }
    levels
}

#[expect(
    clippy::suboptimal_flops,
    reason = "the layout keeps its plain two-step rounding so the rendered coordinates stay as they are, the fused form rounding once instead of twice"
)]
fn merkle_node_coord(rows: usize, lvl_idx: usize, node_idx: usize, count: usize) -> (f64, f64) {
    let svg_w = 880.0_f64;
    let row_h = 68.0_f64;
    #[expect(
        clippy::cast_precision_loss,
        reason = "tree level indices fit exact f64 coordinates"
    )]
    let y = ((rows - 1 - lvl_idx) as f64).mul_add(row_h, 40.0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "node counts fit exact f64 coordinates"
    )]
    let x = ((node_idx as f64 + 0.5) / (count.max(1) as f64)) * (svg_w - 40.0) + 20.0;
    (x, y)
}

fn render_merkle_svg(tasks: &[TaskRecord], tamper_leaf: Option<usize>) -> String {
    render_merkle_svg_state(tasks, tamper_leaf, false)
}

fn merkle_dirty_matrix(
    levels: &[Vec<Digest>],
    leaf_count: usize,
    tamper_leaf: Option<usize>,
    tamper_all: bool,
) -> Vec<Vec<bool>> {
    let mut dirty: Vec<Vec<bool>> = levels
        .iter()
        .map(|lvl| vec![tamper_all; lvl.len()])
        .collect();
    if !tamper_all
        && let Some(t_idx) = tamper_leaf
        && leaf_count > 0
    {
        let mut idx = t_idx.min(leaf_count - 1);
        for d_row in &mut dirty {
            if idx < d_row.len() {
                d_row[idx] = true;
            }
            idx /= 2;
        }
    }
    dirty
}

fn render_merkle_svg_state(
    tasks: &[TaskRecord],
    tamper_leaf: Option<usize>,
    tamper_all: bool,
) -> String {
    let leaves: Vec<Digest> = tasks
        .iter()
        .map(|rec| rec.record_digest(&WasmSha256Factory))
        .collect();
    let levels = build_merkle_levels(&leaves);
    let rows = levels.len();
    let svg_w = 880.0_f64;
    let row_h = 68.0_f64;
    #[expect(
        clippy::cast_precision_loss,
        reason = "tree height fits exact f64 coordinates"
    )]
    let svg_h = (rows as f64).mul_add(row_h, 34.0);
    let dirty = merkle_dirty_matrix(&levels, leaves.len(), tamper_leaf, tamper_all);

    let mut svg = String::with_capacity(2048);
    let frame_stroke = if tamper_all { "#f87171" } else { "#30363d" };
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.0} {svg_h:.0}\" role=\"img\" aria-label=\"Merkle commitment tree\">"
    );
    let _ = writeln!(
        svg,
        "<rect width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" rx=\"10\" fill=\"#0d1117\" stroke=\"{frame_stroke}\"/>"
    );
    for lvl_idx in 0..rows.saturating_sub(1) {
        let child_count = levels[lvl_idx].len();
        let parent_count = levels[lvl_idx + 1].len();
        for (c_idx, &is_dirty) in dirty[lvl_idx].iter().enumerate().take(child_count) {
            let p_idx = c_idx / 2;
            let (cx, cy) = merkle_node_coord(rows, lvl_idx, c_idx, child_count);
            let (px, py) = merkle_node_coord(rows, lvl_idx + 1, p_idx, parent_count);
            let stroke = if is_dirty { "#f87171" } else { "#30363d" };
            let _ = writeln!(
                svg,
                "<line x1=\"{px:.1}\" y1=\"{:.1}\" x2=\"{cx:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"1.6\"/>",
                py + 16.0,
                cy - 16.0
            );
        }
    }
    for (lvl_idx, lvl) in levels.iter().enumerate() {
        for (n_idx, digest) in lvl.iter().enumerate() {
            let (x, y) = merkle_node_coord(rows, lvl_idx, n_idx, lvl.len());
            let is_dirty = dirty[lvl_idx][n_idx];
            let stroke = if is_dirty {
                "#f87171"
            } else if lvl_idx + 1 == rows {
                "#38bdf8"
            } else {
                "#34d399"
            };
            let title = if lvl_idx == 0 {
                tasks
                    .get(n_idx)
                    .map_or_else(|| "empty".to_string(), |t| escape_xml(&t.task_id))
            } else if lvl_idx + 1 == rows {
                "merkle_root".to_string()
            } else {
                format!("node[{lvl_idx},{n_idx}]")
            };
            let hex = digest.to_hex();
            let short = hex.get(..10).unwrap_or(&hex);
            #[expect(
                clippy::cast_precision_loss,
                reason = "node counts fit exact f64 coordinates"
            )]
            let box_w = 156.0_f64.min((svg_w - 40.0) / (lvl.len().max(1) as f64) - 8.0);
            let bx = box_w.mul_add(-0.5, x);
            let _ = writeln!(
                svg,
                "<rect x=\"{bx:.1}\" y=\"{:.1}\" width=\"{box_w:.1}\" height=\"32\" rx=\"6\" fill=\"#161b22\" stroke=\"{stroke}\" stroke-width=\"1.4\"/>",
                y - 16.0
            );
            let _ = writeln!(
                svg,
                "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#e6edf3\" font-family=\"ui-sans-serif,sans-serif\" font-size=\"10\" font-weight=\"600\">{title}</text>",
                y - 2.0
            );
            let _ = writeln!(
                svg,
                "<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{stroke}\" font-family=\"ui-monospace,Menlo,monospace\" font-size=\"9\">{short}..</text>",
                y + 11.0
            );
        }
    }
    svg.push_str("</svg>\n");
    svg
}

#[expect(
    clippy::suboptimal_flops,
    reason = "the layout keeps its plain two-step rounding so the rendered coordinates stay as they are, the fused form rounding once instead of twice"
)]
fn render_dag_svg(tasks: &[TaskRecord]) -> String {
    let svg_w = 880.0_f64;
    let svg_h = 122.0_f64;
    let mut svg = String::with_capacity(1536);
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.0} {svg_h:.0}\" role=\"img\" aria-label=\"3-task DAG execution graph\">"
    );
    let _ = writeln!(
        svg,
        "<rect width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" rx=\"10\" fill=\"#0d1117\" stroke=\"#30363d\"/>"
    );

    let ordered_ids = ["prepare_dataset", "score_candidates", "summarize_report"];
    let mut ordered: Vec<&TaskRecord> = Vec::with_capacity(3);
    for id in ordered_ids {
        if let Some(rec) = tasks.iter().find(|r| r.task_id == id) {
            ordered.push(rec);
        }
    }
    let count = ordered.len().max(1);
    let box_w = 240.0_f64;
    #[expect(
        clippy::cast_precision_loss,
        reason = "small 3-node DAG index and count fit exact f64 coordinates"
    )]
    let gap = (svg_w - (count as f64 * box_w) - 48.0) / ((count.saturating_sub(1)).max(1) as f64);

    for idx in 0..ordered.len().saturating_sub(1) {
        #[expect(
            clippy::cast_precision_loss,
            reason = "small 3-node DAG index fits exact f64 coordinates"
        )]
        let x1 = 24.0 + (idx as f64) * (box_w + gap) + box_w;
        #[expect(
            clippy::cast_precision_loss,
            reason = "small 3-node DAG index fits exact f64 coordinates"
        )]
        let x2 = 24.0 + ((idx + 1) as f64) * (box_w + gap);
        let y = 61.0_f64;
        let _ = writeln!(
            svg,
            "<line x1=\"{x1:.1}\" y1=\"{y:.1}\" x2=\"{x2:.1}\" y2=\"{y:.1}\" stroke=\"#58a6ff\" stroke-width=\"2\"/>"
        );
        let _ = writeln!(
            svg,
            "<polygon points=\"{x2:.1},{y:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"#58a6ff\"/>",
            x2 - 7.0,
            y - 4.0,
            x2 - 7.0,
            y + 4.0
        );
    }

    for (idx, rec) in ordered.iter().enumerate() {
        #[expect(
            clippy::cast_precision_loss,
            reason = "small 3-node DAG index fits exact f64 coordinates"
        )]
        let x = 24.0 + (idx as f64) * (box_w + gap);
        let is_cached = rec.status == TaskStatus::Cached;
        let border = if is_cached { "#38bdf8" } else { "#34d399" };
        let status_label = if is_cached { "CACHED" } else { "SUCCEEDED" };
        let exec_hex = rec.exec_digest.to_hex();
        let art_name = rec.artifacts.first().map_or("none", |a| a.path.as_str());
        let art_bytes = rec.artifacts.first().map_or(0, |a| a.bytes);
        let _ = writeln!(
            svg,
            "<rect x=\"{x:.1}\" y=\"18\" width=\"{box_w:.1}\" height=\"86\" rx=\"8\" fill=\"#161b22\" stroke=\"{border}\" stroke-width=\"1.6\"/>"
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"39\" fill=\"#e6edf3\" font-family=\"ui-sans-serif,sans-serif\" font-size=\"12\" font-weight=\"700\">{}</text>",
            x + 12.0,
            escape_xml(&rec.task_id)
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"39\" text-anchor=\"end\" fill=\"{border}\" font-family=\"ui-monospace,Menlo,monospace\" font-size=\"10\" font-weight=\"700\">{status_label}</text>",
            x + box_w - 12.0
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"62\" fill=\"#8b949e\" font-family=\"ui-monospace,Menlo,monospace\" font-size=\"10\">exec: {}..</text>",
            x + 12.0,
            &exec_hex[..14]
        );
        let _ = writeln!(
            svg,
            "<text x=\"{:.1}\" y=\"82\" fill=\"#c9d1d9\" font-family=\"ui-monospace,Menlo,monospace\" font-size=\"10\">out: {} ({art_bytes}B)</text>",
            x + 12.0,
            escape_xml(art_name)
        );
    }

    svg.push_str("</svg>\n");
    svg
}

struct BuiltRun {
    manifest_digest: Digest,
    manifest: Manifest,
    bundle_wire: Vec<u8>,
}

fn effective_env_digest(extra: &[(&str, &str)]) -> Digest {
    let mut pairs: Vec<(String, String)> = FIXED_ENV
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
    for (k, v) in extra {
        pairs.push(((*k).to_string(), (*v).to_string()));
    }
    env_digest(&WasmSha256Factory, &pairs)
}

fn build_spec_json(threshold: i64) -> String {
    format!(
        r#"{{"tasks":[
  {{"task_id":"prepare_dataset","executable":"sh","args":["-c","normalize raw.csv -> clean.csv"],"env":{{}},"inputs":["raw.csv"],"outputs":["clean.csv"],"depends_on":[]}},
  {{"task_id":"score_candidates","executable":"sh","args":["-c","score clean.csv >= THRESHOLD"],"env":{{"THRESHOLD":"{threshold}"}},"inputs":["clean.csv"],"outputs":["scores.json"],"depends_on":["prepare_dataset"]}},
  {{"task_id":"summarize_report","executable":"sh","args":["-c","summarize scores.json -> report.txt"],"env":{{}},"inputs":["scores.json"],"outputs":["report.txt"],"depends_on":["score_candidates"]}}
]}}"#
    )
}

fn run_task_prepare(raw_csv: &str) -> Vec<u8> {
    let mut rows: Vec<(String, i64)> = Vec::new();
    for line in raw_csv.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("candidate,") {
            continue;
        }
        if let Some((name, score_str)) = trimmed.split_once(',')
            && let Ok(score) = score_str.trim().parse::<i64>()
        {
            rows.push((name.trim().to_string(), score));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out = String::from("candidate,score\n");
    for (name, score) in rows {
        let _ = writeln!(out, "{name},{score}");
    }
    out.into_bytes()
}

fn run_task_score(clean_csv: &[u8], threshold: i64) -> Vec<u8> {
    let text = String::from_utf8_lossy(clean_csv);
    let mut passed = Vec::new();
    for line in text.lines().skip(1) {
        if let Some((name, score_str)) = line.split_once(',')
            && let Ok(score) = score_str.trim().parse::<i64>()
            && score >= threshold
        {
            passed.push((name.to_string(), score));
        }
    }
    let mut json = String::from("{\"threshold\":");
    let _ = write!(json, "{threshold},\"passed\":[");
    for (i, (name, score)) in passed.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        let _ = write!(
            json,
            "{{\"name\":\"{}\",\"score\":{score}}}",
            escape_json(name)
        );
    }
    json.push_str("]}\n");
    json.into_bytes()
}

fn run_task_summarize(scores_json: &[u8]) -> Vec<u8> {
    let passed_count = parse(scores_json).map_or(0, |v| match v {
        Value::Object(pairs) => pairs
            .into_iter()
            .find(|(k, _)| k == "passed")
            .and_then(|(_, val)| match val {
                Value::Array(arr) => Some(arr.len()),
                _ => None,
            })
            .unwrap_or(0),
        _ => 0,
    });
    format!("passed_candidates={passed_count}\n").into_bytes()
}

const fn difference_label(diff: TaskDifference) -> &'static str {
    match diff {
        TaskDifference::OnlyInFirst => "only_in_first",
        TaskDifference::OnlyInSecond => "only_in_second",
        TaskDifference::Changed(_) => "changed",
    }
}

fn encode_diff_details_json(first: &Digest, second: &Digest, details: &[TaskDiffDetail]) -> String {
    let mut diffs_json = String::from("[");
    for (idx, d) in details.iter().enumerate() {
        if idx > 0 {
            diffs_json.push(',');
        }
        let mut arts = String::from("[");
        for (a_idx, art) in d.artifact_deltas.iter().enumerate() {
            if a_idx > 0 {
                arts.push(',');
            }
            let delta_str = match (art.first_bytes, art.second_bytes) {
                (Some(a), Some(b)) => (i128::from(b) - i128::from(a)).to_string(),
                _ => "null".to_string(),
            };
            let _ = write!(
                arts,
                "{{\"path\":\"{}\",\"kind\":\"{}\",\"first_bytes\":{},\"second_bytes\":{},\"byte_delta\":{delta_str}}}",
                escape_json(&art.path),
                art.kind.as_str(),
                art.first_bytes
                    .map_or_else(|| "null".to_string(), |b| b.to_string()),
                art.second_bytes
                    .map_or_else(|| "null".to_string(), |b| b.to_string()),
            );
        }
        arts.push(']');
        let _ = write!(
            diffs_json,
            "{{\"task_id\":\"{}\",\"kind\":\"{}\",\"exec_changed\":{},\"first_status\":{},\"second_status\":{},\"artifact_deltas\":{arts}}}",
            escape_json(&d.task_id),
            difference_label(d.difference),
            d.exec_digest_changed,
            d.first_status
                .map_or_else(|| "null".to_string(), |s| format!("\"{}\"", s.as_str())),
            d.second_status
                .map_or_else(|| "null".to_string(), |s| format!("\"{}\"", s.as_str())),
        );
    }
    diffs_json.push(']');
    let equivalent = details.is_empty();
    let exit_code = i32::from(!equivalent);
    format!(
        "{{\"first\":\"{}\",\"second\":\"{}\",\"equivalent\":{equivalent},\"exit_code\":{exit_code},\"differences\":{diffs_json}}}",
        first.to_hex(),
        second.to_hex(),
    )
}

fn short_hex(d: &Digest) -> String {
    d.to_hex().chars().take(12).collect()
}

fn read_header_fields(bytes: &[u8]) -> (String, u16, u16, String, u64, u64) {
    if bytes.len() < BUNDLE_HEADER_BYTES {
        return ("invalid".to_string(), 0, 0, String::new(), 0, 0);
    }
    let magic = String::from_utf8_lossy(&bytes[0..4]).into_owned();
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    let flags = u16::from_le_bytes([bytes[6], bytes[7]]);
    let mut raw_digest = [0_u8; 32];
    raw_digest.copy_from_slice(&bytes[8..40]);
    let manifest_digest = Digest::from_bytes(raw_digest).to_hex();
    let mut len_raw = [0_u8; 8];
    len_raw.copy_from_slice(&bytes[40..48]);
    let manifest_len = u64::from_le_bytes(len_raw);
    let mut count_raw = [0_u8; 8];
    count_raw.copy_from_slice(&bytes[48..56]);
    let blob_count = u64::from_le_bytes(count_raw);
    (
        magic,
        version,
        flags,
        manifest_digest,
        manifest_len,
        blob_count,
    )
}

const SAMPLE_CSV: &str = "candidate,score\nalice,92\nbob,78\ncarol,85\n";

/// Interactive WASM session backing the 3-tab `verirun` playground.
#[wasm_bindgen]
pub struct DagSession {
    by_exec: BTreeMap<Digest, (TaskRecord, Vec<u8>)>,
    blobs: BTreeMap<Digest, Vec<u8>>,
    history: Vec<BuiltRun>,
    runs: u64,
}

impl Default for DagSession {
    fn default() -> Self {
        Self::new()
    }
}

#[wasm_bindgen]
impl DagSession {
    /// Create an empty virtual CAS + `by-exec` session.
    #[must_use]
    #[wasm_bindgen(constructor)]
    #[allow(
        clippy::missing_const_for_fn,
        reason = "wasm_bindgen accepts only non-const functions"
    )]
    pub fn new() -> Self {
        Self {
            by_exec: BTreeMap::new(),
            blobs: BTreeMap::new(),
            history: Vec::new(),
            runs: 0,
        }
    }

    /// Clear all cached `by-exec` entries and stored blobs.
    pub fn reset_cache(&mut self) {
        self.by_exec.clear();
        self.blobs.clear();
        self.history.clear();
        self.runs = 0;
    }

    /// Execute the 3-task evaluation DAG inside WASM, consulting the virtual
    /// `by-exec` cache and computing real domain-separated SHA-256 digests and
    /// an RFC 8785 manifest + `"VRB1"` bundle.
    ///
    /// `host_profile` ("laptop" vs "ci") proves host paths, TMPDIR, and worker
    /// counts are excluded from every `exec_digest` (`INV-MAN-1`).
    ///
    /// # Errors
    ///
    /// Never returns an unhandled JS exception; validation errors are returned in JSON.
    #[wasm_bindgen]
    pub fn run_pipeline(&mut self, raw_csv: &str, threshold: i32, host_profile: &str) -> String {
        let threshold = i64::from(threshold);
        let spec_json = build_spec_json(threshold);
        let parsed = match parse(spec_json.as_bytes()) {
            Ok(v) => v,
            Err(err) => {
                return format!(
                    "{{\"ok\":false,\"error\":\"{}\"}}",
                    escape_json(&err.to_string())
                );
            }
        };
        if let Err(err) = validate_run_spec(&parsed) {
            return format!(
                "{{\"ok\":false,\"error\":\"{}\"}}",
                escape_json(&err.to_string())
            );
        }

        let (prep_rec, score_rec, sum_rec) = self.execute_three_stage_dag(raw_csv, threshold);
        let manifest = Manifest::build(&WasmSha256Factory, vec![prep_rec, score_rec, sum_rec]);
        let manifest_bytes = match manifest.canonical_bytes() {
            Ok(b) => b,
            Err(err) => {
                return format!(
                    "{{\"ok\":false,\"error\":\"{}\"}}",
                    escape_json(&err.to_string())
                );
            }
        };
        let manifest_digest = hash_bytes(&WasmSha256Factory, DomainTag::Blob, &manifest_bytes);

        let mut bundle_blobs = BTreeMap::new();
        for (dig, _, _) in manifest_blob_references(&manifest) {
            if let Some(bytes) = self.blobs.get(&dig) {
                bundle_blobs.insert(dig, bytes.clone());
            }
        }
        let bundle_wire = encode_bundle(&manifest_digest, &manifest_bytes, &bundle_blobs);
        let host_desc = if host_profile == "ci" {
            "--jobs=8 cwd=/ci/runner-9 TMPDIR=/tmp/job-9482"
        } else {
            "--jobs=1 cwd=/Users/alice/eval TMPDIR=/var/folders/1x"
        };

        let dag_svg = render_dag_svg(&manifest.tasks);
        let merkle_svg = render_merkle_svg(&manifest.tasks, None);
        let tasks_json = format_tasks_json(&manifest.tasks, &self.blobs);
        self.runs += 1;
        let run_count = self.runs;
        let bundle_bytes_len = bundle_wire.len();
        let merkle_root_hex = manifest.merkle_root.to_hex();

        self.history.push(BuiltRun {
            manifest_digest,
            manifest,
            bundle_wire,
        });
        if self.history.len() > 2 {
            self.history.remove(0);
        }

        format!(
            "{{\"ok\":true,\"run_index\":{run_count},\"host_profile\":\"{}\",\"manifest\":\"{}\",\"merkle_root\":\"{merkle_root_hex}\",\"bundle_bytes\":{bundle_bytes_len},\"tasks\":{tasks_json},\"dag_svg\":\"{}\",\"merkle_svg\":\"{}\"}}",
            escape_json(host_desc),
            manifest_digest.to_hex(),
            escape_json(&dag_svg),
            escape_json(&merkle_svg),
        )
    }

    fn execute_three_stage_dag(
        &mut self,
        raw_csv: &str,
        threshold: i64,
    ) -> (TaskRecord, TaskRecord, TaskRecord) {
        let f = &WasmSha256Factory;
        let empty_digest = hash_bytes(f, DomainTag::Blob, b"");
        self.blobs.insert(empty_digest, Vec::new());

        let raw_bytes = raw_csv.as_bytes().to_vec();
        let raw_digest = hash_bytes(f, DomainTag::Blob, &raw_bytes);
        self.blobs.insert(raw_digest, raw_bytes);

        let fixed_env_digest = effective_env_digest(&[]);
        let threshold_str = threshold.to_string();
        let score_env_digest = effective_env_digest(&[("THRESHOLD", threshold_str.as_str())]);

        let prep_in = input_digest(f, "raw.csv", &raw_digest);
        let prep_exec = exec_digest(
            f,
            "sh",
            &[
                "-c".to_string(),
                "normalize raw.csv -> clean.csv".to_string(),
            ],
            &fixed_env_digest,
            &[("raw.csv".to_string(), prep_in)],
            &["clean.csv".to_string()],
        );
        let (prep_rec, clean_bytes, clean_digest) = self.exec_or_hit(
            "prepare_dataset",
            prep_exec,
            "clean.csv",
            empty_digest,
            || run_task_prepare(raw_csv),
        );

        let score_in = input_digest(f, "clean.csv", &clean_digest);
        let score_exec = exec_digest(
            f,
            "sh",
            &["-c".to_string(), "score clean.csv >= THRESHOLD".to_string()],
            &score_env_digest,
            &[("clean.csv".to_string(), score_in)],
            &["scores.json".to_string()],
        );
        let (score_rec, scores_bytes, scores_digest) = self.exec_or_hit(
            "score_candidates",
            score_exec,
            "scores.json",
            empty_digest,
            || run_task_score(&clean_bytes, threshold),
        );

        let sum_in = input_digest(f, "scores.json", &scores_digest);
        let sum_exec = exec_digest(
            f,
            "sh",
            &[
                "-c".to_string(),
                "summarize scores.json -> report.txt".to_string(),
            ],
            &fixed_env_digest,
            &[("scores.json".to_string(), sum_in)],
            &["report.txt".to_string()],
        );
        let (sum_rec, _, _) = self.exec_or_hit(
            "summarize_report",
            sum_exec,
            "report.txt",
            empty_digest,
            || run_task_summarize(&scores_bytes),
        );
        (prep_rec, score_rec, sum_rec)
    }

    fn exec_or_hit<F>(
        &mut self,
        task_id: &str,
        exec_digest_val: Digest,
        out_path: &str,
        empty_digest: Digest,
        compute: F,
    ) -> (TaskRecord, Vec<u8>, Digest)
    where
        F: FnOnce() -> Vec<u8>,
    {
        if let Some((cached_rec, cached_bytes)) = self.by_exec.get(&exec_digest_val) {
            let mut rec = cached_rec.clone();
            rec.status = TaskStatus::Cached;
            rec.task_id = task_id.to_string();
            let dig = rec.artifacts[0].digest;
            return (rec, cached_bytes.clone(), dig);
        }
        let bytes = compute();
        let dig = hash_bytes(&WasmSha256Factory, DomainTag::Blob, &bytes);
        self.blobs.insert(dig, bytes.clone());
        let rec = TaskRecord::new(
            task_id.to_string(),
            exec_digest_val,
            TaskStatus::Succeeded,
            Some(0),
            empty_digest,
            empty_digest,
            vec![ArtifactRecord {
                path: out_path.to_string(),
                digest: dig,
                bytes: bytes.len() as u64,
                executable: false,
            }],
        );
        self.by_exec
            .insert(exec_digest_val, (rec.clone(), bytes.clone()));
        (rec, bytes, dig)
    }

    /// Predict cache hits and invalidation reasons for the next run without
    /// mutating the virtual CAS, `by-exec` cache, or run history.
    #[must_use]
    #[wasm_bindgen]
    pub fn explain_next(&self, raw_csv: &str, threshold: i32) -> String {
        let f = &WasmSha256Factory;
        let threshold = i64::from(threshold);
        let raw_digest = hash_bytes(f, DomainTag::Blob, raw_csv.as_bytes());
        let fixed_env_digest = effective_env_digest(&[]);
        let threshold_str = threshold.to_string();
        let score_env_digest = effective_env_digest(&[("THRESHOLD", threshold_str.as_str())]);
        let has_history = !self.history.is_empty();

        let prep_in = input_digest(f, "raw.csv", &raw_digest);
        let prep_exec = exec_digest(
            f,
            "sh",
            &[
                "-c".to_string(),
                "normalize raw.csv -> clean.csv".to_string(),
            ],
            &fixed_env_digest,
            &[("raw.csv".to_string(), prep_in)],
            &["clean.csv".to_string()],
        );
        let prep_hit = self.by_exec.contains_key(&prep_exec);
        let (prep_disp, prep_reason) = if prep_hit {
            ("cached", "by_exec_hit")
        } else if !has_history {
            ("rebuild", "cold_cache")
        } else {
            ("rebuild", "spec_or_input_changed")
        };
        let clean_bytes = run_task_prepare(raw_csv);
        let clean_digest = hash_bytes(f, DomainTag::Blob, &clean_bytes);

        let score_in = input_digest(f, "clean.csv", &clean_digest);
        let score_exec = exec_digest(
            f,
            "sh",
            &["-c".to_string(), "score clean.csv >= THRESHOLD".to_string()],
            &score_env_digest,
            &[("clean.csv".to_string(), score_in)],
            &["scores.json".to_string()],
        );
        let score_hit = self.by_exec.contains_key(&score_exec);
        let (score_disp, score_reason) = if score_hit {
            ("cached", "by_exec_hit")
        } else if !has_history {
            ("rebuild", "cold_cache")
        } else if !prep_hit {
            ("rebuild", "upstream_changed")
        } else {
            ("rebuild", "spec_or_input_changed")
        };
        let scores_bytes = run_task_score(&clean_bytes, threshold);
        let scores_digest = hash_bytes(f, DomainTag::Blob, &scores_bytes);

        let sum_in = input_digest(f, "scores.json", &scores_digest);
        let sum_exec = exec_digest(
            f,
            "sh",
            &[
                "-c".to_string(),
                "summarize scores.json -> report.txt".to_string(),
            ],
            &fixed_env_digest,
            &[("scores.json".to_string(), sum_in)],
            &["report.txt".to_string()],
        );
        let sum_hit = self.by_exec.contains_key(&sum_exec);
        let (sum_disp, sum_reason) = if sum_hit {
            ("cached", "by_exec_hit")
        } else if !has_history {
            ("rebuild", "cold_cache")
        } else if !score_hit {
            ("rebuild", "upstream_changed")
        } else {
            ("rebuild", "spec_or_input_changed")
        };

        format!(
            "{{\"ok\":true,\"tasks\":[\
{{\"task_id\":\"prepare_dataset\",\"disposition\":\"{prep_disp}\",\"reason\":\"{prep_reason}\",\"exec_digest\":\"{}\"}},\
{{\"task_id\":\"score_candidates\",\"disposition\":\"{score_disp}\",\"reason\":\"{score_reason}\",\"exec_digest\":\"{}\"}},\
{{\"task_id\":\"summarize_report\",\"disposition\":\"{sum_disp}\",\"reason\":\"{sum_reason}\",\"exec_digest\":\"{}\"}}\
]}}",
            prep_exec.to_hex(),
            score_exec.to_hex(),
            sum_exec.to_hex(),
        )
    }

    /// Compare the last two runs recorded in this session using `diff_task_details`.
    #[must_use]
    #[wasm_bindgen]
    pub fn diff_last_two(&self, ignore_cache_status: bool) -> String {
        if self.history.len() < 2 {
            return "{\"ok\":false,\"error\":\"Run the pipeline at least twice to diff the previous and latest manifests.\"}".to_string();
        }
        let prev = &self.history[self.history.len() - 2];
        let curr = &self.history[self.history.len() - 1];
        let details = diff_task_details(
            &prev.manifest,
            &curr.manifest,
            DiffOptions {
                ignore_cache_status,
            },
        );
        let diff_json =
            encode_diff_details_json(&prev.manifest_digest, &curr.manifest_digest, &details);
        format!("{{\"ok\":true,\"diff\":{diff_json}}}")
    }

    /// Return the raw binary `"VRB1"` bundle bytes for browser `.vrb` download.
    #[must_use]
    #[wasm_bindgen]
    pub fn latest_vrb1_bytes(&self) -> Vec<u8> {
        self.history
            .last()
            .map_or_else(Vec::new, |run| run.bundle_wire.clone())
    }

    /// Mutate the latest `"VRB1"` bundle with one of 5 tamper classes and verify it
    /// with real `verirun_core::bundle::verify_bundle_bytes`.
    #[must_use]
    #[wasm_bindgen]
    pub fn inspect_vrb1_attack(&mut self, attack: &str) -> String {
        // The empty-history fallback builds its bundle from a sample run.
        // That run is a means to a bundle, not a reader run, so it leaves
        // neither a history entry nor a run count behind.
        let (mut wire, manifest) = if self.history.is_empty() {
            let runs_before = self.runs;
            let _ = self.run_pipeline(SAMPLE_CSV, 80, "laptop");
            self.runs = runs_before;
            let Some(fallback) = self.history.pop() else {
                return "{\"ok\":false,\"error\":\"Run the DAG first to materialize a VRB1 bundle.\"}"
                    .to_string();
            };
            (fallback.bundle_wire, fallback.manifest)
        } else {
            let Some(latest) = self.history.last() else {
                return "{\"ok\":false,\"error\":\"Run the DAG first to materialize a VRB1 bundle.\"}"
                    .to_string();
            };
            (latest.bundle_wire.clone(), latest.manifest.clone())
        };
        let mut tamper_leaf = None;
        match attack {
            "flip_artifact" => {
                if let Some(offset) = find_last_nonzero_blob_payload_offset(&wire) {
                    wire[offset] ^= 0x01;
                }
                tamper_leaf = manifest.tasks.len().checked_sub(1);
            }
            "corrupt_flags" => {
                if wire.len() >= 8 {
                    wire[6] = 0x2A;
                }
            }
            "truncate" => {
                if wire.len() > BUNDLE_HEADER_BYTES + 4 {
                    wire.truncate(wire.len() - 7);
                }
            }
            "trailing" => {
                wire.extend_from_slice(b"EXTRA");
            }
            "corrupt_manifest" if wire.len() > BUNDLE_HEADER_BYTES => {
                wire[BUNDLE_HEADER_BYTES] ^= 0x01;
            }
            _ => {}
        }

        let (magic, version, flags, hdr_digest, manifest_len, blob_count) =
            read_header_fields(&wire);
        let merkle_svg = render_merkle_svg(&manifest.tasks, tamper_leaf);
        let mut hex_preview = String::with_capacity(BUNDLE_HEADER_BYTES * 3);
        for (i, byte) in wire.iter().take(BUNDLE_HEADER_BYTES).enumerate() {
            if i > 0 {
                hex_preview.push(' ');
            }
            let _ = write!(hex_preview, "{byte:02x}");
        }

        match verify_bundle_bytes(&wire, &WasmSha256Factory) {
            Ok(verified) => format!(
                "{{\"ok\":true,\"verified\":true,\"exit_code\":0,\"kind\":\"verified\",\"verdict\":\"VERIFIED offline (exit 0, {} blobs, {} bytes)\",\"magic\":\"{}\",\"version\":{version},\"flags\":{flags},\"manifest\":\"{}\",\"manifest_len\":{manifest_len},\"blob_count\":{blob_count},\"merkle_root\":\"{}\",\"wire_bytes\":{},\"header_hex\":\"{hex_preview}\",\"svg\":\"{}\"}}",
                verified.blobs.len(),
                wire.len(),
                escape_json(&magic),
                escape_json(&hdr_digest),
                verified.manifest.merkle_root.to_hex(),
                wire.len(),
                escape_json(&merkle_svg),
            ),
            Err(err) => format!(
                "{{\"ok\":true,\"verified\":false,\"exit_code\":2,\"kind\":\"{}\",\"verdict\":\"CONVICTED ({}, exit 2): {}\",\"magic\":\"{}\",\"version\":{version},\"flags\":{flags},\"manifest\":\"{}\",\"manifest_len\":{manifest_len},\"blob_count\":{blob_count},\"merkle_root\":\"{}\",\"wire_bytes\":{},\"header_hex\":\"{hex_preview}\",\"svg\":\"{}\"}}",
                escape_json(err.kind()),
                escape_json(err.kind()),
                escape_json(&err.to_string()),
                escape_json(&magic),
                escape_json(&hdr_digest),
                manifest.merkle_root.to_hex(),
                wire.len(),
                escape_json(&merkle_svg),
            ),
        }
    }
}

fn format_tasks_json(tasks: &[TaskRecord], blobs: &BTreeMap<Digest, Vec<u8>>) -> String {
    let mut out = String::from("[");
    for (idx, rec) in tasks.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let art = rec.artifacts.first();
        let preview = art
            .and_then(|a| blobs.get(&a.digest))
            .map_or_default(|b| String::from_utf8_lossy(b).into_owned());
        let _ = write!(
            out,
            "{{\"task_id\":\"{}\",\"status\":\"{}\",\"exec_digest\":\"{}\",\"artifact_path\":\"{}\",\"artifact_digest\":\"{}\",\"artifact_bytes\":{},\"preview\":\"{}\"}}",
            escape_json(&rec.task_id),
            rec.status.as_str(),
            rec.exec_digest.to_hex(),
            escape_json(art.map_or("", |a| a.path.as_str())),
            art.map_or_else(String::new, |a| a.digest.to_hex()),
            art.map_or(0, |a| a.bytes),
            escape_json(&preview),
        );
    }
    out.push(']');
    out
}

/// Client-side offline `.vrb` drag-and-drop verifier executed strictly in browser
/// WASM with zero network upload (`INV-BND-1..4`).
#[must_use]
#[wasm_bindgen]
pub fn verify_vrb1_bytes(bytes: &[u8]) -> String {
    let (magic, version, flags, hdr_digest, manifest_len, blob_count) = read_header_fields(bytes);
    match verify_bundle_bytes(bytes, &WasmSha256Factory) {
        Ok(verified) => {
            let tasks_json = format_tasks_json(&verified.manifest.tasks, &verified.blobs);
            let svg = render_merkle_svg(&verified.manifest.tasks, None);
            format!(
                "{{\"ok\":true,\"verified\":true,\"exit_code\":0,\"kind\":\"verified\",\"verdict\":\"VERIFIED offline: {} ({} task(s), {} blobs, {} bytes)\",\"magic\":\"{}\",\"version\":{version},\"flags\":{flags},\"manifest\":\"{}\",\"manifest_len\":{manifest_len},\"blob_count\":{},\"merkle_root\":\"{}\",\"wire_bytes\":{},\"tasks\":{tasks_json},\"svg\":\"{}\"}}",
                short_hex(&verified.manifest_digest),
                verified.manifest.tasks.len(),
                verified.blobs.len(),
                bytes.len(),
                escape_json(&magic),
                verified.manifest_digest.to_hex(),
                verified.blobs.len(),
                verified.manifest.merkle_root.to_hex(),
                bytes.len(),
                escape_json(&svg),
            )
        }
        Err(err) => format!(
            "{{\"ok\":true,\"verified\":false,\"exit_code\":2,\"kind\":\"{}\",\"verdict\":\"CONVICTED ({}, exit 2): {}\",\"magic\":\"{}\",\"version\":{version},\"flags\":{flags},\"manifest\":\"{}\",\"manifest_len\":{manifest_len},\"blob_count\":{blob_count},\"merkle_root\":\"\",\"wire_bytes\":{},\"tasks\":[],\"svg\":\"\"}}",
            escape_json(err.kind()),
            escape_json(err.kind()),
            escape_json(&err.to_string()),
            escape_json(&magic),
            escape_json(&hdr_digest),
            bytes.len(),
        ),
    }
}

struct WireBlobEntry {
    digest: Digest,
    record_start: usize,
    payload_start: usize,
    payload_end: usize,
    payload_len: u64,
}

fn format_header_hex(bytes: &[u8]) -> String {
    let mut hex_preview = String::with_capacity(BUNDLE_HEADER_BYTES * 3);
    for (i, byte) in bytes.iter().take(BUNDLE_HEADER_BYTES).enumerate() {
        if i > 0 {
            hex_preview.push(' ');
        }
        let _ = write!(hex_preview, "{byte:02x}");
    }
    hex_preview
}

fn scan_wire_blobs(wire: &[u8], manifest_len: u64, blob_count: u64) -> Vec<WireBlobEntry> {
    let Ok(manifest_bytes) = usize::try_from(manifest_len) else {
        return Vec::new();
    };
    let Some(mut pos) = BUNDLE_HEADER_BYTES.checked_add(manifest_bytes) else {
        return Vec::new();
    };
    let mut entries = Vec::new();
    for _ in 0..blob_count {
        let Some(dig_end) = pos.checked_add(32) else {
            break;
        };
        let Some(dig_slice) = wire.get(pos..dig_end) else {
            break;
        };
        let mut raw_dig = [0_u8; 32];
        raw_dig.copy_from_slice(dig_slice);
        let digest = Digest::from_bytes(raw_dig);

        let Some(payload_start) = dig_end.checked_add(8) else {
            break;
        };
        let Some(len_slice) = wire.get(dig_end..payload_start) else {
            break;
        };
        let mut raw_len = [0_u8; 8];
        raw_len.copy_from_slice(len_slice);
        let payload_len = u64::from_le_bytes(raw_len);
        let Ok(len_usize) = usize::try_from(payload_len) else {
            break;
        };
        let Some(payload_end) = payload_start.checked_add(len_usize) else {
            break;
        };
        if payload_end > wire.len() {
            break;
        }
        entries.push(WireBlobEntry {
            digest,
            record_start: pos,
            payload_start,
            payload_end,
            payload_len,
        });
        pos = payload_end;
    }
    entries
}

fn best_effort_manifest(wire: &[u8], manifest_len: u64) -> Option<(Manifest, String)> {
    let len = usize::try_from(manifest_len).ok()?;
    let end = BUNDLE_HEADER_BYTES.checked_add(len)?;
    let slice = wire.get(BUNDLE_HEADER_BYTES..end)?;
    let val = parse(slice).ok()?;
    let manifest = Manifest::from_value(&val).ok()?;
    let text = String::from_utf8(slice.to_vec()).ok()?;
    Some((manifest, text))
}

fn build_blob_labels(manifest: Option<&Manifest>) -> BTreeMap<Digest, Vec<String>> {
    let mut map: BTreeMap<Digest, Vec<String>> = BTreeMap::new();
    let Some(m) = manifest else {
        return map;
    };
    for rec in &m.tasks {
        for art in &rec.artifacts {
            map.entry(art.digest)
                .or_default()
                .push(format!("{}:{}", rec.task_id, art.path));
        }
        map.entry(rec.stdout_digest)
            .or_default()
            .push(format!("{}:stdout", rec.task_id));
        map.entry(rec.stderr_digest)
            .or_default()
            .push(format!("{}:stderr", rec.task_id));
    }
    map
}

fn format_sections_json(
    manifest_len: u64,
    wire_len: usize,
    entries: &[WireBlobEntry],
    labels: &BTreeMap<Digest, Vec<String>>,
) -> String {
    let mut out = String::from("[");
    let hdr_end = BUNDLE_HEADER_BYTES.min(wire_len);
    let _ = write!(
        out,
        "{{\"kind\":\"header\",\"label\":\"VRB1 Header (56 bytes)\",\"start\":0,\"end\":{hdr_end},\"payload_start\":0}}"
    );
    if wire_len > BUNDLE_HEADER_BYTES {
        let m_end = usize::try_from(manifest_len)
            .ok()
            .and_then(|l| BUNDLE_HEADER_BYTES.checked_add(l))
            .unwrap_or(wire_len)
            .min(wire_len);
        let _ = write!(
            out,
            ",{{\"kind\":\"manifest\",\"label\":\"Canonical RFC 8785 Manifest\",\"start\":{BUNDLE_HEADER_BYTES},\"end\":{m_end},\"payload_start\":{BUNDLE_HEADER_BYTES}}}"
        );
    }
    for entry in entries {
        let label = labels.get(&entry.digest).map_or_else(
            || "blob".to_string(),
            |names| {
                if names.len() > 2 {
                    format!("{} (+{} more)", names[0], names.len() - 1)
                } else {
                    names.join(", ")
                }
            },
        );
        let _ = write!(
            out,
            ",{{\"kind\":\"blob\",\"digest\":\"{}\",\"label\":\"{}\",\"start\":{},\"end\":{},\"payload_start\":{},\"payload_len\":{}}}",
            entry.digest.to_hex(),
            escape_json(&label),
            entry.record_start,
            entry.payload_end,
            entry.payload_start,
            entry.payload_len,
        );
    }
    out.push(']');
    out
}

fn format_rich_tasks_json(
    tasks: &[TaskRecord],
    blobs: &BTreeMap<Digest, Vec<u8>>,
    payload_offsets: &BTreeMap<Digest, usize>,
) -> String {
    const MAX_PREVIEW_BYTES: usize = 16_384;
    let mut out = String::from("[");
    for (idx, rec) in tasks.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let mut arts_json = String::from("[");
        for (a_idx, art) in rec.artifacts.iter().enumerate() {
            if a_idx > 0 {
                arts_json.push(',');
            }
            let content = blobs.get(&art.digest).map_or_else(String::new, |b| {
                let slice = if b.len() > MAX_PREVIEW_BYTES {
                    &b[..MAX_PREVIEW_BYTES]
                } else {
                    b
                };
                String::from_utf8_lossy(slice).into_owned()
            });
            let truncated = blobs
                .get(&art.digest)
                .is_some_and(|b| b.len() > MAX_PREVIEW_BYTES);
            let offset_str = payload_offsets
                .get(&art.digest)
                .map_or_else(|| "null".to_string(), ToString::to_string);
            let _ = write!(
                arts_json,
                "{{\"path\":\"{}\",\"digest\":\"{}\",\"bytes\":{},\"executable\":{},\"payload_offset\":{offset_str},\"truncated\":{truncated},\"content\":\"{}\"}}",
                escape_json(&art.path),
                art.digest.to_hex(),
                art.bytes,
                art.executable,
                escape_json(&content),
            );
        }
        arts_json.push(']');
        let exit_str = rec
            .exit_code
            .map_or_else(|| "null".to_string(), |code| code.to_string());
        let _ = write!(
            out,
            "{{\"task_id\":\"{}\",\"status\":\"{}\",\"exit_code\":{exit_str},\"exec_digest\":\"{}\",\"stdout_digest\":\"{}\",\"stderr_digest\":\"{}\",\"artifacts\":{arts_json}}}",
            escape_json(&rec.task_id),
            rec.status.as_str(),
            rec.exec_digest.to_hex(),
            rec.stdout_digest.to_hex(),
            rec.stderr_digest.to_hex(),
        );
    }
    out.push(']');
    out
}

fn convicted_leaf_for_error(
    err: &BundleError,
    manifest: Option<&Manifest>,
) -> (Option<usize>, bool) {
    let Some(m) = manifest else {
        return (None, true);
    };
    match err {
        BundleError::Verify {
            source:
                VerifyError::BlobMismatch { task_id, .. }
                | VerifyError::BlobMissing { task_id, .. }
                | VerifyError::ArtifactSizeMismatch { task_id, .. },
        } => {
            let idx = m.tasks.iter().position(|t| t.task_id == *task_id);
            if idx.is_some() {
                (idx, false)
            } else {
                (None, true)
            }
        }
        _ => (None, true),
    }
}

fn find_preferred_artifact_payload_offset(wire: &[u8]) -> Option<usize> {
    let (_magic, _version, _flags, _digest, manifest_len, blob_count) = read_header_fields(wire);
    let entries = scan_wire_blobs(wire, manifest_len, blob_count);
    if let Some((manifest, _)) = best_effort_manifest(wire, manifest_len) {
        let mut artifact_digests = BTreeSet::new();
        for rec in &manifest.tasks {
            for art in &rec.artifacts {
                if art.bytes > 0 {
                    artifact_digests.insert(art.digest);
                }
            }
        }
        // Prefer the last non-empty declared artifact blob so the Merkle conviction
        // visibly highlights the final task leaf -> parent -> root chain.
        if let Some(entry) = entries
            .iter()
            .rev()
            .find(|e| e.payload_len > 0 && artifact_digests.contains(&e.digest))
        {
            return Some(entry.payload_start);
        }
    }
    find_last_nonzero_blob_payload_offset(wire)
}

fn render_convicted_wire_svg(kind: &str, detail: &str) -> String {
    let short_detail = if detail.chars().count() > 105 {
        let mut s: String = detail.chars().take(102).collect();
        s.push_str("...");
        s
    } else {
        detail.to_string()
    };
    let kind_xml = escape_xml(kind);
    let detail_xml = escape_xml(&short_detail);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 128\" role=\"img\" aria-label=\"Bundle verification failed\">\
<rect width=\"880\" height=\"128\" rx=\"10\" fill=\"#180d11\" stroke=\"#f87171\" stroke-width=\"1.6\"/>\
<rect x=\"24\" y=\"22\" width=\"832\" height=\"84\" rx=\"8\" fill=\"#2a1117\" stroke=\"#f87171\" stroke-width=\"1.4\"/>\
<text x=\"440\" y=\"52\" text-anchor=\"middle\" fill=\"#fecaca\" font-family=\"ui-sans-serif,sans-serif\" font-size=\"13\" font-weight=\"800\">CONVICTED AT WIRE / MANIFEST BOUNDARY (EXIT 2): {kind_xml}</text>\
<text x=\"440\" y=\"76\" text-anchor=\"middle\" fill=\"#f87171\" font-family=\"ui-monospace,Menlo,monospace\" font-size=\"11\">{detail_xml}</text>\
<text x=\"440\" y=\"96\" text-anchor=\"middle\" fill=\"#fca5a5\" font-family=\"ui-sans-serif,sans-serif\" font-size=\"10\">Verification failed closed before trusting any task record or artifact payload.</text>\
</svg>\n"
    )
}

fn format_bundle_report(
    wire: &[u8],
    attack: &str,
    mutated_offset: Option<usize>,
    original_byte: Option<u8>,
    mutated_byte: Option<u8>,
) -> String {
    let (magic, version, flags, hdr_digest, manifest_len, blob_count) = read_header_fields(wire);
    let entries = scan_wire_blobs(wire, manifest_len, blob_count);
    let mut payload_offsets = BTreeMap::new();
    for entry in &entries {
        payload_offsets.insert(entry.digest, entry.payload_start);
    }
    let hex_preview = format_header_hex(wire);
    let mutated_off_json = mutated_offset.map_or_else(|| "null".to_string(), |v| v.to_string());
    let orig_byte_json = original_byte.map_or_else(|| "null".to_string(), |v| v.to_string());
    let mut_byte_json = mutated_byte.map_or_else(|| "null".to_string(), |v| v.to_string());

    match verify_bundle_bytes(wire, &WasmSha256Factory) {
        Ok(verified) => {
            let labels = build_blob_labels(Some(&verified.manifest));
            let sections_json = format_sections_json(manifest_len, wire.len(), &entries, &labels);
            let tasks_json =
                format_rich_tasks_json(&verified.manifest.tasks, &verified.blobs, &payload_offsets);
            let manifest_json = String::from_utf8(verified.manifest_bytes).unwrap_or_default();
            let svg = render_merkle_svg_state(&verified.manifest.tasks, None, false);
            format!(
                "{{\"ok\":true,\"verified\":true,\"exit_code\":0,\"kind\":\"verified\",\"attack\":\"{}\",\"mutated_offset\":{mutated_off_json},\"original_byte\":{orig_byte_json},\"mutated_byte\":{mut_byte_json},\"verdict\":\"VERIFIED offline: {} ({} task(s), {} blobs, {} bytes)\",\"magic\":\"{}\",\"version\":{version},\"flags\":{flags},\"manifest\":\"{}\",\"manifest_len\":{manifest_len},\"blob_count\":{},\"merkle_root\":\"{}\",\"wire_bytes\":{},\"header_hex\":\"{hex_preview}\",\"manifest_json\":\"{}\",\"sections\":{sections_json},\"tasks\":{tasks_json},\"svg\":\"{}\"}}",
                escape_json(attack),
                short_hex(&verified.manifest_digest),
                verified.manifest.tasks.len(),
                verified.blobs.len(),
                wire.len(),
                escape_json(&magic),
                verified.manifest_digest.to_hex(),
                verified.blobs.len(),
                verified.manifest.merkle_root.to_hex(),
                wire.len(),
                escape_json(&manifest_json),
                escape_json(&svg),
            )
        }
        Err(err) => {
            let fallback = best_effort_manifest(wire, manifest_len);
            let fallback_ref = fallback.as_ref().map(|(m, _)| m);
            let labels = build_blob_labels(fallback_ref);
            let sections_json = format_sections_json(manifest_len, wire.len(), &entries, &labels);
            let (svg, merkle_root_hex, manifest_json, tasks_json) =
                if let Some((m, m_text)) = fallback {
                    let (tamper_leaf, tamper_all) = convicted_leaf_for_error(&err, Some(&m));
                    let s = render_merkle_svg_state(&m.tasks, tamper_leaf, tamper_all);
                    let empty_blobs = BTreeMap::new();
                    let t_json = format_rich_tasks_json(&m.tasks, &empty_blobs, &payload_offsets);
                    (s, m.merkle_root.to_hex(), m_text, t_json)
                } else {
                    (
                        render_convicted_wire_svg(err.kind(), &err.to_string()),
                        String::new(),
                        String::new(),
                        "[]".to_string(),
                    )
                };
            format!(
                "{{\"ok\":true,\"verified\":false,\"exit_code\":2,\"kind\":\"{}\",\"attack\":\"{}\",\"mutated_offset\":{mutated_off_json},\"original_byte\":{orig_byte_json},\"mutated_byte\":{mut_byte_json},\"verdict\":\"CONVICTED ({}, exit 2): {}\",\"magic\":\"{}\",\"version\":{version},\"flags\":{flags},\"manifest\":\"{}\",\"manifest_len\":{manifest_len},\"blob_count\":{blob_count},\"merkle_root\":\"{merkle_root_hex}\",\"wire_bytes\":{},\"header_hex\":\"{hex_preview}\",\"manifest_json\":\"{}\",\"sections\":{sections_json},\"tasks\":{tasks_json},\"svg\":\"{}\"}}",
                escape_json(err.kind()),
                escape_json(attack),
                escape_json(err.kind()),
                escape_json(&err.to_string()),
                escape_json(&magic),
                escape_json(&hdr_digest),
                wire.len(),
                escape_json(&manifest_json),
                escape_json(&svg),
            )
        }
    }
}

/// Inspect and verify a `"VRB1"` bundle in full detail.
///
/// Exposes wire byte sections, canonical manifest JSON, every task artifact with
/// UTF-8 preview content, and clean/convicted Merkle tree SVG output.
#[must_use]
#[wasm_bindgen]
pub fn inspect_vrb1_bundle(bytes: &[u8]) -> String {
    format_bundle_report(bytes, "clean", None, None, None)
}

/// Apply a wire mutation to a `"VRB1"` bundle and verify it offline.
///
/// Supported attacks: `clean`, `flip_artifact`, `flip_manifest`,
/// `corrupt_flags`, `truncate`, `trailing`, or `flip_offset`. Returns the
/// same JSON inspection payload with Merkle conviction path highlighting.
#[must_use]
#[wasm_bindgen]
pub fn tamper_vrb1_bundle(bytes: &[u8], attack: &str, byte_offset: i32) -> String {
    let mut wire = bytes.to_vec();
    let mut mutated_offset: Option<usize> = None;
    let mut original_byte: Option<u8> = None;
    let mut mutated_byte: Option<u8> = None;

    match attack {
        "flip_artifact" => {
            if let Some(off) = find_preferred_artifact_payload_offset(&wire) {
                original_byte = Some(wire[off]);
                wire[off] ^= 0x01;
                mutated_byte = Some(wire[off]);
                mutated_offset = Some(off);
            }
        }
        "flip_manifest" if wire.len() > BUNDLE_HEADER_BYTES => {
            let off = BUNDLE_HEADER_BYTES;
            original_byte = Some(wire[off]);
            wire[off] ^= 0x01;
            mutated_byte = Some(wire[off]);
            mutated_offset = Some(off);
        }
        "corrupt_flags" if wire.len() >= 8 => {
            let off = 6;
            original_byte = Some(wire[off]);
            wire[off] = 0x2A;
            mutated_byte = Some(wire[off]);
            mutated_offset = Some(off);
        }
        "truncate" if wire.len() > BUNDLE_HEADER_BYTES + 4 => {
            let new_len = wire.len() - 7;
            mutated_offset = Some(new_len);
            wire.truncate(new_len);
        }
        "trailing" => {
            mutated_offset = Some(wire.len());
            wire.extend_from_slice(b"EXTRA");
        }
        "flip_offset" => {
            if let Ok(off) = usize::try_from(byte_offset)
                && off < wire.len()
            {
                original_byte = Some(wire[off]);
                wire[off] ^= 0x01;
                mutated_byte = Some(wire[off]);
                mutated_offset = Some(off);
            }
        }
        _ => {}
    }

    format_bundle_report(&wire, attack, mutated_offset, original_byte, mutated_byte)
}

fn find_last_nonzero_blob_payload_offset(wire: &[u8]) -> Option<usize> {
    let (_magic, _version, _flags, _digest, manifest_len, blob_count) = read_header_fields(wire);
    let manifest_bytes = usize::try_from(manifest_len).ok()?;
    let mut pos = BUNDLE_HEADER_BYTES.checked_add(manifest_bytes)?;
    let mut last_payload: Option<usize> = None;
    for _ in 0..blob_count {
        let len_start = pos.checked_add(32)?;
        let payload_start = len_start.checked_add(8)?;
        let len_slice = wire.get(len_start..payload_start)?;
        let mut raw_len = [0_u8; 8];
        raw_len.copy_from_slice(len_slice);
        let blob_len = usize::try_from(u64::from_le_bytes(raw_len)).ok()?;
        let next_pos = payload_start.checked_add(blob_len)?;
        if next_pos > wire.len() {
            return None;
        }
        if blob_len > 0 {
            last_payload = Some(payload_start);
        }
        pos = next_pos;
    }
    last_payload
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_json_handles_jcs_equivalence_and_rejects_bad_inputs() {
        let same = inspect_canonical_json(
            "{\"b\":[true,0.0,null],\"a\":42}",
            "{\"a\":42,\"b\":[true,-0.0,null]}",
        );
        assert!(same.contains("\"equivalent\":true"));
        assert!(same.contains("\"canonical_a\":\"{\\\"a\\\":42,\\\"b\\\":[true,0,null]}\""));
        assert!(same.contains("\"canonical_b\":\"{\\\"a\\\":42,\\\"b\\\":[true,0,null]}\""));

        let bad = inspect_canonical_json("{\"a\":1,\"a\":2}", "{\"a\":9007199254740992}");
        assert!(bad.contains("\"ok_a\":false"));
        assert!(bad.contains("\"ok_b\":false"));
        assert!(bad.contains("\"equivalent\":false"));
    }

    #[test]
    fn hostile_specs_are_rejected_with_exit_3() {
        for preset in ["cycle", "duplicate_output", "reserved_env", "path_escape"] {
            let json = hostile_spec_preset(preset);
            let res = validate_spec_json(&json);
            assert!(
                res.contains("\"exit_code\":3"),
                "preset {preset} failed to reject: {res}"
            );
        }
        let ok = validate_spec_json(&hostile_spec_preset("valid"));
        assert!(ok.contains("\"exit_code\":0"));
    }

    #[test]
    fn dag_session_caches_diffs_and_verifies_vrb1_attacks_and_drop() {
        let mut session = DagSession::new();
        let cold = session.run_pipeline(SAMPLE_CSV, 80, "laptop");
        assert!(cold.contains("\"ok\":true"));
        assert!(cold.contains("\"status\":\"succeeded\""));

        // Different host profile with same threshold hits verified cache and yields same manifest if ignoring cache status.
        let warm = session.run_pipeline(SAMPLE_CSV, 80, "ci");
        assert!(warm.contains("\"status\":\"cached\""));

        let diff_raw = session.diff_last_two(false);
        assert!(diff_raw.contains("\"equivalent\":false"));
        let diff_ign = session.diff_last_two(true);
        assert!(diff_ign.contains("\"equivalent\":true"));

        // Changing threshold invalidates score_candidates + summarize_report while keeping prepare_dataset cached.
        let thresh90 = session.run_pipeline(SAMPLE_CSV, 90, "ci");
        assert!(thresh90.contains("\"status\":\"cached\""));
        assert!(thresh90.contains("\"status\":\"succeeded\""));
        let diff_thresh = session.diff_last_two(false);
        assert!(diff_thresh.contains("\"exec_changed\":true"));

        // VRB1 clean + 5 attack classes + offline verify_vrb1_bytes drop verifier.
        let clean = session.inspect_vrb1_attack("clean");
        assert!(clean.contains("\"verified\":true"));
        for (attack, expected_kind) in [
            ("flip_artifact", "blob_mismatch"),
            ("corrupt_flags", "bundle_nonzero_flags"),
            ("truncate", "bundle_truncated"),
            ("trailing", "bundle_trailing_bytes"),
            ("corrupt_manifest", "manifest_digest_mismatch"),
        ] {
            let res = session.inspect_vrb1_attack(attack);
            assert!(
                res.contains("\"exit_code\":2") && res.contains(expected_kind),
                "attack {attack} got unexpected result: {res}"
            );
        }

        let raw_vrb = session.latest_vrb1_bytes();
        let drop_ok = verify_vrb1_bytes(&raw_vrb);
        assert!(drop_ok.contains("\"verified\":true"));

        let broken_offset =
            find_last_nonzero_blob_payload_offset(&raw_vrb).expect("nonempty blob payload");
        let mut broken_vrb = raw_vrb;
        broken_vrb[broken_offset] ^= 0x01;
        let drop_bad = verify_vrb1_bytes(&broken_vrb);
        assert!(drop_bad.contains("\"exit_code\":2"));
        assert!(drop_bad.contains("\"blob_mismatch\""));

        // Fresh default preset (threshold=80) also hits blob_mismatch on flip_artifact.
        let mut fresh = DagSession::new();
        let flip_default = fresh.inspect_vrb1_attack("flip_artifact");
        assert!(
            flip_default.contains("\"blob_mismatch\""),
            "default flip_artifact must hit blob_mismatch: {flip_default}"
        );
    }

    #[test]
    fn run_index_counts_every_run_past_the_history_cap() {
        let mut session = DagSession::new();
        let mut fourth = String::new();
        for _ in 0..4 {
            fourth = session.run_pipeline(SAMPLE_CSV, 80, "laptop");
        }
        assert!(
            fourth.contains("\"run_index\":4"),
            "the fourth run must report run_index 4, got: {fourth}"
        );
        session.reset_cache();
        let restarted = session.run_pipeline(SAMPLE_CSV, 80, "laptop");
        assert!(
            restarted.contains("\"run_index\":1"),
            "the count must restart at the cache reset, got: {restarted}"
        );
    }

    #[test]
    fn attack_fallback_leaves_no_history_or_count() {
        let mut session = DagSession::new();
        let clean = session.inspect_vrb1_attack("clean");
        assert!(clean.contains("\"verified\":true"));
        let first = session.run_pipeline(SAMPLE_CSV, 80, "laptop");
        assert!(
            first.contains("\"run_index\":1"),
            "the first reader run must report run_index 1, got: {first}"
        );
        let diff = session.diff_last_two(false);
        assert!(
            diff.contains("at least twice"),
            "one reader run leaves nothing to diff against, got: {diff}"
        );
    }

    #[test]
    fn inspect_and_tamper_vrb1_bundle_report_sections_and_convict_every_class() {
        let mut session = DagSession::new();
        let _ = session.run_pipeline(SAMPLE_CSV, 80, "laptop");
        let raw_vrb = session.latest_vrb1_bytes();

        let clean = inspect_vrb1_bundle(&raw_vrb);
        assert!(clean.contains("\"verified\":true"), "{clean}");
        assert!(clean.contains("\"exit_code\":0"), "{clean}");
        assert!(clean.contains("\"kind\":\"header\""), "{clean}");
        assert!(clean.contains("\"kind\":\"manifest\""), "{clean}");
        assert!(clean.contains("\"kind\":\"blob\""), "{clean}");
        assert!(clean.contains("\"clean.csv\""), "{clean}");
        assert!(clean.contains("\"scores.json\""), "{clean}");
        assert!(clean.contains("\"report.txt\""), "{clean}");
        assert!(clean.contains("\"manifest_json\":"), "{clean}");

        for (attack, expected_kind) in [
            ("flip_artifact", "blob_mismatch"),
            ("flip_manifest", "manifest_digest_mismatch"),
            ("corrupt_flags", "bundle_nonzero_flags"),
            ("truncate", "bundle_truncated"),
            ("trailing", "bundle_trailing_bytes"),
        ] {
            let res = tamper_vrb1_bundle(&raw_vrb, attack, -1);
            assert!(
                res.contains("\"verified\":false")
                    && res.contains("\"exit_code\":2")
                    && res.contains(expected_kind),
                "attack {attack} unexpected: {res}"
            );
            assert!(
                res.contains("#f87171"),
                "attack {attack} should highlight red in Merkle SVG: {res}"
            );
        }

        // Arbitrary byte-offset flip inside manifest payload convicts with exit 2.
        let flip_off = tamper_vrb1_bundle(&raw_vrb, "flip_offset", 56);
        assert!(flip_off.contains("\"mutated_offset\":56"), "{flip_off}");
        assert!(flip_off.contains("\"exit_code\":2"), "{flip_off}");
        assert!(
            flip_off.contains("\"manifest_digest_mismatch\""),
            "{flip_off}"
        );

        // Arbitrary byte-offset flip on a real artifact payload byte convicts with blob_mismatch.
        let art_off = i32::try_from(
            find_preferred_artifact_payload_offset(&raw_vrb).expect("artifact payload offset"),
        )
        .expect("offset fits i32");
        let flip_art_off = tamper_vrb1_bundle(&raw_vrb, "flip_offset", art_off);
        assert!(
            flip_art_off.contains("\"exit_code\":2") && flip_art_off.contains("\"blob_mismatch\""),
            "{flip_art_off}"
        );
        assert!(flip_art_off.contains("#f87171"), "{flip_art_off}");
    }

    #[test]
    fn explain_next_predicts_cold_warm_and_cascading_invalidation() {
        let mut session = DagSession::new();

        let cold_plan = session.explain_next(SAMPLE_CSV, 80);
        assert!(cold_plan.contains("\"ok\":true"), "{cold_plan}");
        assert_eq!(
            cold_plan.matches("\"reason\":\"cold_cache\"").count(),
            3,
            "{cold_plan}"
        );
        assert!(session.history.is_empty(), "explain_next must not mutate");

        let _ = session.run_pipeline(SAMPLE_CSV, 80, "laptop");
        let warm_plan = session.explain_next(SAMPLE_CSV, 80);
        assert_eq!(
            warm_plan.matches("\"reason\":\"by_exec_hit\"").count(),
            3,
            "{warm_plan}"
        );

        let thresh_plan = session.explain_next(SAMPLE_CSV, 90);
        assert!(
            thresh_plan.contains(
                "{\"task_id\":\"prepare_dataset\",\"disposition\":\"cached\",\"reason\":\"by_exec_hit\""
            ),
            "{thresh_plan}"
        );
        assert!(
            thresh_plan.contains(
                "{\"task_id\":\"score_candidates\",\"disposition\":\"rebuild\",\"reason\":\"spec_or_input_changed\""
            ),
            "{thresh_plan}"
        );
        assert!(
            thresh_plan.contains(
                "{\"task_id\":\"summarize_report\",\"disposition\":\"rebuild\",\"reason\":\"upstream_changed\""
            ),
            "{thresh_plan}"
        );
    }
}
