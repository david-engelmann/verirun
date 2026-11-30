//! Hermetic subprocess execution (docs/ARCHITECTURE.md section 8).
//!
//! The runner owns everything about one task's process: building
//! its environment from nothing, materializing its inputs with
//! verification during the copy, resolving its executable,
//! spawning it with two concurrent drain threads that stream its
//! output into the store as raw bytes, enforcing its timeout, and
//! collecting exactly its declared outputs under the component
//! walk of section 8.4.
//!
//! Process control goes through the `verirun_platform` seam, a
//! process group on Unix and a job object on Windows, so the
//! runner's own code is platform-independent apart from the
//! spawn configuration and the executable rules, which differ
//! by platform and are fenced where they differ.
//!
//! Outcomes that belong to the task (a nonzero exit, death by
//! signal, a spawn failure, a missing or linked or non-regular
//! output) are reported in [`TaskExecution`], never as errors.
//! [`RunError`] is reserved for what aborts a run: store failures,
//! including the corrupted input blob that materialization finds
//! before the task starts (INV-SBX-5).

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use verirun_core::cas::STREAM_BUFFER_BYTES;
use verirun_core::dag::TaskSpec;
use verirun_core::digest::Digest;
use verirun_core::manifest::ArtifactRecord;
use verirun_core::paths::{NormalizedPath, validate_path};

use crate::cas_fs::Cas;
use crate::error::{RunError, StoreError, StoreStep};

/// How long output collection may run past a task's deadline
/// while the drain threads finish. After a group kill the pipes
/// close at once and the drains report in milliseconds; the
/// grace exists only for a kill that somehow missed a
/// pipe-holding grandchild. When it expires, the affected
/// stream is cut: the drain finalizes the store object from the
/// bytes delivered by then, which are an exact prefix of the
/// stream, and the deadline stays a hard bound on the task's
/// wall time.
const DRAIN_GRACE: Duration = Duration::from_secs(10);

/// The fixed default environment pairs of section 8.1, sorted by
/// key.
///
/// A spec that declares any of these keys is rejected at
/// validation (INV-DAG-6); the runner sets them unconditionally,
/// because fixed means fixed (INV-RUN-2).
pub const FIXED_ENV: [(&str, &str); 3] =
    [("LC_ALL", "C"), ("SOURCE_DATE_EPOCH", "0"), ("TZ", "UTC")];

/// The raw outcome of one task's execution, before the scheduler
/// assigns a status.
///
/// `exit_code` is absent when the child died by signal, when it
/// was killed at its deadline, and when it never spawned.
/// `artifacts` is empty unless the child exited with code 0 and
/// collection succeeded; a task that fails keeps none of its
/// outputs. `failure_detail` explains a task-level failure that
/// the exit code alone cannot: an unresolvable executable, a
/// spawn failure, a missing or linked or non-regular output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskExecution {
    /// The child exit code, when the child exited with one.
    pub exit_code: Option<i32>,
    /// Whether the deadline fired and the child was killed.
    pub timed_out: bool,
    /// The blob digest of the captured stdout stream. The empty
    /// blob digest when the child never spawned.
    pub stdout_digest: Digest,
    /// The blob digest of the captured stderr stream.
    pub stderr_digest: Digest,
    /// The collected artifacts, sorted by path.
    pub artifacts: Vec<ArtifactRecord>,
    /// A human-readable account of a task-level failure.
    pub failure_detail: Option<String>,
}

/// The executor for one store. Holds the `PATH` snapshot taken at
/// construction, which bare executable names resolve against
/// (section 8.2). The snapshot is a host detail and enters no
/// digest.
pub struct Runner<'a> {
    cas: &'a Cas,
    path_dirs: Vec<PathBuf>,
    /// The executable extensions a bare name resolves through,
    /// snapshotted from `PATHEXT` at construction (section 8.2's
    /// Windows rule). Windows only.
    #[cfg(windows)]
    path_exts: Vec<String>,
}

impl<'a> Runner<'a> {
    /// Creates a runner over `cas`, snapshotting the current
    /// process `PATH` for bare name resolution.
    #[must_use]
    pub fn new(cas: &'a Cas) -> Self {
        let path_dirs = std::env::var_os("PATH")
            .map(|value| std::env::split_paths(&value).collect())
            .unwrap_or_default();
        #[cfg(windows)]
        let path_exts = snapshot_path_exts();
        Self {
            cas,
            path_dirs,
            #[cfg(windows)]
            path_exts,
        }
    }

    /// Builds the child's full environment, sorted by key: the
    /// declared pairs, the fixed defaults of [`FIXED_ENV`], and
    /// `TMPDIR` naming the task's private temporary directory
    /// inside its sandbox. Nothing else is present (INV-RUN-1).
    /// `TMPDIR` is host-specific, so it is excluded from the
    /// environment digest (section 5.3); this list is the spawn
    /// environment, not the digest input.
    ///
    /// # Panics
    ///
    /// Never panics in the store implementation.
    #[must_use]
    pub fn build_environment(
        declared: &BTreeMap<String, String>,
        tmpdir: &Path,
    ) -> Vec<(String, String)> {
        let mut env: BTreeMap<String, String> = BTreeMap::new();
        for (key, value) in declared {
            env.insert(key.clone(), value.clone());
        }
        for (key, value) in FIXED_ENV {
            env.insert((*key).to_string(), (*value).to_string());
        }
        env.insert("TMPDIR".to_string(), tmpdir.to_string_lossy().into_owned());
        env.into_iter().collect()
    }

    /// Resolves the executable string of section 8.2. A string
    /// containing a path separator is interpreted relative to
    /// `sandbox` and must pass the path rules of section 8.4. A
    /// bare name is resolved against the `PATH` snapshot.
    ///
    /// # Errors
    ///
    /// Returns a failure detail string when the string names no
    /// executable file: resolution failure is a task outcome, so
    /// it is reported as text for [`TaskExecution::failure_detail`],
    /// not as a [`RunError`].
    ///
    /// # Panics
    ///
    /// Never panics in the store implementation.
    pub fn resolve_executable(&self, executable: &str, sandbox: &Path) -> Result<PathBuf, String> {
        if executable.contains('/') || executable.contains('\\') {
            let normalized = validate_path(executable).map_err(|source| {
                format!("executable {executable:?} is not a valid sandbox-relative path: {source}")
            })?;
            let candidate = sandbox.join(normalized.as_str());
            if is_executable_file(&candidate) {
                Ok(candidate)
            } else {
                Err(format!(
                    "executable {executable:?} names no executable file inside the sandbox"
                ))
            }
        } else {
            for candidate in self.bare_candidates(executable) {
                if is_executable_file(&candidate) {
                    return Ok(candidate);
                }
            }
            Err(format!(
                "executable {executable:?} was not found on the runner's PATH snapshot"
            ))
        }
    }

    /// The candidate paths a bare name resolves through, in
    /// order: each `PATH` directory holding the name itself on
    /// Unix, and each `PATH` directory holding the name with
    /// each `PATHEXT` extension on Windows, matching how the
    /// host's own command resolution searches. A Windows name
    /// that already carries an extension is tried as written.
    fn bare_candidates(&self, executable: &str) -> Vec<PathBuf> {
        #[cfg(unix)]
        {
            self.path_dirs
                .iter()
                .map(|dir| dir.join(executable))
                .collect()
        }
        #[cfg(windows)]
        {
            let mut candidates = Vec::new();
            if executable.contains('.') {
                candidates.extend(self.path_dirs.iter().map(|dir| dir.join(executable)));
            } else {
                for dir in &self.path_dirs {
                    for ext in &self.path_exts {
                        candidates.push(dir.join(format!("{executable}.{ext}")));
                    }
                }
            }
            candidates
        }
    }

    /// Executes one task in `sandbox`, clearing whatever a
    /// previous execution left there and then creating the
    /// sandbox and its `inputs`, `outputs`, and `tmp` areas.
    /// The sandbox starts empty for every execution, so every
    /// collected artifact was written by the execution the
    /// record describes (INV-SBX-6).
    ///
    /// `inputs` pairs each normalized declared input path with the
    /// blob digest to materialize. Materialization copies through
    /// the store's verified read, walking every destination
    /// component for symlinks before writing any bytes
    /// (section 8.4 rule 5).
    ///
    /// # Errors
    ///
    /// Returns [`RunError`] when the store fails, including the
    /// integrity failure a corrupted input blob raises; the task
    /// is then never spawned and the whole run aborts
    /// (INV-SBX-5). Task-level failures are returned inside
    /// [`TaskExecution`], not as errors.
    ///
    /// # Panics
    ///
    /// Never panics in the store implementation.
    pub fn execute(
        &self,
        task: &TaskSpec,
        inputs: &[(NormalizedPath, Digest)],
        sandbox: &Path,
    ) -> Result<TaskExecution, RunError> {
        let (inputs_dir, outputs_dir, tmp_dir) = match prepare_sandbox(sandbox) {
            Ok(dirs) => dirs,
            Err(detail) => return self.unspawned(detail),
        };

        // Materialize inputs through the store's verified read
        // before anything spawns. A corrupted blob aborts the run
        // from here (INV-SBX-5); a sandbox-side path problem fails
        // only this task.
        for (path, digest) in inputs {
            match self.materialize(&inputs_dir, path, digest) {
                Ok(()) => {}
                Err(PrepFailure::Run(error)) => return Err(error),
                Err(PrepFailure::Task(detail)) => return self.unspawned(detail),
            }
        }

        let resolved = match self.resolve_executable(&task.executable, sandbox) {
            Ok(path) => path,
            Err(detail) => return self.unspawned(detail),
        };

        let environment = Self::build_environment(&task.env, &tmp_dir);
        let mut command = Command::new(&resolved);
        // The child leads its own process group on Unix and is
        // assigned to a job object on Windows, so the deadline
        // can kill the whole tree: a child that forks (the shell
        // running a sleeper, a build spawning a daemon) would
        // otherwise leave grandchildren holding the output pipes
        // open long past the kill, and the drains could not
        // finish (INV-RUN-4).
        #[cfg(unix)]
        command.process_group(0);
        command
            .args(&task.args)
            .env_clear()
            .envs(environment)
            .current_dir(sandbox)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(source) => {
                return self.unspawned(format!("spawning {} failed: {source}", resolved.display()));
            }
        };
        // The child joins its process group before anything else
        // runs. A child that could not be grouped is a child the
        // deadline cannot kill as a tree, so it is killed at once
        // and reported as a spawn failure.
        let mut group = match group_child(&mut child, &resolved) {
            Ok(group) => group,
            Err(detail) => return self.unspawned(detail),
        };
        let stdout_pipe = child.stdout.take().expect("stdout was piped");
        let stderr_pipe = child.stderr.take().expect("stderr was piped");

        // Each pipe is owned by a detached reader thread that
        // forwards chunks over a channel; a scoped drain thread
        // streams each channel into the store through
        // `put_stream` while this thread supervises the child.
        // Neither stream is ever drained sequentially, so a child
        // cannot deadlock on a full pipe (INV-RUN-3). The channel
        // seam is also what bounds a timed-out task whose pipes
        // a grandchild still holds: the drain's reader can be
        // told to report end of stream at the grace bound, which
        // finalizes the store object from the bytes delivered by
        // then (see `collect_stream`).
        let (stdout_chunks, stdout_cutoff) = spawn_pipe_reader(stdout_pipe);
        let (stderr_chunks, stderr_cutoff) = spawn_pipe_reader(stderr_pipe);
        let (stdout_report_tx, stdout_report_rx) = mpsc::channel();
        let (stderr_report_tx, stderr_report_rx) = mpsc::channel();
        let cas = self.cas;
        let stdout_reader_cutoff = stdout_cutoff.clone();
        let stderr_reader_cutoff = stderr_cutoff.clone();
        let (supervision, stdout_collected, stderr_collected) = std::thread::scope(|scope| {
            scope.spawn(move || {
                let reader = ChannelReader::new(stdout_chunks, stdout_reader_cutoff);
                let _ = stdout_report_tx.send(cas.put_stream(reader));
            });
            scope.spawn(move || {
                let reader = ChannelReader::new(stderr_chunks, stderr_reader_cutoff);
                let _ = stderr_report_tx.send(cas.put_stream(reader));
            });
            let supervision = supervise(&mut child, &group, task.timeout_ms);
            // The leader is reaped, or stands unreaped under a
            // pid no other group can take while the child is
            // held, and the timeout path already sent its
            // termination, so the group is disarmed before the
            // drain waits that follow: a recorded group id must
            // not outlive its group across a wait an escaped
            // pipe holder can stretch without bound.
            group.disarm();
            let stdout_collected = collect_stream(
                &stdout_report_rx,
                supervision.timed_out,
                &stdout_cutoff,
                sandbox,
            );
            let stderr_collected = collect_stream(
                &stderr_report_rx,
                supervision.timed_out,
                &stderr_cutoff,
                sandbox,
            );
            (supervision, stdout_collected, stderr_collected)
        });
        let (stdout_digest, stdout_cut) = stdout_collected?;
        let (stderr_digest, stderr_cut) = stderr_collected?;
        let mut detail = supervision.detail;
        if stdout_cut || stderr_cut {
            let note = "a stream was cut at the drain grace after the deadline; \
                        its digest covers the bytes delivered by then";
            detail = Some(detail.map_or_else(
                || note.to_string(),
                |existing| format!("{existing}; {note}"),
            ));
        }

        let mut execution = TaskExecution {
            exit_code: supervision.exit_code,
            timed_out: supervision.timed_out,
            stdout_digest,
            stderr_digest,
            artifacts: Vec::new(),
            failure_detail: detail,
        };
        if supervision.exit_code == Some(0) && !supervision.timed_out {
            match self.collect(task, &outputs_dir) {
                Ok(artifacts) => execution.artifacts = artifacts,
                Err(PrepFailure::Run(error)) => return Err(error),
                Err(PrepFailure::Task(detail)) => execution.failure_detail = Some(detail),
            }
        }
        Ok(execution)
    }

    /// The execution record of a task that never spawned: no exit
    /// code, both streams the empty blob, no artifacts, and the
    /// reason in `failure_detail`.
    fn unspawned(&self, detail: String) -> Result<TaskExecution, RunError> {
        let empty = self.cas.put_bytes(b"")?;
        Ok(TaskExecution {
            exit_code: None,
            timed_out: false,
            stdout_digest: empty,
            stderr_digest: empty,
            artifacts: Vec::new(),
            failure_detail: Some(detail),
        })
    }

    /// Copies one input blob into the inputs area through the
    /// store's verified read, after walking the destination
    /// components under section 8.4 rule 5.
    fn materialize(
        &self,
        inputs_dir: &Path,
        path: &NormalizedPath,
        digest: &Digest,
    ) -> Result<(), PrepFailure> {
        create_parent_dirs(inputs_dir, path)?;
        let destination = inputs_dir.join(path.as_str());
        if let Ok(metadata) = fs::symlink_metadata(&destination)
            && metadata.file_type().is_symlink()
        {
            return Err(PrepFailure::Task(format!(
                "input destination {} is a symbolic link",
                destination.display()
            )));
        }
        let mut file = fs::File::create(&destination).map_err(|source| {
            PrepFailure::Task(format!(
                "creating input file {} failed: {source}",
                destination.display()
            ))
        })?;
        self.cas
            .copy_to(digest, &mut file)
            .map_err(|source| PrepFailure::Run(RunError::from(source)))?;
        Ok(())
    }

    /// Collects exactly the declared outputs of a task that exited
    /// with code 0, in normalized path order. Each output is
    /// opened by handle relative traversal under section 8.4
    /// rules 1 to 4, so the file the store reads is the file the
    /// traversal checked.
    fn collect(
        &self,
        task: &TaskSpec,
        outputs_dir: &Path,
    ) -> Result<Vec<ArtifactRecord>, PrepFailure> {
        let mut declared: Vec<NormalizedPath> = Vec::with_capacity(task.outputs.len());
        for output in &task.outputs {
            let normalized = validate_path(output).map_err(|source| {
                PrepFailure::Task(format!(
                    "declared output {output:?} fails the path rules: {source}"
                ))
            })?;
            declared.push(normalized);
        }
        declared.sort();
        declared.dedup();

        let mut artifacts = Vec::with_capacity(declared.len());
        for output in &declared {
            let candidate = outputs_dir.join(output.as_str());
            let (file, metadata) = open_output(outputs_dir, output)?;
            let (digest, bytes) = self
                .cas
                .put_stream_sized(&file)
                .map_err(|source| PrepFailure::Run(RunError::from(source)))?;
            artifacts.push(ArtifactRecord {
                path: output.to_string(),
                digest,
                bytes,
                executable: artifact_executable(&candidate, &metadata),
            });
        }
        Ok(artifacts)
    }
}

/// Spawns the detached reader thread for one pipe. The thread
/// forwards the pipe's bytes over a channel in read-sized chunks
/// and exits at end of stream or when the receiving side is gone
/// (which is how a cut stream releases it). A read error is
/// forwarded as the channel's last item before the thread exits,
/// so the drain side surfaces it from its store operation
/// instead of finalizing a truncated capture as if the stream
/// had ended cleanly. The returned flag is the stream's cutoff:
/// setting it makes the drain side report end of stream at the
/// next read, finalizing the store object from the bytes
/// delivered by then.
fn spawn_pipe_reader(
    mut pipe: impl Read + Send + 'static,
) -> (
    mpsc::Receiver<io::Result<Vec<u8>>>,
    std::sync::Arc<AtomicBool>,
) {
    let (sender, receiver) = mpsc::channel();
    let cutoff = std::sync::Arc::new(AtomicBool::new(false));
    std::thread::spawn(move || {
        let mut buffer = vec![0_u8; STREAM_BUFFER_BYTES];
        loop {
            match pipe.read(&mut buffer) {
                Ok(0) => break,
                Ok(read) => {
                    if sender.send(Ok(buffer[..read].to_vec())).is_err() {
                        break;
                    }
                }
                Err(source) => {
                    let _ = sender.send(Err(source));
                    break;
                }
            }
        }
    });
    (receiver, cutoff)
}

/// A [`Read`] over a pipe reader's channel, for `put_stream`.
///
/// Reads block while the stream is live. End of stream is
/// reported when the reader thread ends (the pipe closed) or
/// when the cutoff flag is set, whichever comes first; bytes
/// already delivered are always delivered first, so a cut
/// stream is an exact prefix of the full stream. A read error
/// the reader thread forwarded is returned once the delivered
/// bytes are served, unless the cutoff fired first: a cut
/// stream still finalizes as a prefix, exactly as before.
struct ChannelReader {
    /// The chunk channel from the pipe reader thread.
    receiver: mpsc::Receiver<io::Result<Vec<u8>>>,
    /// The chunk currently being served.
    pending: Vec<u8>,
    /// How much of `pending` has been served.
    offset: usize,
    /// A read error forwarded by the reader thread, returned
    /// once the delivered bytes are served.
    failed: Option<io::Error>,
    /// The cutoff flag shared with `collect_stream`.
    cutoff: std::sync::Arc<AtomicBool>,
    /// How long to wait on the channel before re-checking the
    /// cutoff. Backs off while the stream is idle, from 5
    /// milliseconds up to a 100 millisecond cap, and resets
    /// whenever a chunk or an error arrives (audit finding
    /// F15). The cap is one percent of the drain grace the
    /// cutoff serves, so the extra cut latency is immaterial.
    poll: Duration,
}

impl ChannelReader {
    /// Creates a reader over `receiver`, cut short when
    /// `cutoff` is set.
    const fn new(
        receiver: mpsc::Receiver<io::Result<Vec<u8>>>,
        cutoff: std::sync::Arc<AtomicBool>,
    ) -> Self {
        Self {
            receiver,
            pending: Vec::new(),
            offset: 0,
            failed: None,
            cutoff,
            poll: Duration::from_millis(5),
        }
    }
}

impl Read for ChannelReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        loop {
            if self.offset < self.pending.len() {
                let served = (self.pending.len() - self.offset).min(out.len());
                out[..served].copy_from_slice(&self.pending[self.offset..self.offset + served]);
                self.offset += served;
                if self.offset == self.pending.len() {
                    self.pending = Vec::new();
                    self.offset = 0;
                }
                return Ok(served);
            }
            if self.cutoff.load(Ordering::SeqCst) {
                return Ok(0);
            }
            if let Some(source) = self.failed.take() {
                return Err(source);
            }
            match self.receiver.recv_timeout(self.poll) {
                Ok(Ok(chunk)) => {
                    self.pending = chunk;
                    self.offset = 0;
                    self.poll = Duration::from_millis(5);
                }
                Ok(Err(source)) => {
                    self.failed = Some(source);
                    self.poll = Duration::from_millis(5);
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    self.poll = (self.poll * 2).min(Duration::from_millis(100));
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(0),
            }
        }
    }
}

/// Collects one drain's report: the digest of the stream it
/// stored, and whether the stream was cut.
///
/// After a natural exit the drain runs to end of stream, however
/// long a pipe-holding grandchild keeps it open (section 8.3).
/// After a timeout the deadline is a hard bound, so collection
/// waits only [`DRAIN_GRACE`] for the report; on expiry it sets
/// the stream's cutoff, the drain finalizes the object from the
/// bytes delivered by then, and that digest is collected as a
/// cut stream.
///
/// # Errors
///
/// Returns [`RunError`] when the drain's store operation failed,
/// or when the drain thread died without reporting.
fn collect_stream(
    reports: &mpsc::Receiver<Result<Digest, StoreError>>,
    timed_out: bool,
    cutoff: &AtomicBool,
    sandbox: &Path,
) -> Result<(Digest, bool), RunError> {
    let (received, cut) = if timed_out {
        match reports.recv_timeout(DRAIN_GRACE) {
            Ok(result) => (result, false),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                cutoff.store(true, Ordering::SeqCst);
                match reports.recv() {
                    Ok(result) => (result, true),
                    Err(_) => return Err(drain_died(sandbox)),
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(drain_died(sandbox)),
        }
    } else {
        match reports.recv() {
            Ok(result) => (result, false),
            Err(_) => return Err(drain_died(sandbox)),
        }
    };
    match received {
        Ok(digest) => Ok((digest, cut)),
        Err(source) => Err(RunError::from(source)),
    }
}

/// Clears `sandbox` of any previous execution's leftovers
/// (INV-SBX-6) and creates the sandbox and its `inputs`,
/// `outputs`, and `tmp` areas, returning the three area paths.
fn prepare_sandbox(sandbox: &Path) -> Result<(PathBuf, PathBuf, PathBuf), String> {
    clear_sandbox(sandbox)?;
    let inputs_dir = sandbox.join("inputs");
    let outputs_dir = sandbox.join("outputs");
    let tmp_dir = sandbox.join("tmp");
    for dir in [sandbox, &inputs_dir, &outputs_dir, &tmp_dir] {
        fs::create_dir_all(dir).map_err(|source| {
            format!(
                "creating sandbox directory {} failed: {source}",
                dir.display()
            )
        })?;
    }
    Ok((inputs_dir, outputs_dir, tmp_dir))
}

/// Removes whatever a previous execution left in `sandbox`,
/// so the execution about to start sees an empty directory
/// (INV-SBX-6). A missing sandbox is already clear. A leftover
/// that is not a directory, including a symlink, is unlinked
/// as itself and never followed. Directory leftovers are made
/// removable first, because a task may have left read-only
/// directories behind, and then removed whole.
fn clear_sandbox(sandbox: &Path) -> Result<(), String> {
    let failed = |source: io::Error| {
        format!(
            "clearing sandbox directory {} failed: {source}",
            sandbox.display()
        )
    };
    let metadata = match fs::symlink_metadata(sandbox) {
        Ok(metadata) => metadata,
        Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(source) => return Err(failed(source)),
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return fs::remove_file(sandbox).map_err(failed);
    }
    make_removable(sandbox);
    fs::remove_dir_all(sandbox).map_err(failed)
}

/// Restores owner write and traverse permission on `dir` and
/// every real directory under it, so a tree a task left
/// read-only can still be removed. Symlinks are never
/// followed: a linked directory is left for the removal to
/// unlink as a link.
#[allow(
    clippy::permissions_set_readonly_false,
    reason = "on Windows, clearing the read-only attribute is the only way to make a directory tree removable"
)]
fn make_removable(dir: &Path) {
    if let Ok(metadata) = fs::metadata(dir) {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = metadata.permissions();
            permissions.set_mode(permissions.mode() | 0o700);
            let _ = fs::set_permissions(dir, permissions);
        }
        #[cfg(windows)]
        {
            if metadata.permissions().readonly() {
                let mut permissions = metadata.permissions();
                permissions.set_readonly(false);
                let _ = fs::set_permissions(dir, permissions);
            }
        }
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type()
                && file_type.is_dir()
            {
                make_removable(&entry.path());
            }
        }
    }
}

/// The run failure for a drain thread that died without
/// reporting its stream's outcome.
fn drain_died(sandbox: &Path) -> RunError {
    RunError::from(StoreError::Io {
        path: sandbox.to_path_buf(),
        step: StoreStep::ReadObject,
        source: io::Error::other("an output drain thread failed"),
    })
}

/// Why preparing or collecting for a task stopped. `Task` fails
/// the one task and is reported in its `failure_detail`; `Run`
/// aborts the whole run.
enum PrepFailure {
    /// A task-level failure, with its detail text.
    Task(String),
    /// A run-level failure.
    Run(RunError),
}

/// Whether `path` names a regular file the host would execute,
/// following links the way the host's own command resolution
/// does. On Unix that is a file with at least one executable
/// permission bit. On Windows that is a file whose extension is
/// one of the executable extensions.
#[cfg(unix)]
fn is_executable_file(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

/// Whether `path` names a regular file the host would execute,
/// following links the way the host's own command resolution
/// does. On Windows that is a file whose extension is one of
/// the executable extensions.
#[cfg(windows)]
fn is_executable_file(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|metadata| metadata.is_file()) && has_executable_extension(path)
}

/// The extensions Windows treats as executable: the default
/// `PATHEXT` set, matched case-insensitively.
#[cfg(windows)]
fn has_executable_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ["com", "exe", "bat", "cmd"]
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        })
}

/// Parses a `PATHEXT` value into its extensions: the entries
/// in order, without their dots, folded with the ASCII fold
/// only. The fold matches the one `has_executable_extension`
/// compares with, so the two extension surfaces fold a name
/// the same way. A Unicode fold would rewrite entries the
/// host never wrote, the dotted capital I above all, whose
/// lowercase form is two characters.
#[cfg(windows)]
fn parse_path_exts(value: &str) -> Vec<String> {
    value
        .split(';')
        .map(|entry| entry.trim().trim_start_matches('.').to_ascii_lowercase())
        .filter(|entry| !entry.is_empty())
        .collect()
}

/// Snapshots the `PATHEXT` extensions for bare name resolution.
/// An absent or empty variable falls back to the host's
/// default set.
#[cfg(windows)]
fn snapshot_path_exts() -> Vec<String> {
    let parsed: Vec<String> = std::env::var("PATHEXT")
        .map(|value| parse_path_exts(&value))
        .unwrap_or_default();
    if parsed.is_empty() {
        vec![
            "com".to_string(),
            "exe".to_string(),
            "bat".to_string(),
            "cmd".to_string(),
        ]
    } else {
        parsed
    }
}

/// Whether a collected artifact counts as executable in its
/// record: on Unix, any executable permission bit; on Windows,
/// an executable extension.
#[cfg(unix)]
fn artifact_executable(_path: &Path, metadata: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

/// Whether a collected artifact counts as executable in its
/// record: on Windows, an executable extension.
#[cfg(windows)]
fn artifact_executable(path: &Path, _metadata: &fs::Metadata) -> bool {
    has_executable_extension(path)
}

/// Creates the parent directories of `path` below `area`, walking
/// each existing component: a symbolic link or a non-directory
/// component is a task-level failure (section 8.4 rule 5).
fn create_parent_dirs(area: &Path, path: &NormalizedPath) -> Result<(), PrepFailure> {
    let components: Vec<&str> = path.as_str().split('/').collect();
    let mut current = area.to_path_buf();
    for component in &components[..components.len() - 1] {
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    return Err(PrepFailure::Task(format!(
                        "input path component {} is a symbolic link",
                        current.display()
                    )));
                }
                if !metadata.is_dir() {
                    return Err(PrepFailure::Task(format!(
                        "input path component {} is not a directory",
                        current.display()
                    )));
                }
            }
            Err(source) if source.kind() == io::ErrorKind::NotFound => {
                fs::create_dir(&current).map_err(|source| {
                    PrepFailure::Task(format!(
                        "creating input directory {} failed: {source}",
                        current.display()
                    ))
                })?;
            }
            Err(source) => {
                return Err(PrepFailure::Task(format!(
                    "inspecting input path component {} failed: {source}",
                    current.display()
                )));
            }
        }
    }
    Ok(())
}

/// Opens one declared output below the outputs area by handle
/// relative traversal under section 8.4: every component is
/// opened relative to the held handle of its parent directory,
/// any symbolic link or reparse point component fails
/// regardless of its target, and the final component must be
/// a regular file. Returns the opened file and its metadata,
/// read from the same handle. The area directory itself is
/// runner-created; the traversal opens it with the same
/// no-follow rule as every component below it. Because each
/// step opens the object it checks, a component swapped
/// between the check and the open cannot redirect the
/// collection to a different object (audit finding F11).
fn open_output(
    area: &Path,
    declared: &NormalizedPath,
) -> Result<(fs::File, fs::Metadata), PrepFailure> {
    let root = verirun_platform::DirHandle::open_root(area).map_err(|source| {
        PrepFailure::Task(format!(
            "inspecting declared output {declared} failed: {source}"
        ))
    })?;
    let components: Vec<&str> = declared.as_str().split('/').collect();
    let mut current = area.to_path_buf();
    let mut dir = root;
    for (index, component) in components.iter().enumerate() {
        current.push(component);
        if index + 1 == components.len() {
            let file = dir
                .open_file(component)
                .map_err(|source| map_traversal_error(&source, declared, &current))?;
            let metadata = file.metadata().map_err(|source| {
                PrepFailure::Task(format!(
                    "inspecting declared output {declared} failed: {source}"
                ))
            })?;
            return Ok((file, metadata));
        }
        dir = dir
            .open_dir(component)
            .map_err(|source| map_traversal_error(&source, declared, &current))?;
    }
    Err(PrepFailure::Task(format!(
        "declared output {declared} is not a regular file"
    )))
}

/// Maps a traversal failure to the collection failure the
/// runner has always reported for it.
fn map_traversal_error(
    source: &verirun_platform::TraversalError,
    declared: &NormalizedPath,
    current: &Path,
) -> PrepFailure {
    match source {
        verirun_platform::TraversalError::NotFound => PrepFailure::Task(format!(
            "declared output {declared} is missing from the sandbox"
        )),
        verirun_platform::TraversalError::Link => PrepFailure::Task(format!(
            "declared output {declared} passes through a symbolic link at {}",
            current.display()
        )),
        verirun_platform::TraversalError::NotRegularFile => {
            PrepFailure::Task(format!("declared output {declared} is not a regular file"))
        }
        verirun_platform::TraversalError::Io(source) => PrepFailure::Task(format!(
            "inspecting declared output {declared} failed: {source}"
        )),
    }
}

/// The supervision result for one spawned child.
struct Supervision {
    /// The exit code, when the child exited with one.
    exit_code: Option<i32>,
    /// Whether the deadline fired and the child was killed.
    timed_out: bool,
    /// A failure the exit code cannot express: death by signal,
    /// or a failed wait.
    detail: Option<String>,
}

/// Watches `child` until it exits or its deadline passes.
///
/// On the deadline the child's whole process group is
/// terminated through the platform seam (the child was spawned
/// as its group leader on Unix and assigned to its job object
/// on Windows) and the child is reaped through `wait`; the
/// caller then joins the drain threads, which finish when the
/// pipes close (section 8.3).
fn supervise(
    child: &mut Child,
    group: &verirun_platform::ProcessGroup,
    timeout_ms: Option<u64>,
) -> Supervision {
    // Large schema-valid `timeout_ms` budgets (up to
    // `MAX_SAFE_INTEGER`) can exceed the platform's maximum
    // representable `Instant`; `checked_add` treats an
    // unreachable far-future deadline as `None` instead of
    // panicking the worker thread.
    let deadline = timeout_ms.and_then(|ms| Instant::now().checked_add(Duration::from_millis(ms)));
    // The wait between exit checks backs off while the child
    // runs, from 2 milliseconds up to a 50 millisecond cap, so a
    // long task costs a handful of wakeups a second instead of
    // five hundred (audit finding F15). The sleep never crosses
    // the deadline, so the timeout still fires on time.
    let mut wait = Duration::from_millis(2);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return Supervision {
                    exit_code: status.code(),
                    timed_out: false,
                    detail: exit_detail(status),
                };
            }
            Ok(None) => {
                if let Some(deadline) = deadline {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        group.terminate();
                        let _ = child.kill();
                        return match child.wait() {
                            Ok(_) => Supervision {
                                exit_code: None,
                                timed_out: true,
                                detail: None,
                            },
                            Err(source) => Supervision {
                                exit_code: None,
                                timed_out: true,
                                detail: Some(format!("reaping the killed child failed: {source}")),
                            },
                        };
                    }
                    std::thread::sleep(wait.min(remaining));
                } else {
                    std::thread::sleep(wait);
                }
                wait = (wait * 2).min(Duration::from_millis(50));
            }
            Err(source) => {
                return Supervision {
                    exit_code: None,
                    timed_out: false,
                    detail: Some(format!("waiting on the child failed: {source}")),
                };
            }
        }
    }
}

/// Groups a freshly spawned child through the platform seam.
/// A child that cannot be grouped is killed and reaped at
/// once, and the failure is returned as the detail text of a
/// spawn failure, because an ungrouped child is a child the
/// deadline cannot kill as a tree.
fn group_child(
    child: &mut Child,
    resolved: &Path,
) -> Result<verirun_platform::ProcessGroup, String> {
    let mut group = verirun_platform::ProcessGroup::new();
    if let Err(source) = group.attach(child) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!(
            "assigning the child of {} to its process group failed: {source}",
            resolved.display()
        ));
    }
    Ok(group)
}

/// The failure detail for a child that exited without an exit
/// code the status can report: on Unix, the signal that
/// terminated it; on Windows, an externally terminated process
/// still reports an exit code, so there is never a detail.
#[cfg(unix)]
fn exit_detail(status: std::process::ExitStatus) -> Option<String> {
    use std::os::unix::process::ExitStatusExt;
    status
        .signal()
        .map(|signal| format!("the child was terminated by signal {signal}"))
}

/// The failure detail for a child that exited without an exit
/// code the status can report: on Windows, an externally
/// terminated process still reports an exit code, so there is
/// never a detail.
#[cfg(windows)]
const fn exit_detail(_status: std::process::ExitStatus) -> Option<String> {
    None
}

#[cfg(all(test, windows))]
mod tests {
    use super::parse_path_exts;

    /// The PATHEXT snapshot folds ASCII only, the fold the
    /// executable extension comparison uses, so an entry the
    /// host wrote with a non-ASCII letter survives with that
    /// letter intact instead of being rewritten by a Unicode
    /// fold (the dotted capital I's lowercase form is two
    /// characters, which no host ever wrote as an extension).
    #[test]
    fn pathext_parse_folds_ascii_only() {
        assert_eq!(parse_path_exts(".EXE;.Bat;.cmd"), ["exe", "bat", "cmd"]);
        assert_eq!(parse_path_exts(".İXE"), ["İxe"]);
        assert_eq!(parse_path_exts(" .PS1 ; ; .MDB "), ["ps1", "mdb"]);
        assert_eq!(parse_path_exts(""), Vec::<String>::new());
        assert_eq!(parse_path_exts(";;"), Vec::<String>::new());
    }
}
