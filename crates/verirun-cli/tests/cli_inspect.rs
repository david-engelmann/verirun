//! Integration tests for verified inspection and extraction commands:
//! `verirun cat`, `verirun logs`, and `verirun extract`.

#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn fresh_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "verirun-inspect-{tag}-{}-{}",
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
                        reason = "test cleanup removes read-only CAS fixtures"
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
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o644)).expect("chmod");
    }
    #[cfg(windows)]
    {
        let mut perms = fs::metadata(path).expect("meta").permissions();
        #[allow(
            clippy::permissions_set_readonly_false,
            reason = "test mutates object to simulate corruption"
        )]
        perms.set_readonly(false);
        fs::set_permissions(path, perms).expect("writable");
    }
}

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_verirun"))
        .args(args)
        .env_remove("SIM_SEED")
        .output()
        .expect("spawn verirun")
}

fn setup_fixture(dir: &Path) -> (PathBuf, String, String) {
    let cas = dir.join("cas");
    let work = dir.join("work");
    let spec_path = dir.join("spec.json");
    let spec = serde_json::json!({
        "tasks": [
            {
                "task_id": "build",
                "executable": "sh",
                "args": [
                    "-c",
                    "echo out-line; echo err-line >&2; mkdir -p outputs/sub && printf '#!/bin/sh\necho hi\n' > outputs/sub/run.sh && chmod +x outputs/sub/run.sh && printf 'data123' > outputs/report.txt"
                ],
                "env": {},
                "inputs": [],
                "outputs": ["sub/run.sh", "report.txt"],
                "depends_on": []
            }
        ]
    });
    fs::write(&spec_path, serde_json::to_vec(&spec).expect("json")).expect("write spec");

    let run_out = invoke(&[
        "run",
        spec_path.to_str().unwrap(),
        "--cas",
        cas.to_str().unwrap(),
        "--work",
        work.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(run_out.status.code(), Some(0));
    let manifest = serde_json::from_slice::<serde_json::Value>(&run_out.stdout).expect("run json")
        ["manifest"]
        .as_str()
        .unwrap()
        .to_string();

    let show_out = invoke(&["show", &manifest, "--cas", cas.to_str().unwrap(), "--json"]);
    assert_eq!(show_out.status.code(), Some(0));
    let show_json: serde_json::Value = serde_json::from_slice(&show_out.stdout).expect("show json");
    let report_digest = show_json["tasks"][0]["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["path"] == "report.txt")
        .unwrap()["digest"]
        .as_str()
        .unwrap()
        .to_string();
    (cas, manifest, report_digest)
}

#[test]
fn cat_streams_and_verifies_blobs_and_artifacts() {
    let dir = fresh_dir("cat");
    let (cas, manifest, report_digest) = setup_fixture(&dir);

    let raw_cat = invoke(&["cat", &report_digest, "--cas", cas.to_str().unwrap()]);
    assert_eq!(raw_cat.status.code(), Some(0));
    assert_eq!(raw_cat.stdout, b"data123");
    assert_eq!(
        raw_cat.stderr, b"seed: 0\n",
        "stderr carries the seed line and nothing else"
    );

    let art_cat = invoke(&[
        "cat",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--task",
        "build",
        "--artifact",
        "report.txt",
    ]);
    assert_eq!(art_cat.status.code(), Some(0));
    assert_eq!(art_cat.stdout, b"data123");

    let cat_out_file = dir.join("copied/report.txt");
    let file_cat = invoke(&[
        "cat",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--task",
        "build",
        "--artifact",
        "report.txt",
        "--output",
        cat_out_file.to_str().unwrap(),
    ]);
    assert_eq!(file_cat.status.code(), Some(0));
    assert_eq!(fs::read(&cat_out_file).unwrap(), b"data123");

    let bad_flags = invoke(&[
        "cat",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--task",
        "build",
    ]);
    assert_eq!(bad_flags.status.code(), Some(3));

    remove_tree(&dir);
}

#[test]
fn logs_streams_stdout_stderr_and_json() {
    let dir = fresh_dir("logs");
    let (cas, manifest, _report_digest) = setup_fixture(&dir);

    let logs_stdout = invoke(&[
        "logs",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--task",
        "build",
    ]);
    assert_eq!(logs_stdout.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&logs_stdout.stdout), "out-line\n");

    let logs_both_json = invoke(&[
        "logs",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--task",
        "build",
        "--stream",
        "both",
        "--json",
    ]);
    assert_eq!(logs_both_json.status.code(), Some(0));
    let logs_json: serde_json::Value =
        serde_json::from_slice(&logs_both_json.stdout).expect("logs json");
    assert_eq!(logs_json["stdout"], "out-line\n");
    assert_eq!(logs_json["stderr"], "err-line\n");

    let bad_task = invoke(&[
        "logs",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--task",
        "nope",
    ]);
    assert_eq!(bad_task.status.code(), Some(3));

    remove_tree(&dir);
}

#[test]
fn extract_writes_files_preserves_exec_and_convicts_tamper() {
    let dir = fresh_dir("extract");
    let (cas, manifest, report_digest) = setup_fixture(&dir);

    let out_dir = dir.join("extracted");
    let ext = invoke(&[
        "extract",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(ext.status.code(), Some(0));
    let ext_json: serde_json::Value = serde_json::from_slice(&ext.stdout).expect("extract json");
    assert_eq!(ext_json["extracted_files"].as_array().unwrap().len(), 2);
    assert_eq!(fs::read(out_dir.join("report.txt")).unwrap(), b"data123");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(out_dir.join("sub/run.sh"))
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(mode & 0o111, 0, "executable bit should be preserved");
    }

    let ext_no_force = invoke(&[
        "extract",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--json",
    ]);
    assert_eq!(ext_no_force.status.code(), Some(3));

    let ext_force = invoke(&[
        "extract",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--out",
        out_dir.to_str().unwrap(),
        "--force",
        "--json",
    ]);
    assert_eq!(ext_force.status.code(), Some(0));

    let obj_path = cas
        .join("objects")
        .join(&report_digest[..2])
        .join(&report_digest);
    make_writable(&obj_path);
    let mut obj_bytes = fs::read(&obj_path).unwrap();
    obj_bytes[0] ^= 0xff;
    fs::write(&obj_path, &obj_bytes).unwrap();

    let tampered_cat = invoke(&["cat", &report_digest, "--cas", cas.to_str().unwrap()]);
    assert_eq!(tampered_cat.status.code(), Some(2));
    assert!(
        tampered_cat.stdout.is_empty(),
        "cat must emit no bytes for a blob that fails verification"
    );
    let tampered_ext = invoke(&[
        "extract",
        &manifest,
        "--cas",
        cas.to_str().unwrap(),
        "--out",
        dir.join("extracted-tampered").to_str().unwrap(),
        "--force",
    ]);
    assert_eq!(tampered_ext.status.code(), Some(2));

    remove_tree(&dir);
}
