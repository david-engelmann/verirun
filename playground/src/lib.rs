//! WebAssembly playground over `verirun-core` (RFC 8785 JCS canonicalization,
//! domain-separated SHA-256 framing, Merkle tree rendering, and `VRB1` tamper checks).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use sha2::Digest as _;
use verirun_core::bundle::{encode_bundle, verify_bundle_bytes};
use verirun_core::canonical;
use verirun_core::digest::{
    Digest, DomainTag, HasherFactory, StreamingHasher, TaskStatus, hash_bytes, node_digest,
};
use verirun_core::manifest::{ArtifactRecord, Manifest, TaskRecord};
use verirun_core::parse::parse;
use verirun_core::value::Value;
use wasm_bindgen::prelude::*;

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

fn merkle_node_coord(rows: usize, lvl_idx: usize, node_idx: usize, count: usize) -> (f64, f64) {
    let svg_w = 880.0_f64;
    let row_h = 74.0_f64;
    #[expect(
        clippy::cast_precision_loss,
        reason = "tree level indices fit exact f64 coordinates"
    )]
    let y = ((rows - 1 - lvl_idx) as f64).mul_add(row_h, 46.0);
    #[expect(
        clippy::cast_precision_loss,
        reason = "node counts fit exact f64 coordinates"
    )]
    let x = ((node_idx as f64 + 0.5) / (count.max(1) as f64)) * (svg_w - 40.0) + 20.0;
    (x, y)
}

fn write_merkle_edges(svg: &mut String, levels: &[Vec<Digest>], dirty: &[Vec<bool>]) {
    let rows = levels.len();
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
}

fn write_merkle_nodes(
    svg: &mut String,
    tasks: &[TaskRecord],
    levels: &[Vec<Digest>],
    dirty: &[Vec<bool>],
) {
    let svg_w = 880.0_f64;
    let rows = levels.len();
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
                    .map_or_else(|| "empty".to_string(), |t| t.task_id.clone())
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
            let box_w = 132.0_f64.min((svg_w - 40.0) / (lvl.len().max(1) as f64) - 8.0);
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
}

fn render_merkle_svg(tasks: &[TaskRecord], tamper_leaf: Option<usize>) -> String {
    let leaves: Vec<Digest> = tasks
        .iter()
        .map(|rec| rec.record_digest(&WasmSha256Factory))
        .collect();
    let levels = build_merkle_levels(&leaves);
    let rows = levels.len();
    let svg_w = 880.0_f64;
    let row_h = 74.0_f64;
    #[expect(
        clippy::cast_precision_loss,
        reason = "tree height fits exact f64 coordinates"
    )]
    let svg_h = (rows as f64).mul_add(row_h, 58.0);

    let mut dirty: Vec<Vec<bool>> = levels.iter().map(|lvl| vec![false; lvl.len()]).collect();
    if let Some(t_idx) = tamper_leaf
        && !leaves.is_empty()
    {
        let mut idx = t_idx.min(leaves.len() - 1);
        for d_row in &mut dirty {
            if idx < d_row.len() {
                d_row[idx] = true;
            }
            idx /= 2;
        }
    }

    let mut svg = String::with_capacity(2048);
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {svg_w:.0} {svg_h:.0}\" role=\"img\" aria-label=\"Merkle commitment tree\">"
    );
    let _ = writeln!(
        svg,
        "<rect width=\"{svg_w:.0}\" height=\"{svg_h:.0}\" rx=\"10\" fill=\"#0d1117\" stroke=\"#30363d\"/>"
    );
    write_merkle_edges(&mut svg, &levels, &dirty);
    write_merkle_nodes(&mut svg, tasks, &levels, &dirty);
    svg.push_str("</svg>\n");
    svg
}

struct ParsedPlaygroundTasks {
    records: Vec<TaskRecord>,
    blobs: BTreeMap<Digest, Vec<u8>>,
    out_by_task: BTreeMap<String, Digest>,
}

fn parse_playground_tasks(tasks_json: &str) -> Result<ParsedPlaygroundTasks, String> {
    let val = parse(tasks_json.as_bytes()).map_err(|err| err.to_string())?;
    let Value::Array(items) = val else {
        return Err("expected JSON array of {task_id, output} objects".to_string());
    };
    if items.is_empty() {
        return Err("provide at least 1 task".to_string());
    }

    let empty_digest = hash_bytes(&WasmSha256Factory, DomainTag::Blob, b"");
    let mut blobs = BTreeMap::new();
    blobs.insert(empty_digest, Vec::new());

    let mut records = Vec::new();
    let mut out_by_task = BTreeMap::new();
    for item in items {
        let Value::Object(pairs) = item else {
            return Err("each task must be a JSON object".to_string());
        };
        let task_id = pairs
            .iter()
            .find(|(k, _)| k == "task_id")
            .and_then(|(_, v)| match v {
                Value::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let output = pairs
            .iter()
            .find(|(k, _)| k == "output")
            .and_then(|(_, v)| match v {
                Value::String(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default();
        if task_id.is_empty() {
            return Err("every task needs a non-empty task_id".to_string());
        }
        let out_bytes = output.into_bytes();
        let out_digest = hash_bytes(&WasmSha256Factory, DomainTag::Blob, &out_bytes);
        let exec_digest = hash_bytes(&WasmSha256Factory, DomainTag::Exec, task_id.as_bytes());
        blobs.insert(out_digest, out_bytes.clone());
        out_by_task.insert(task_id.clone(), out_digest);
        records.push(TaskRecord::new(
            task_id,
            exec_digest,
            TaskStatus::Succeeded,
            Some(0),
            empty_digest,
            empty_digest,
            vec![ArtifactRecord {
                path: "out.txt".to_string(),
                digest: out_digest,
                bytes: out_bytes.len() as u64,
                executable: false,
            }],
        ));
    }
    Ok(ParsedPlaygroundTasks {
        records,
        blobs,
        out_by_task,
    })
}

/// Build a canonical manifest + `VRB1` bundle from simple JSON task specs,
/// optionally flip a byte in `tamper_task_idx`, verify via `verify_bundle_bytes`,
/// and render a Merkle SVG showing affected nodes.
#[must_use]
#[wasm_bindgen]
pub fn inspect_merkle_and_tamper(
    tasks_json: &str,
    tamper_task_idx: i32,
    tamper_enable: bool,
) -> String {
    let parsed = match parse_playground_tasks(tasks_json) {
        Ok(p) => p,
        Err(msg) => {
            return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&msg));
        }
    };
    let manifest = Manifest::build(&WasmSha256Factory, parsed.records);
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
    let mut bundle_blobs = parsed.blobs;
    let target_idx = usize::try_from(tamper_task_idx.max(0))
        .unwrap_or(0)
        .min(manifest.tasks.len() - 1);

    let (status_ok, verdict_text, tamper_leaf) = if tamper_enable {
        let target_task = &manifest.tasks[target_idx].task_id;
        if let Some(target_digest) = parsed.out_by_task.get(target_task)
            && let Some(buf) = bundle_blobs.get_mut(target_digest)
        {
            if buf.is_empty() {
                buf.push(0x01);
            } else {
                buf[0] ^= 0x01;
            }
        }
        let tampered_wire = encode_bundle(&manifest_digest, &manifest_bytes, &bundle_blobs);
        match verify_bundle_bytes(&tampered_wire, &WasmSha256Factory) {
            Ok(_) => (true, "verified".to_string(), None),
            Err(err) => (
                false,
                format!("CONVICTED ({}, exit 2): {err}", err.kind()),
                Some(target_idx),
            ),
        }
    } else {
        let clean_wire = encode_bundle(&manifest_digest, &manifest_bytes, &bundle_blobs);
        match verify_bundle_bytes(&clean_wire, &WasmSha256Factory) {
            Ok(v) => (
                true,
                format!("VERIFIED (exit 0, {} blobs)", v.blobs.len()),
                None,
            ),
            Err(err) => (false, err.to_string(), None),
        }
    };

    let svg = render_merkle_svg(&manifest.tasks, tamper_leaf);
    format!(
        "{{\"ok\":true,\"verified\":{status_ok},\"manifest\":\"{}\",\"merkle_root\":\"{}\",\"verdict\":\"{}\",\"svg\":\"{}\"}}",
        manifest_digest.to_hex(),
        manifest.merkle_root.to_hex(),
        escape_json(&verdict_text),
        escape_json(&svg),
    )
}
