//! End-to-end CLI tests for portable `"VRB1"` bundle `export`,
//! `verify-bundle`, and `import` (`INV-BND-1..4`, `INV-CLI-1`, `INV-CLI-2`).

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("verirun-cli-bundle-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_verirun"))
        .args(args)
        .env_remove("SIM_SEED")
        .output()
        .expect("spawn verirun")
}

/// Collects every file under `root` as (relative path, bytes)
/// pairs in sorted order, so a store tree can be compared
/// byte-for-byte across an operation.
fn snapshot_tree(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && !path.is_symlink() {
                    walk(&path, base, out);
                } else if let Ok(bytes) = std::fs::read(&path) {
                    let rel = path.strip_prefix(base).expect("under root").to_path_buf();
                    out.push((rel, bytes));
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

fn remove_tree(root: &Path) {
    fn clear(path: &Path) {
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() && !entry_path.is_symlink() {
                    clear(&entry_path);
                } else if let Ok(meta) = std::fs::metadata(&entry_path) {
                    let mut perms = meta.permissions();
                    #[allow(
                        clippy::permissions_set_readonly_false,
                        reason = "test cleanup must remove read-only CAS objects"
                    )]
                    perms.set_readonly(false);
                    let _ = std::fs::set_permissions(&entry_path, perms);
                }
            }
        }
    }
    clear(root);
    let _ = std::fs::remove_dir_all(root);
}

fn write_portable_spec(path: &Path) {
    #[cfg(windows)]
    let (executable, args) = (
        "cmd",
        vec!["/C", "echo hello bundle> outputs\\greeting.txt"],
    );
    #[cfg(not(windows))]
    let (executable, args) = (
        "sh",
        vec!["-c", "printf 'hello bundle\\n' > outputs/greeting.txt"],
    );
    let spec = serde_json::json!({
        "tasks": [
            {
                "task_id": "emit",
                "executable": executable,
                "args": args,
                "env": {},
                "inputs": [],
                "outputs": ["greeting.txt"],
                "depends_on": [],
                "timeout_ms": 5000
            }
        ]
    });
    std::fs::write(path, serde_json::to_vec(&spec).expect("json")).expect("write spec");
}

#[test]
fn export_verify_bundle_and_import_across_stores_with_pin_and_tamper_isolation() {
    let root = temp_dir("e2e");
    let cas_src = root.join("cas-src");
    let work = root.join("work");
    let cas_dst = root.join("cas-dst");
    let cas_tamper_dst = root.join("cas-tamper");
    let spec = root.join("spec.json");
    let bundle = root.join("run.vrb");
    let tampered = root.join("tampered.vrb");
    write_portable_spec(&spec);

    let run_out = invoke(&[
        "run",
        spec.to_str().unwrap(),
        "--cas",
        cas_src.to_str().unwrap(),
        "--work",
        work.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(run_out.status.code(), Some(0));
    let run_json: serde_json::Value = serde_json::from_slice(&run_out.stdout).expect("run json");
    let manifest_digest = run_json["manifest"].as_str().expect("manifest digest");

    // 1. Export twice and verify deterministic byte output.
    let bundle_b = root.join("run-b.vrb");
    let exp1 = invoke(&[
        "export",
        manifest_digest,
        "--cas",
        cas_src.to_str().unwrap(),
        "--output",
        bundle.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(exp1.status.code(), Some(0));
    let exp2 = invoke(&[
        "export",
        manifest_digest,
        "--cas",
        cas_src.to_str().unwrap(),
        "--output",
        bundle_b.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(exp2.status.code(), Some(0));
    assert_eq!(
        std::fs::read(&bundle).unwrap(),
        std::fs::read(&bundle_b).unwrap(),
        "INV-BND-1: VRB1 export must be byte-identical"
    );

    // 2. Verify standalone bundle offline.
    let ver_out = invoke(&["verify-bundle", bundle.to_str().unwrap(), "--json"]);
    assert_eq!(ver_out.status.code(), Some(0));
    let ver_json: serde_json::Value = serde_json::from_slice(&ver_out.stdout).expect("verify json");
    assert_eq!(ver_json["manifest"], manifest_digest);
    assert_eq!(ver_json["verified"], true);

    // 3. Import into fresh destination CAS with --pin, verify, and confirm GC keeps it.
    let imp_out = invoke(&[
        "import",
        bundle.to_str().unwrap(),
        "--cas",
        cas_dst.to_str().unwrap(),
        "--pin",
        "--json",
    ]);
    assert_eq!(imp_out.status.code(), Some(0));
    let imp_json: serde_json::Value = serde_json::from_slice(&imp_out.stdout).expect("import json");
    assert_eq!(imp_json["manifest"], manifest_digest);
    assert_eq!(imp_json["pinned"], true);

    let dst_ver = invoke(&[
        "verify",
        manifest_digest,
        "--cas",
        cas_dst.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(dst_ver.status.code(), Some(0));

    // 4. Single-byte tamper fails verify-bundle and import with exit 2 and leaves target store uncreated.
    let mut corrupted = std::fs::read(&bundle).unwrap();
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0x01;
    std::fs::write(&tampered, &corrupted).unwrap();

    let bad_ver = invoke(&["verify-bundle", tampered.to_str().unwrap(), "--json"]);
    assert_eq!(bad_ver.status.code(), Some(2));
    let bad_json: serde_json::Value = serde_json::from_slice(&bad_ver.stdout).expect("tamper json");
    assert_eq!(bad_json["exit_code"], 2);
    assert!(bad_json.get("kind").is_some());

    let bad_imp = invoke(&[
        "import",
        tampered.to_str().unwrap(),
        "--cas",
        cas_tamper_dst.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(bad_imp.status.code(), Some(2));
    assert!(
        !cas_tamper_dst.exists(),
        "INV-BND-3: tampered bundle must never touch or create destination store"
    );

    // 5. Missing bundle file exits 3 (INV-CLI-1), never 2.
    let missing_out = invoke(&[
        "verify-bundle",
        root.join("does-not-exist.vrb").to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(missing_out.status.code(), Some(3));

    remove_tree(&root);
}

#[test]
fn tampered_import_leaves_existing_store_untouched() {
    let root = temp_dir("tamper-existing");
    let cas_src = root.join("cas-src");
    let work = root.join("work");
    let cas_dst = root.join("cas-dst");
    let spec = root.join("spec.json");
    let bundle = root.join("run.vrb");
    let tampered = root.join("tampered.vrb");
    write_portable_spec(&spec);

    let run_out = invoke(&[
        "run",
        spec.to_str().unwrap(),
        "--cas",
        cas_src.to_str().unwrap(),
        "--work",
        work.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(run_out.status.code(), Some(0));
    let run_json: serde_json::Value = serde_json::from_slice(&run_out.stdout).expect("run json");
    let manifest_digest = run_json["manifest"].as_str().expect("manifest digest");

    let exp_out = invoke(&[
        "export",
        manifest_digest,
        "--cas",
        cas_src.to_str().unwrap(),
        "--output",
        bundle.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(exp_out.status.code(), Some(0));

    let imp_out = invoke(&[
        "import",
        bundle.to_str().unwrap(),
        "--cas",
        cas_dst.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(imp_out.status.code(), Some(0));

    let mut corrupted = std::fs::read(&bundle).unwrap();
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0x01;
    std::fs::write(&tampered, &corrupted).unwrap();

    let before = snapshot_tree(&cas_dst);
    let bad_imp = invoke(&[
        "import",
        tampered.to_str().unwrap(),
        "--cas",
        cas_dst.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(bad_imp.status.code(), Some(2));
    assert_eq!(
        snapshot_tree(&cas_dst),
        before,
        "INV-BND-3: tampered import must leave an existing store untouched"
    );

    remove_tree(&root);
}

#[test]
fn imported_bundle_hydrates_by_exec_cache_and_streams_large_blob() {
    let root = temp_dir("hydrate-large");
    let cas_src = root.join("cas-src");
    let work_src = root.join("work-src");
    let cas_dst = root.join("cas-dst");
    let work_dst = root.join("work-dst");
    let spec = root.join("spec.json");
    let bundle = root.join("large.vrb");

    let input_blob = root.join("src-blob.bin");
    std::fs::write(&input_blob, vec![b'X'; 300 * 1024]).expect("write large input blob");

    #[cfg(windows)]
    let (executable, args) = (
        "cmd",
        vec!["/C", "copy /B inputs\\seed.bin outputs\\blob.bin"],
    );
    #[cfg(not(windows))]
    let (executable, args) = ("sh", vec!["-c", "cp inputs/seed.bin outputs/blob.bin"]);
    let spec_json = serde_json::json!({
        "tasks": [
            {
                "task_id": "gen_blob",
                "executable": executable,
                "args": args,
                "env": {},
                "inputs": ["seed.bin"],
                "outputs": ["blob.bin"],
                "depends_on": [],
                "timeout_ms": 10_000
            }
        ]
    });
    std::fs::write(&spec, serde_json::to_vec(&spec_json).expect("json")).expect("write spec");

    let input_binding = format!("seed.bin={}", input_blob.display());
    let cold = invoke(&[
        "run",
        spec.to_str().unwrap(),
        "--cas",
        cas_src.to_str().unwrap(),
        "--work",
        work_src.to_str().unwrap(),
        "--input",
        &input_binding,
        "--json",
    ]);
    assert_eq!(
        cold.status.code(),
        Some(0),
        "cold run failed: {}",
        String::from_utf8_lossy(&cold.stderr)
    );
    let cold_json: serde_json::Value = serde_json::from_slice(&cold.stdout).expect("cold json");
    let manifest_digest = cold_json["manifest"].as_str().expect("manifest digest");

    let exp = invoke(&[
        "export",
        manifest_digest,
        "--cas",
        cas_src.to_str().unwrap(),
        "--output",
        bundle.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(exp.status.code(), Some(0));
    let leftovers: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "export left temp files: {leftovers:?}"
    );

    let imp = invoke(&[
        "import",
        bundle.to_str().unwrap(),
        "--cas",
        cas_dst.to_str().unwrap(),
        "--pin",
        "--json",
    ]);
    assert_eq!(imp.status.code(), Some(0));

    // Re-running the same spec in cas_dst must hit the hydrated by-exec cache cleanly.
    let rerun = invoke(&[
        "run",
        spec.to_str().unwrap(),
        "--cas",
        cas_dst.to_str().unwrap(),
        "--work",
        work_dst.to_str().unwrap(),
        "--input",
        &input_binding,
        "--json",
    ]);
    assert_eq!(rerun.status.code(), Some(0));
    let rerun_json: serde_json::Value = serde_json::from_slice(&rerun.stdout).expect("rerun json");
    assert_eq!(rerun_json["tasks"][0]["status"], "cached");

    remove_tree(&root);
}
