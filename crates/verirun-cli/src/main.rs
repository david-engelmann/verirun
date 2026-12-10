//! The verirun executable: a thin shell over the library in
//! `lib.rs` (docs/ARCHITECTURE.md section 2.4).
//!
//! This module owns argument parsing, the seed line, output
//! rendering, and the top level error to exit code mapping of
//! section 12.2. The mapping is total: success and verified
//! and equivalent exit 0, task failure and a differing `diff`
//! exit 1, integrity failures exit 2, and invalid input of
//! every kind exits 3. Argument parsing failures are
//! intercepted here and exit 3, never the argument library's
//! default 2, so a usage error can never report as tampering
//! (INV-CLI-1).

#![forbid(unsafe_code)]

use std::io;
use std::path::PathBuf;

use clap::{Arg, ArgAction, Command};
use verirun_cli::cmd_inspect::LogStream;
use verirun_cli::{CliError, error_json};
use verirun_core::digest::Digest;
use verirun_core::manifest::{ArtifactDeltaKind, DiffOptions, TaskDiffDetail, TaskDifference};
use verirun_core::paths::NormalizedPath;

fn main() {
    std::process::exit(real_main());
}

/// Builds one single-manifest subcommand (`verify`, `show`,
/// `pin`, `unpin`).
fn digest_subcommand(name: &'static str, about: &'static str, cas: Arg, json: Arg) -> Command {
    Command::new(name)
        .about(about)
        .arg(
            Arg::new("digest")
                .value_name("MANIFEST_DIGEST")
                .required(true),
        )
        .arg(cas)
        .arg(json)
}

/// Builds the `run` subcommand definition.
fn run_subcommand(cas: Arg, json: Arg) -> Command {
    Command::new("run")
        .about("Run a run file and print the manifest digest")
        .arg(
            Arg::new("run_file")
                .value_name("RUN_FILE")
                .required(true)
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(cas)
        .arg(
            Arg::new("work")
                .long("work")
                .value_name("DIR")
                .required(true)
                .value_parser(clap::value_parser!(PathBuf))
                .help("The directory holding task sandboxes"),
        )
        .arg(
            Arg::new("jobs")
                .long("jobs")
                .value_name("N")
                .value_parser(clap::value_parser!(u64))
                .help("Worker pool size; 0 selects the available parallelism"),
        )
        .arg(
            Arg::new("inputs")
                .long("input")
                .value_name("REL_PATH=HOST_FILE")
                .action(ArgAction::Append)
                .help("Bind a sandbox-relative input path to a host file"),
        )
        .arg(
            Arg::new("pin")
                .long("pin")
                .action(ArgAction::SetTrue)
                .help("Pin the produced manifest so garbage collection preserves it"),
        )
        .arg(
            Arg::new("events")
                .long("events")
                .action(ArgAction::SetTrue)
                .help("Emit NDJSON task lifecycle events to stderr"),
        )
        .arg(json)
}

fn attest_subcommand(cas: Arg, json: Arg) -> Command {
    Command::new("attest")
        .about("Emit an in-toto Statement v1 or DSSE SLSA Provenance v1.0 attestation")
        .arg(
            Arg::new("digest")
                .value_name("MANIFEST_DIGEST")
                .required(true),
        )
        .arg(cas)
        .arg(
            Arg::new("builder_id")
                .long("builder-id")
                .value_name("URI")
                .help("Builder URI recorded inside predicate.runDetails.builder.id"),
        )
        .arg(
            Arg::new("dsse")
                .long("dsse")
                .action(ArgAction::SetTrue)
                .help("Wrap the in-toto Statement v1 in an unsigned DSSE envelope"),
        )
        .arg(
            Arg::new("output")
                .long("output")
                .value_name("FILE")
                .value_parser(clap::value_parser!(PathBuf))
                .help("Write the attestation JSON document to FILE instead of stdout"),
        )
        .arg(json)
}

fn explain_subcommand(cas: Arg, json: Arg) -> Command {
    Command::new("explain")
        .about("Explain cache hits and rebuild causes against a baseline manifest")
        .arg(
            Arg::new("run_file")
                .value_name("RUN_FILE")
                .required(true)
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(cas)
        .arg(
            Arg::new("against")
                .long("against")
                .value_name("MANIFEST_DIGEST")
                .required(true)
                .help("Baseline manifest digest to compare predicted execution digests against"),
        )
        .arg(
            Arg::new("inputs")
                .long("input")
                .value_name("REL_PATH=HOST_FILE")
                .action(ArgAction::Append)
                .help("Bind a sandbox-relative input path to a host file"),
        )
        .arg(json)
}

fn graph_subcommand(json: Arg) -> Command {
    Command::new("graph")
        .about("Render a validated run file DAG as Mermaid or Graphviz DOT")
        .arg(
            Arg::new("run_file")
                .value_name("RUN_FILE")
                .required(true)
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("format")
                .long("format")
                .value_name("FORMAT")
                .help("Output graph notation (mermaid or dot; default mermaid)"),
        )
        .arg(json)
}

fn export_subcommand(cas: Arg, json: Arg) -> Command {
    Command::new("export")
        .about("Package a verified manifest and its referenced blobs into a VRB1 bundle")
        .arg(
            Arg::new("digest")
                .value_name("MANIFEST_DIGEST")
                .required(true),
        )
        .arg(cas)
        .arg(
            Arg::new("output")
                .long("output")
                .value_name("FILE")
                .required(true)
                .value_parser(clap::value_parser!(PathBuf))
                .help("Output path for the portable VRB1 bundle"),
        )
        .arg(json)
}

fn verify_bundle_subcommand(json: Arg) -> Command {
    Command::new("verify-bundle")
        .about("Verify a standalone VRB1 bundle offline without a store")
        .arg(
            Arg::new("bundle")
                .value_name("BUNDLE_FILE")
                .required(true)
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(json)
}

fn import_subcommand(cas: Arg, json: Arg) -> Command {
    Command::new("import")
        .about("Verify a VRB1 bundle in full and import its manifest and blobs into a store")
        .arg(
            Arg::new("bundle")
                .value_name("BUNDLE_FILE")
                .required(true)
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(cas)
        .arg(
            Arg::new("pin")
                .long("pin")
                .action(ArgAction::SetTrue)
                .help("Pin the imported manifest so garbage collection preserves it"),
        )
        .arg(json)
}

fn cat_subcommand(cas: Arg) -> Command {
    Command::new("cat")
        .about("Stream a verified blob or task artifact from the store")
        .arg(Arg::new("digest").value_name("DIGEST").required(true))
        .arg(cas)
        .arg(
            Arg::new("task")
                .long("task")
                .value_name("TASK_ID")
                .help("Manifest task id (must be paired with --artifact)"),
        )
        .arg(
            Arg::new("artifact")
                .long("artifact")
                .value_name("REL_PATH")
                .help("Sandbox-relative artifact path produced by --task"),
        )
        .arg(
            Arg::new("output")
                .long("output")
                .value_name("FILE")
                .value_parser(clap::value_parser!(PathBuf))
                .help("Write verified bytes atomically to FILE instead of stdout"),
        )
}

fn logs_subcommand(cas: Arg, json: Arg) -> Command {
    Command::new("logs")
        .about("Stream verified task stdout/stderr logs from a manifest")
        .arg(
            Arg::new("digest")
                .value_name("MANIFEST_DIGEST")
                .required(true),
        )
        .arg(cas)
        .arg(
            Arg::new("task")
                .long("task")
                .value_name("TASK_ID")
                .required(true)
                .help("Task id whose logs to read"),
        )
        .arg(
            Arg::new("stream")
                .long("stream")
                .value_name("STREAM")
                .default_value("stdout")
                .help("Log stream to read (stdout, stderr, or both)"),
        )
        .arg(json)
}

fn extract_subcommand(cas: Arg, json: Arg) -> Command {
    Command::new("extract")
        .about("Verify a manifest and extract its declared artifacts into a directory")
        .arg(
            Arg::new("digest")
                .value_name("MANIFEST_DIGEST")
                .required(true),
        )
        .arg(cas)
        .arg(
            Arg::new("out")
                .long("out")
                .value_name("DIR")
                .required(true)
                .value_parser(clap::value_parser!(PathBuf))
                .help("Destination directory for extracted artifacts"),
        )
        .arg(
            Arg::new("task")
                .long("task")
                .value_name("TASK_ID")
                .help("Extract only artifacts produced by this task"),
        )
        .arg(
            Arg::new("force")
                .long("force")
                .action(ArgAction::SetTrue)
                .help("Overwrite existing destination files"),
        )
        .arg(json)
}

/// Builds the argument parser for the surface of section
/// 12.1. `--seed` is a global argument: every command accepts
/// it and every store command prints the active seed. The
/// completions command is dispatched before seed resolution
/// and prints no seed line.
fn build_cli() -> Command {
    let cas = Arg::new("cas")
        .long("cas")
        .value_name("DIR")
        .required(true)
        .value_parser(clap::value_parser!(PathBuf))
        .help("The content-addressed store directory");
    let json = Arg::new("json")
        .long("json")
        .action(ArgAction::SetTrue)
        .help("Render the result as one JSON object");
    Command::new("verirun")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Content-addressed deterministic execution runner")
        .subcommand_required(true)
        .arg(
            Arg::new("seed")
                .long("seed")
                .value_name("N")
                .global(true)
                .value_parser(clap::value_parser!(u64))
                .help("The active seed, printed to stderr by every store command"),
        )
        .subcommand(run_subcommand(cas.clone(), json.clone()))
        .subcommand(digest_subcommand(
            "verify",
            "Verify a manifest and everything it names",
            cas.clone(),
            json.clone(),
        ))
        .subcommand(digest_subcommand(
            "show",
            "Verify a manifest and print its task records",
            cas.clone(),
            json.clone(),
        ))
        .subcommand(
            Command::new("diff")
                .about("Verify two manifests and compare their records")
                .arg(Arg::new("first").value_name("MANIFEST_A").required(true))
                .arg(Arg::new("second").value_name("MANIFEST_B").required(true))
                .arg(cas.clone())
                .arg(
                    Arg::new("ignore_cache_status")
                        .long("ignore-cache-status")
                        .action(ArgAction::SetTrue)
                        .help("Treat succeeded and cached statuses as equivalent"),
                )
                .arg(json.clone()),
        )
        .subcommand(cat_subcommand(cas.clone()))
        .subcommand(logs_subcommand(cas.clone(), json.clone()))
        .subcommand(extract_subcommand(cas.clone(), json.clone()))
        .subcommand(digest_subcommand(
            "pin",
            "Verify a manifest and pin it against garbage collection",
            cas.clone(),
            json.clone(),
        ))
        .subcommand(digest_subcommand(
            "unpin",
            "Remove a manifest's garbage collection pin",
            cas.clone(),
            json.clone(),
        ))
        .subcommand(export_subcommand(cas.clone(), json.clone()))
        .subcommand(verify_bundle_subcommand(json.clone()))
        .subcommand(import_subcommand(cas.clone(), json.clone()))
        .subcommand(attest_subcommand(cas.clone(), json.clone()))
        .subcommand(explain_subcommand(cas.clone(), json.clone()))
        .subcommand(graph_subcommand(json.clone()))
        .subcommand(
            Command::new("gc")
                .about("Collect unreachable objects older than the grace threshold")
                .arg(cas)
                .arg(
                    Arg::new("grace_secs")
                        .long("grace-secs")
                        .value_name("N")
                        .value_parser(clap::value_parser!(u64))
                        .help("Grace threshold in seconds; default 3600"),
                )
                .arg(
                    Arg::new("dry_run")
                        .long("dry-run")
                        .action(ArgAction::SetTrue)
                        .help("Print the plan and delete nothing"),
                )
                .arg(json.clone()),
        )
        .subcommand(
            Command::new("completions")
                .about("Print shell completion script for bash, zsh, fish, or powershell")
                .arg(
                    Arg::new("shell")
                        .value_name("SHELL")
                        .required(true)
                        .help("Target shell (bash, zsh, fish, or powershell)"),
                )
                .arg(json),
        )
}

/// The active seed when explicitly supplied via `--seed` or `SIM_SEED`.
fn resolve_seed(matches: &clap::ArgMatches) -> Result<Option<u64>, CliError> {
    if let Some(seed) = matches.get_one::<u64>("seed") {
        return Ok(Some(*seed));
    }
    match std::env::var("SIM_SEED") {
        Ok(text) => text
            .parse::<u64>()
            .map(Some)
            .map_err(|_| CliError::Argument {
                detail: format!("the SIM_SEED value {text:?} is not an unsigned integer"),
            }),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(_) => Err(CliError::Argument {
            detail: "the SIM_SEED environment variable is not valid UTF-8".to_string(),
        }),
    }
}

/// Parses a digest argument. A malformed digest is invalid
/// input and exits 3, like every argument error.
fn parse_digest(text: &str) -> Result<Digest, CliError> {
    Digest::from_hex(text).map_err(|source| CliError::Argument {
        detail: format!("invalid manifest digest {text:?}: {source}"),
    })
}

/// Renders a failure in both forms (INV-CLI-2) and returns
/// its exit code. The JSON form is never the only place a
/// failure is explained: the text form always goes to stderr.
fn fail(error: &CliError, json: bool) -> i32 {
    eprintln!("error: {error}");
    if json {
        println!("{}", error_json(error));
    }
    error.exit_code()
}

fn real_main() -> i32 {
    let matches = match build_cli().try_get_matches() {
        Ok(matches) => matches,
        Err(err) => {
            use clap::error::ErrorKind;
            if matches!(
                err.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) {
                print!("{err}");
                return 0;
            }
            let wants_json = std::env::args_os()
                .skip(1)
                .take_while(|arg| arg != "--")
                .any(|arg| arg == "--json");
            if wants_json {
                let cli_err = CliError::Argument {
                    detail: err.to_string().trim().to_owned(),
                };
                return fail(&cli_err, true);
            }
            eprint!("{err}");
            return 3;
        }
    };
    let Some((name, sub)) = matches.subcommand() else {
        return 3;
    };
    let json = sub
        .try_get_one::<bool>("json")
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false);
    if name == "completions" {
        return completions_command(sub, json);
    }
    let seed = match resolve_seed(&matches) {
        Ok(seed) => seed,
        Err(error) => return fail(&error, json),
    };
    if let Some(seed) = seed {
        eprintln!("seed: {seed}");
    }
    match name {
        "run" => run_command(sub, json),
        "verify" => verify_command(sub, json),
        "show" => show_command(sub, json),
        "diff" => diff_command(sub, json),
        "cat" => cat_command(sub),
        "logs" => logs_command(sub, json),
        "extract" => extract_command(sub, json),
        "pin" => pin_command(sub, json),
        "unpin" => unpin_command(sub, json),
        "export" => export_command(sub, json),
        "verify-bundle" => verify_bundle_command(sub, json),
        "import" => import_command(sub, json),
        "attest" => attest_command(sub, json),
        "explain" => explain_command(sub, json),
        "graph" => graph_command(sub, json),
        "gc" => gc_command(sub, json),
        _ => 3,
    }
}

fn completions_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(raw) = sub.get_one::<String>("shell") else {
        return 3;
    };
    let shell = match raw.parse::<verirun_cli::Shell>() {
        Ok(shell) => shell,
        Err(error) => return fail(&error, json),
    };
    let script = verirun_cli::completions_script(shell);
    if json {
        println!(
            "{}",
            serde_json::json!({
                "shell": shell.as_str(),
                "script": script,
            })
        );
    } else {
        print!("{script}");
    }
    0
}

fn run_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(spec) = sub.get_one::<PathBuf>("run_file") else {
        return 3;
    };
    let Some(cas) = sub.get_one::<PathBuf>("cas") else {
        return 3;
    };
    let Some(work) = sub.get_one::<PathBuf>("work") else {
        return 3;
    };
    let jobs = sub.get_one::<u64>("jobs").copied().unwrap_or(0);
    let jobs = usize::try_from(jobs).unwrap_or(usize::MAX);
    let pin = sub.get_flag("pin");
    let events = sub.get_flag("events");
    let mut bindings: Vec<(NormalizedPath, PathBuf)> = Vec::new();
    if let Some(raw_inputs) = sub.get_many::<String>("inputs") {
        for raw in raw_inputs {
            match verirun_cli::cmd_run::parse_input_binding(raw) {
                Ok(pair) => bindings.push(pair),
                Err(error) => return fail(&error, json),
            }
        }
    }
    match verirun_cli::cmd_run::run_with_observer(spec, cas, work, &bindings, jobs, pin, |event| {
        if events {
            match event {
                verirun_store::scheduler::RunEvent::TaskStarted { task_id } => {
                    eprintln!(
                        "{}",
                        serde_json::json!({
                            "event": "task_started",
                            "task_id": task_id,
                        })
                    );
                }
                verirun_store::scheduler::RunEvent::TaskCompleted {
                    task_id,
                    status,
                    exit_code,
                } => {
                    eprintln!(
                        "{}",
                        serde_json::json!({
                            "event": "task_completed",
                            "task_id": task_id,
                            "status": status.as_str(),
                            "exit_code": exit_code,
                        })
                    );
                }
            }
        }
    }) {
        Ok(outcome) => {
            for record in &outcome.manifest.tasks {
                if matches!(
                    record.status,
                    verirun_core::digest::TaskStatus::Failed
                        | verirun_core::digest::TaskStatus::TimedOut
                        | verirun_core::digest::TaskStatus::Skipped
                ) {
                    match outcome.failures.get(&record.task_id) {
                        Some(detail) => eprintln!(
                            "task {}: {} ({detail})",
                            record.task_id,
                            record.status.as_str()
                        ),
                        None => {
                            eprintln!("task {}: {}", record.task_id, record.status.as_str());
                        }
                    }
                }
            }
            if json {
                println!("{}", run_json(&outcome, pin));
            } else {
                println!("{}", outcome.manifest_digest.to_hex());
            }
            outcome.exit_code
        }
        Err(error) => fail(&error, json),
    }
}

/// The `--json` form of a run result: the manifest digest,
/// the exit code, whether the manifest was pinned, every
/// task's status, and the failure details, the same
/// information the text form carries.
fn run_json(outcome: &verirun_store::scheduler::RunOutcome, pinned: bool) -> serde_json::Value {
    let tasks: Vec<serde_json::Value> = outcome
        .manifest
        .tasks
        .iter()
        .map(|record| {
            serde_json::json!({
                "task_id": record.task_id,
                "status": record.status.as_str(),
                "exit_code": record.exit_code,
            })
        })
        .collect();
    let failures: Vec<serde_json::Value> = outcome
        .failures
        .iter()
        .map(|(task_id, detail)| serde_json::json!({ "task_id": task_id, "detail": detail }))
        .collect();
    serde_json::json!({
        "manifest": outcome.manifest_digest.to_hex(),
        "exit_code": outcome.exit_code,
        "pinned": pinned,
        "tasks": tasks,
        "failures": failures,
    })
}

fn verify_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(text) = sub.get_one::<String>("digest") else {
        return 3;
    };
    let Some(cas) = sub.get_one::<PathBuf>("cas") else {
        return 3;
    };
    let digest = match parse_digest(text) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    match verirun_cli::cmd_verify::verify(cas, &digest) {
        Ok(manifest) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": digest.to_hex(),
                        "verified": true,
                        "merkle_root": manifest.merkle_root.to_hex(),
                    })
                );
            } else {
                println!("verified {}", digest.to_hex());
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn show_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(text) = sub.get_one::<String>("digest") else {
        return 3;
    };
    let Some(cas) = sub.get_one::<PathBuf>("cas") else {
        return 3;
    };
    let digest = match parse_digest(text) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    match verirun_cli::cmd_show::show(cas, &digest) {
        Ok(manifest) => {
            if json {
                println!("{}", show_json(&digest, &manifest));
            } else {
                println!("manifest {}", digest.to_hex());
                println!("merkle root {}", manifest.merkle_root.to_hex());
                for record in &manifest.tasks {
                    match record.exit_code {
                        Some(code) => println!(
                            "task {}: {}, exit code {code}",
                            record.task_id,
                            record.status.as_str()
                        ),
                        None => println!("task {}: {}", record.task_id, record.status.as_str()),
                    }
                    println!("  exec {}", record.exec_digest.to_hex());
                    println!("  stdout {}", record.stdout_digest.to_hex());
                    println!("  stderr {}", record.stderr_digest.to_hex());
                    for artifact in &record.artifacts {
                        println!(
                            "  artifact {} {} ({} bytes)",
                            artifact.path,
                            artifact.digest.to_hex(),
                            artifact.bytes
                        );
                    }
                }
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

/// The `--json` form of a show result: the manifest digest,
/// its Merkle root, and every task record with the same
/// fields the text form prints (INV-CLI-2).
fn show_json(digest: &Digest, manifest: &verirun_core::manifest::Manifest) -> serde_json::Value {
    let tasks: Vec<serde_json::Value> = manifest
        .tasks
        .iter()
        .map(|record| {
            let artifacts: Vec<serde_json::Value> = record
                .artifacts
                .iter()
                .map(|artifact| {
                    serde_json::json!({
                        "path": artifact.path,
                        "digest": artifact.digest.to_hex(),
                        "bytes": artifact.bytes,
                        "executable": artifact.executable,
                    })
                })
                .collect();
            serde_json::json!({
                "task_id": record.task_id,
                "status": record.status.as_str(),
                "exit_code": record.exit_code,
                "exec_digest": record.exec_digest.to_hex(),
                "stdout": record.stdout_digest.to_hex(),
                "stderr": record.stderr_digest.to_hex(),
                "artifacts": artifacts,
            })
        })
        .collect();
    serde_json::json!({
        "manifest": digest.to_hex(),
        "merkle_root": manifest.merkle_root.to_hex(),
        "tasks": tasks,
    })
}

fn diff_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let (Some(first_text), Some(second_text), Some(cas)) = (
        sub.get_one::<String>("first"),
        sub.get_one::<String>("second"),
        sub.get_one::<PathBuf>("cas"),
    ) else {
        return 3;
    };
    let ignore_cache_status = sub.get_flag("ignore_cache_status");
    let first = match parse_digest(first_text) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    let second = match parse_digest(second_text) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    match verirun_cli::cmd_diff::diff_with_options(
        cas,
        &first,
        &second,
        DiffOptions {
            ignore_cache_status,
        },
    ) {
        Ok(outcome) => {
            if json {
                println!("{}", diff_json(&outcome));
            } else if outcome.differences.is_empty() {
                println!("runs are equivalent");
            } else {
                for detail in &outcome.details {
                    println!(
                        "task {}: {}",
                        detail.task_id,
                        difference_text(detail.difference)
                    );
                    print_task_detail_lines(detail);
                }
            }
            i32::from(!outcome.differences.is_empty())
        }
        Err(error) => fail(&error, json),
    }
}

fn short_hex(digest: &Digest) -> String {
    digest.to_hex().chars().take(12).collect()
}

fn print_task_detail_lines(detail: &TaskDiffDetail) {
    if detail.exec_digest_changed
        && let (Some(a), Some(b)) = (detail.first_exec_digest, detail.second_exec_digest)
    {
        println!("  exec_digest: {} -> {}", short_hex(&a), short_hex(&b));
    }
    if let TaskDifference::Changed(fields) = detail.difference {
        if fields.status
            && let (Some(a), Some(b)) = (detail.first_status, detail.second_status)
        {
            println!("  status: {} -> {}", a.as_str(), b.as_str());
        }
        for art in &detail.artifact_deltas {
            match art.kind {
                ArtifactDeltaKind::Added => {
                    println!(
                        "  artifact {}: added ({} bytes, {})",
                        art.path,
                        art.second_bytes.unwrap_or(0),
                        art.second_digest
                            .as_ref()
                            .map_or_else(String::new, short_hex)
                    );
                }
                ArtifactDeltaKind::Removed => {
                    println!(
                        "  artifact {}: removed ({} bytes, {})",
                        art.path,
                        art.first_bytes.unwrap_or(0),
                        art.first_digest
                            .as_ref()
                            .map_or_else(String::new, short_hex)
                    );
                }
                ArtifactDeltaKind::Changed => {
                    let b1 = art.first_bytes.unwrap_or(0);
                    let b2 = art.second_bytes.unwrap_or(0);
                    let delta = i128::from(b2) - i128::from(b1);
                    println!(
                        "  artifact {}: {} ({b1}B) -> {} ({b2}B, {delta:+}B)",
                        art.path,
                        art.first_digest
                            .as_ref()
                            .map_or_else(String::new, short_hex),
                        art.second_digest
                            .as_ref()
                            .map_or_else(String::new, short_hex),
                    );
                }
                ArtifactDeltaKind::MetadataChanged => {
                    println!(
                        "  artifact {}: executable {} -> {}",
                        art.path,
                        art.first_executable.unwrap_or(false),
                        art.second_executable.unwrap_or(false),
                    );
                }
            }
        }
    }
}

/// The text form of one task difference (section 9.4).
fn difference_text(difference: TaskDifference) -> String {
    match difference {
        TaskDifference::OnlyInFirst => "only in first".to_string(),
        TaskDifference::OnlyInSecond => "only in second".to_string(),
        TaskDifference::Changed(fields) => {
            let mut parts: Vec<&str> = Vec::new();
            if fields.status {
                parts.push("status");
            }
            if fields.exit_code {
                parts.push("exit code");
            }
            if fields.artifacts {
                parts.push("artifacts");
            }
            if fields.stdout {
                parts.push("stdout");
            }
            if fields.stderr {
                parts.push("stderr");
            }
            format!("changed ({})", parts.join(", "))
        }
    }
}

/// The `--json` form of a diff result.
fn diff_json(outcome: &verirun_cli::cmd_diff::DiffOutcome) -> serde_json::Value {
    let differences: Vec<serde_json::Value> = outcome
        .details
        .iter()
        .map(|detail| {
            let artifact_deltas: Vec<serde_json::Value> = detail
                .artifact_deltas
                .iter()
                .map(|art| {
                    let byte_delta = match (art.first_bytes, art.second_bytes) {
                        (Some(a), Some(b)) => Some(i128::from(b) - i128::from(a)),
                        (None, Some(b)) => Some(i128::from(b)),
                        (Some(a), None) => Some(-i128::from(a)),
                        (None, None) => None,
                    };
                    serde_json::json!({
                        "path": art.path,
                        "kind": art.kind.as_str(),
                        "first_digest": art.first_digest.map(|d| d.to_hex()),
                        "second_digest": art.second_digest.map(|d| d.to_hex()),
                        "first_bytes": art.first_bytes,
                        "second_bytes": art.second_bytes,
                        "byte_delta": byte_delta.and_then(|d| i64::try_from(d).ok()),
                    })
                })
                .collect();
            let exec_digest = serde_json::json!({
                "changed": detail.exec_digest_changed,
                "first": detail.first_exec_digest.map(|d| d.to_hex()),
                "second": detail.second_exec_digest.map(|d| d.to_hex()),
            });
            let status_delta = serde_json::json!({
                "first": detail.first_status.map(verirun_core::digest::TaskStatus::as_str),
                "second": detail.second_status.map(verirun_core::digest::TaskStatus::as_str),
            });
            match detail.difference {
                TaskDifference::OnlyInFirst => serde_json::json!({
                    "task_id": detail.task_id,
                    "kind": "only_in_first",
                    "exec_digest": exec_digest,
                    "status_delta": status_delta,
                    "artifact_deltas": artifact_deltas,
                }),
                TaskDifference::OnlyInSecond => serde_json::json!({
                    "task_id": detail.task_id,
                    "kind": "only_in_second",
                    "exec_digest": exec_digest,
                    "status_delta": status_delta,
                    "artifact_deltas": artifact_deltas,
                }),
                TaskDifference::Changed(fields) => serde_json::json!({
                    "task_id": detail.task_id,
                    "kind": "changed",
                    "fields": {
                        "status": fields.status,
                        "exit_code": fields.exit_code,
                        "artifacts": fields.artifacts,
                        "stdout": fields.stdout,
                        "stderr": fields.stderr,
                    },
                    "exec_digest": exec_digest,
                    "status_delta": status_delta,
                    "artifact_deltas": artifact_deltas,
                }),
            }
        })
        .collect();
    serde_json::json!({
        "first": outcome.first.to_hex(),
        "second": outcome.second.to_hex(),
        "equivalent": outcome.differences.is_empty(),
        "differences": differences,
    })
}

fn cat_command(sub: &clap::ArgMatches) -> i32 {
    let (Some(digest_text), Some(cas)) = (
        sub.get_one::<String>("digest"),
        sub.get_one::<PathBuf>("cas"),
    ) else {
        return 3;
    };
    let digest = match parse_digest(digest_text) {
        Ok(d) => d,
        Err(error) => return fail(&error, false),
    };
    let task = sub.get_one::<String>("task").map(String::as_str);
    let artifact = sub.get_one::<String>("artifact").map(String::as_str);
    let output = sub.get_one::<PathBuf>("output").map(PathBuf::as_path);
    let mut stdout_lock = io::stdout().lock();
    match verirun_cli::cmd_inspect::cat_to(cas, &digest, task, artifact, output, &mut stdout_lock) {
        Ok(_) => 0,
        Err(error) => fail(&error, false),
    }
}

fn logs_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let (Some(digest_text), Some(cas), Some(task_id), Some(stream_text)) = (
        sub.get_one::<String>("digest"),
        sub.get_one::<PathBuf>("cas"),
        sub.get_one::<String>("task"),
        sub.get_one::<String>("stream"),
    ) else {
        return 3;
    };
    let digest = match parse_digest(digest_text) {
        Ok(d) => d,
        Err(error) => return fail(&error, json),
    };
    let stream = match stream_text.parse::<LogStream>() {
        Ok(s) => s,
        Err(error) => return fail(&error, json),
    };
    if json {
        match verirun_cli::cmd_inspect::read_logs(cas, &digest, task_id, stream) {
            Ok(outcome) => {
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": outcome.manifest_digest.to_hex(),
                        "task_id": outcome.task_id,
                        "stream": outcome.stream.as_str(),
                        "stdout_digest": outcome.stdout_digest.to_hex(),
                        "stderr_digest": outcome.stderr_digest.to_hex(),
                        "stdout": outcome.stdout.as_deref().map(|b| String::from_utf8_lossy(b).into_owned()),
                        "stderr": outcome.stderr.as_deref().map(|b| String::from_utf8_lossy(b).into_owned()),
                    })
                );
                0
            }
            Err(error) => fail(&error, true),
        }
    } else {
        let mut stdout_lock = io::stdout().lock();
        match verirun_cli::cmd_inspect::logs_to(cas, &digest, task_id, stream, &mut stdout_lock) {
            Ok(_) => 0,
            Err(error) => fail(&error, false),
        }
    }
}

fn extract_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let (Some(digest_text), Some(cas), Some(out_dir)) = (
        sub.get_one::<String>("digest"),
        sub.get_one::<PathBuf>("cas"),
        sub.get_one::<PathBuf>("out"),
    ) else {
        return 3;
    };
    let digest = match parse_digest(digest_text) {
        Ok(d) => d,
        Err(error) => return fail(&error, json),
    };
    let task_filter = sub.get_one::<String>("task").map(String::as_str);
    let force = sub.get_flag("force");
    match verirun_cli::cmd_inspect::extract(cas, &digest, out_dir, task_filter, force) {
        Ok(outcome) => {
            if json {
                let files: Vec<serde_json::Value> = outcome
                    .files
                    .iter()
                    .map(|f| {
                        serde_json::json!({
                            "task_id": f.task_id,
                            "path": f.path,
                            "digest": f.digest.to_hex(),
                            "bytes": f.bytes,
                            "executable": f.executable,
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": outcome.manifest_digest.to_hex(),
                        "merkle_root": outcome.merkle_root.to_hex(),
                        "out_dir": outcome.out_dir.display().to_string(),
                        "extracted_files": files,
                        "total_bytes": outcome.total_bytes,
                    })
                );
            } else {
                println!(
                    "extracted {} file(s) ({} bytes) from {} to {}",
                    outcome.files.len(),
                    outcome.total_bytes,
                    outcome.manifest_digest.to_hex(),
                    outcome.out_dir.display()
                );
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn pin_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(text) = sub.get_one::<String>("digest") else {
        return 3;
    };
    let Some(cas) = sub.get_one::<PathBuf>("cas") else {
        return 3;
    };
    let digest = match parse_digest(text) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    match verirun_cli::cmd_pin::pin(cas, &digest) {
        Ok(manifest) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": digest.to_hex(),
                        "merkle_root": manifest.merkle_root.to_hex(),
                        "pinned": true,
                    })
                );
            } else {
                println!("pinned {}", digest.to_hex());
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn unpin_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(text) = sub.get_one::<String>("digest") else {
        return 3;
    };
    let Some(cas) = sub.get_one::<PathBuf>("cas") else {
        return 3;
    };
    let digest = match parse_digest(text) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    match verirun_cli::cmd_unpin::unpin(cas, &digest) {
        Ok(()) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": digest.to_hex(),
                        "pinned": false,
                    })
                );
            } else {
                println!("unpinned {}", digest.to_hex());
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn gc_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(cas) = sub.get_one::<PathBuf>("cas") else {
        return 3;
    };
    let grace_secs = sub.get_one::<u64>("grace_secs").copied().unwrap_or(3600);
    let dry_run = sub.get_flag("dry_run");
    match verirun_cli::cmd_gc::gc(cas, grace_secs, dry_run) {
        Ok(report) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "dry_run": report.dry_run,
                        "objects": report.objects,
                        "object_bytes": report.object_bytes,
                        "tmp_files": report.tmp_files,
                        "tmp_bytes": report.tmp_bytes,
                        "reachable": report.reachable,
                    })
                );
            } else if report.dry_run {
                println!(
                    "dry run: {} objects ({} bytes) and {} temporary files ({} bytes) would be swept; {} objects are reachable from pins",
                    report.objects,
                    report.object_bytes,
                    report.tmp_files,
                    report.tmp_bytes,
                    report.reachable
                );
            } else {
                println!(
                    "swept {} objects ({} bytes) and {} temporary files ({} bytes); {} objects are reachable from pins",
                    report.objects,
                    report.object_bytes,
                    report.tmp_files,
                    report.tmp_bytes,
                    report.reachable
                );
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn export_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let (Some(text), Some(cas), Some(output)) = (
        sub.get_one::<String>("digest"),
        sub.get_one::<PathBuf>("cas"),
        sub.get_one::<PathBuf>("output"),
    ) else {
        return 3;
    };
    let digest = match parse_digest(text) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    match verirun_cli::cmd_bundle::export(cas, &digest, output) {
        Ok(outcome) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": outcome.manifest_digest.to_hex(),
                        "merkle_root": outcome.merkle_root.to_hex(),
                        "blob_count": outcome.blob_count,
                        "bundle_bytes": outcome.bundle_bytes,
                        "output": output.display().to_string(),
                    })
                );
            } else {
                println!(
                    "exported {} ({} blobs, {} bytes) to {}",
                    outcome.manifest_digest.to_hex(),
                    outcome.blob_count,
                    outcome.bundle_bytes,
                    output.display()
                );
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn verify_bundle_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(bundle) = sub.get_one::<PathBuf>("bundle") else {
        return 3;
    };
    match verirun_cli::cmd_bundle::verify_bundle_summary(bundle) {
        Ok(verified) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": verified.manifest_digest.to_hex(),
                        "merkle_root": verified.manifest.merkle_root.to_hex(),
                        "blob_count": verified.blob_count,
                        "verified": true,
                    })
                );
            } else {
                println!(
                    "verified bundle {} (merkle root {}, {} blobs)",
                    verified.manifest_digest.to_hex(),
                    verified.manifest.merkle_root.to_hex(),
                    verified.blob_count
                );
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn import_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let (Some(bundle), Some(cas)) = (
        sub.get_one::<PathBuf>("bundle"),
        sub.get_one::<PathBuf>("cas"),
    ) else {
        return 3;
    };
    let pin = sub.get_flag("pin");
    match verirun_cli::cmd_bundle::import(bundle, cas, pin) {
        Ok(outcome) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": outcome.manifest_digest.to_hex(),
                        "merkle_root": outcome.merkle_root.to_hex(),
                        "blob_count": outcome.blob_count,
                        "pinned": outcome.pinned,
                    })
                );
            } else {
                println!(
                    "imported {} (merkle root {}, {} blobs, pinned={})",
                    outcome.manifest_digest.to_hex(),
                    outcome.merkle_root.to_hex(),
                    outcome.blob_count,
                    outcome.pinned
                );
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn attest_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let (Some(raw_digest), Some(cas)) = (
        sub.get_one::<String>("digest"),
        sub.get_one::<PathBuf>("cas"),
    ) else {
        return 3;
    };
    let digest = match parse_digest(raw_digest) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    let builder_id = sub.get_one::<String>("builder_id").map(String::as_str);
    let dsse = sub.get_flag("dsse");
    let output = sub.get_one::<PathBuf>("output");
    match verirun_cli::cmd_attest::attest(cas, &digest, builder_id, dsse) {
        Ok(outcome) => {
            if let Some(path) = output {
                if let Err(source) = std::fs::write(path, &outcome.document_bytes) {
                    return fail(
                        &CliError::InputIo {
                            path: path.clone(),
                            source,
                        },
                        json,
                    );
                }
                if json {
                    println!(
                        "{}",
                        serde_json::json!({
                            "manifest": outcome.manifest_digest.to_hex(),
                            "format": outcome.format,
                            "builder_id": outcome.builder_id,
                            "subject_count": outcome.subject_count,
                            "output": path.display().to_string(),
                        })
                    );
                } else {
                    println!(
                        "wrote {} attestation ({} subjects) to {}",
                        outcome.format,
                        outcome.subject_count,
                        path.display()
                    );
                }
            } else if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "manifest": outcome.manifest_digest.to_hex(),
                        "format": outcome.format,
                        "builder_id": outcome.builder_id,
                        "subject_count": outcome.subject_count,
                        "attestation": outcome.document,
                    })
                );
            } else {
                println!("{}", String::from_utf8_lossy(&outcome.document_bytes));
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn explain_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let (Some(spec), Some(cas), Some(raw_against)) = (
        sub.get_one::<PathBuf>("run_file"),
        sub.get_one::<PathBuf>("cas"),
        sub.get_one::<String>("against"),
    ) else {
        return 3;
    };
    let against = match parse_digest(raw_against) {
        Ok(digest) => digest,
        Err(error) => return fail(&error, json),
    };
    let mut bindings: Vec<(NormalizedPath, PathBuf)> = Vec::new();
    if let Some(raw_inputs) = sub.get_many::<String>("inputs") {
        for raw in raw_inputs {
            match verirun_cli::cmd_run::parse_input_binding(raw) {
                Ok(pair) => bindings.push(pair),
                Err(error) => return fail(&error, json),
            }
        }
    }
    match verirun_cli::cmd_explain::explain(spec, cas, &against, &bindings) {
        Ok(outcome) => {
            if json {
                let tasks: Vec<serde_json::Value> = outcome
                    .tasks
                    .iter()
                    .map(|task| {
                        serde_json::json!({
                            "task_id": task.task_id,
                            "disposition": task.disposition,
                            "reason": task.reason,
                            "predicted_exec_digest": task.predicted_exec_digest.map(|d| d.to_hex()),
                            "baseline_exec_digest": task.baseline_exec_digest.map(|d| d.to_hex()),
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::json!({
                        "against": outcome.against.to_hex(),
                        "tasks": tasks,
                        "removed_tasks": outcome.removed_tasks,
                    })
                );
            } else {
                println!("against {}", outcome.against.to_hex());
                for task in &outcome.tasks {
                    println!("  {}: {} ({})", task.task_id, task.disposition, task.reason);
                }
                if !outcome.removed_tasks.is_empty() {
                    println!("removed: {}", outcome.removed_tasks.join(", "));
                }
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}

fn graph_command(sub: &clap::ArgMatches, json: bool) -> i32 {
    let Some(spec) = sub.get_one::<PathBuf>("run_file") else {
        return 3;
    };
    let format = match sub.get_one::<String>("format") {
        Some(raw) => match raw.parse::<verirun_cli::cmd_graph::GraphFormat>() {
            Ok(fmt) => fmt,
            Err(error) => return fail(&error, json),
        },
        None => verirun_cli::cmd_graph::GraphFormat::Mermaid,
    };
    match verirun_cli::cmd_graph::render_graph(spec, format) {
        Ok(outcome) => {
            if json {
                let edges: Vec<serde_json::Value> = outcome
                    .edges
                    .iter()
                    .map(|edge| {
                        serde_json::json!({
                            "from": edge.from,
                            "to": edge.to,
                            "artifacts": edge.artifacts,
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::json!({
                        "format": outcome.format.as_str(),
                        "order": outcome.order,
                        "edges": edges,
                        "graph": outcome.graph,
                    })
                );
            } else {
                print!("{}", outcome.graph);
            }
            0
        }
        Err(error) => fail(&error, json),
    }
}
