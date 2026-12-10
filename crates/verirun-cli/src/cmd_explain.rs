//! The `explain` command: compares a run spec and input bindings against a
//! baseline manifest in an existing CAS without executing tasks or writing blobs.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufReader, Read as _};
use std::path::{Path, PathBuf};

use verirun_core::digest::{self, Digest, DomainTag, TaskStatus};
use verirun_core::manifest::TaskRecord;
use verirun_core::paths::NormalizedPath;
use verirun_store::cas_fs::Cas;
use verirun_store::error::RunError;
use verirun_store::runner::FIXED_ENV;
use verirun_store::scheduler::has_valid_cache_entry;
use verirun_store::sha256::Sha256Factory;

use crate::{CliError, verify_manifest};

/// Predicted cache disposition for one task returned by [`explain`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainTask {
    /// Task identifier.
    pub task_id: String,
    /// Disposition token (`cache_hit`, `spec_or_input_changed`, `upstream_changed`,
    /// `new_task`, or `uncached_same_digest`).
    pub disposition: &'static str,
    /// Human-readable reason explaining the disposition.
    pub reason: String,
    /// Predicted execution digest when all declared inputs could be resolved cleanly.
    pub predicted_exec_digest: Option<Digest>,
    /// Execution digest recorded in `--against` when the task existed in the baseline.
    pub baseline_exec_digest: Option<Digest>,
}

/// Complete explanation returned by [`explain`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainOutcome {
    /// Baseline manifest digest named by `--against`.
    pub against: Digest,
    /// Per-task explanations in deterministic topological order.
    pub tasks: Vec<ExplainTask>,
    /// Sorted task ids present in `--against` but removed from the run spec.
    pub removed_tasks: Vec<String>,
}

/// Inspects `spec_path` with `input_bindings` against the baseline manifest
/// `against` inside `cas_root` without mutating the store or spawning tasks.
///
/// # Errors
///
/// Returns [`CliError`] with exit code `3` for invalid spec, DAG, missing input,
/// or unreadable bound input files, and exit code `2` when the store or
/// baseline manifest fails verification.
///
/// # Panics
///
/// Never panics in the implementation.
#[allow(
    clippy::too_many_lines,
    reason = "single topologically ordered explanation pass over the DAG"
)]
pub fn explain(
    spec_path: &Path,
    cas_root: &Path,
    against: &Digest,
    input_bindings: &[(NormalizedPath, PathBuf)],
) -> Result<ExplainOutcome, CliError> {
    let dag = crate::spec_io::load_run_spec(spec_path)?;

    let mut seen_paths: BTreeSet<&NormalizedPath> = BTreeSet::new();
    let mut staged_files: Vec<(NormalizedPath, File)> = Vec::with_capacity(input_bindings.len());
    for (rel_path, host_path) in input_bindings {
        if !seen_paths.insert(rel_path) {
            return Err(CliError::Argument {
                detail: format!("duplicate --input binding for path {rel_path:?}"),
            });
        }
        let file = File::open(host_path).map_err(|source| CliError::InputIo {
            path: host_path.clone(),
            source,
        })?;
        let metadata = file.metadata().map_err(|source| CliError::InputIo {
            path: host_path.clone(),
            source,
        })?;
        if !metadata.is_file() {
            return Err(CliError::InputIo {
                path: host_path.clone(),
                source: std::io::Error::other("bound input is not a regular file"),
            });
        }
        staged_files.push((rel_path.clone(), file));
    }

    let bound_digests = compute_bound_digests(staged_files)?;
    let producers = map_producers(&dag);
    let transitive = map_transitive(&dag);

    for task_id in &dag.order {
        for path in &dag.inputs[task_id] {
            let produced_upstream = producers
                .get(path)
                .is_some_and(|p| transitive[task_id.as_str()].contains(p));
            if !produced_upstream && !bound_digests.contains_key(path.as_str()) {
                return Err(CliError::Run {
                    source: RunError::MissingInput {
                        task_id: task_id.clone(),
                        path: path.to_string(),
                    },
                });
            }
        }
    }

    let cas = Cas::open_existing(cas_root)?;
    let baseline = verify_manifest(&cas, against)?;
    let baseline_map: BTreeMap<&str, &TaskRecord> = baseline
        .tasks
        .iter()
        .map(|rec| (rec.task_id.as_str(), rec))
        .collect();

    let mut task_reports: Vec<ExplainTask> = Vec::with_capacity(dag.order.len());
    let mut usable_baseline_outputs: BTreeMap<&str, bool> = BTreeMap::new();

    for task_id in &dag.order {
        let base_rec = baseline_map.get(task_id.as_str()).copied();
        let mut blocking_upstreams: Vec<String> = Vec::new();
        for dep in &dag.dependencies[task_id] {
            if !usable_baseline_outputs
                .get(dep.as_str())
                .copied()
                .unwrap_or(false)
            {
                blocking_upstreams.push(dep.clone());
            }
        }

        if !blocking_upstreams.is_empty() {
            usable_baseline_outputs.insert(task_id.as_str(), false);
            let disposition = if base_rec.is_none() {
                "new_task"
            } else {
                "upstream_changed"
            };
            let reason = if base_rec.is_none() {
                format!(
                    "task is new; upstream dependency {} also changed or is uncached",
                    blocking_upstreams.join(", ")
                )
            } else {
                format!(
                    "upstream dependency {} changed or was not a verified cache hit",
                    blocking_upstreams.join(", ")
                )
            };
            task_reports.push(ExplainTask {
                task_id: task_id.clone(),
                disposition,
                reason,
                predicted_exec_digest: None,
                baseline_exec_digest: base_rec.map(|r| r.exec_digest),
            });
            continue;
        }

        let mut framed_inputs: Vec<(String, Digest)> =
            Vec::with_capacity(dag.inputs[task_id].len());
        let mut unresolved_artifact = false;
        for path in &dag.inputs[task_id] {
            let content_digest = match producers.get(path) {
                Some(producer) if transitive[task_id.as_str()].contains(producer) => {
                    let Some(prod_rec) = baseline_map.get(*producer).copied() else {
                        unresolved_artifact = true;
                        break;
                    };
                    let Some(art) = prod_rec.artifacts.iter().find(|a| a.path == path.as_str())
                    else {
                        unresolved_artifact = true;
                        break;
                    };
                    art.digest
                }
                _ => bound_digests[path.as_str()],
            };
            framed_inputs.push((
                path.to_string(),
                digest::input_digest(&Sha256Factory, path.as_str(), &content_digest),
            ));
        }

        if unresolved_artifact {
            usable_baseline_outputs.insert(task_id.as_str(), false);
            task_reports.push(ExplainTask {
                task_id: task_id.clone(),
                disposition: "upstream_changed",
                reason: "upstream producer lacks declared output in baseline manifest".to_string(),
                predicted_exec_digest: None,
                baseline_exec_digest: base_rec.map(|r| r.exec_digest),
            });
            continue;
        }

        let spec = &dag.tasks[task_id];
        let env_pairs: Vec<(String, String)> = spec
            .env
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .chain(
                FIXED_ENV
                    .iter()
                    .map(|(k, v)| ((*k).to_string(), (*v).to_string())),
            )
            .collect();
        let env_dig = digest::env_digest(&Sha256Factory, &env_pairs);
        let outputs: Vec<String> = dag.outputs[task_id]
            .iter()
            .map(ToString::to_string)
            .collect();
        let pred_exec = digest::exec_digest(
            &Sha256Factory,
            &spec.executable,
            &spec.args,
            &env_dig,
            &framed_inputs,
            &outputs,
        );
        let cache_valid = has_valid_cache_entry(&cas, &pred_exec, &outputs)?;

        let (disposition, reason, outputs_reusable) = match base_rec {
            None => (
                "new_task",
                if cache_valid {
                    "task is absent from baseline manifest (matching by-exec cache entry exists in CAS)"
                        .to_string()
                } else {
                    "task is absent from baseline manifest".to_string()
                },
                false,
            ),
            Some(rec) if rec.exec_digest != pred_exec => (
                "spec_or_input_changed",
                "predicted exec_digest differs from baseline (spec, env, outputs, or bound inputs changed)"
                    .to_string(),
                false,
            ),
            Some(rec) => {
                let base_succeeded =
                    matches!(rec.status, TaskStatus::Succeeded | TaskStatus::Cached);
                if cache_valid && base_succeeded {
                    (
                        "cache_hit",
                        "predicted exec_digest matches baseline and verified by-exec cache entry exists"
                            .to_string(),
                        true,
                    )
                } else {
                    (
                        "uncached_same_digest",
                        "exec_digest matches baseline but no valid by-exec cache entry covers it"
                            .to_string(),
                        false,
                    )
                }
            }
        };

        usable_baseline_outputs.insert(task_id.as_str(), outputs_reusable);
        task_reports.push(ExplainTask {
            task_id: task_id.clone(),
            disposition,
            reason,
            predicted_exec_digest: Some(pred_exec),
            baseline_exec_digest: base_rec.map(|r| r.exec_digest),
        });
    }

    let removed_tasks: Vec<String> = baseline
        .tasks
        .iter()
        .map(|r| &r.task_id)
        .filter(|tid| !dag.tasks.contains_key(tid.as_str()))
        .cloned()
        .collect();

    Ok(ExplainOutcome {
        against: *against,
        tasks: task_reports,
        removed_tasks,
    })
}

fn compute_bound_digests(
    files: Vec<(NormalizedPath, File)>,
) -> Result<BTreeMap<String, Digest>, CliError> {
    let mut digests = BTreeMap::new();
    let mut buf = vec![0_u8; 65_536];
    for (rel_path, file) in files {
        let mut reader = BufReader::new(file);
        let mut hasher = digest::begin(&Sha256Factory, DomainTag::Blob);
        loop {
            let read = reader.read(&mut buf).map_err(|source| CliError::InputIo {
                path: PathBuf::from(rel_path.as_str()),
                source,
            })?;
            if read == 0 {
                break;
            }
            hasher.update(&buf[..read]);
        }
        digests.insert(rel_path.as_str().to_string(), hasher.finalize());
    }
    Ok(digests)
}

fn map_producers(dag: &verirun_core::dag::ValidatedDag) -> BTreeMap<&NormalizedPath, &str> {
    let mut producers = BTreeMap::new();
    for (task_id, outputs) in &dag.outputs {
        for path in outputs {
            producers.insert(path, task_id.as_str());
        }
    }
    producers
}

fn map_transitive(dag: &verirun_core::dag::ValidatedDag) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut transitive: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for task_id in &dag.order {
        let mut set: BTreeSet<&str> = BTreeSet::new();
        for dep in &dag.dependencies[task_id] {
            set.insert(dep.as_str());
            if let Some(sub) = transitive.get(dep.as_str()) {
                set.extend(sub.iter().copied());
            }
        }
        transitive.insert(task_id.as_str(), set);
    }
    transitive
}
