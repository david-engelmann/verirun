//! The filesystem content-addressed store
//! (docs/ARCHITECTURE.md section 6).
//!
//! Layout under the store root: `objects/<xx>/<digest>` holding raw
//! bytes in read-only files, `tmp/` for in-flight puts on the same
//! filesystem, `pins/` for pinned manifests, and `by-exec/` for the
//! execution cache index.
//!
//! Every put runs the 4-step protocol of section 6.2: stream to a
//! unique temporary file while hashing, `sync_all` the file, set it
//! read-only and rename it into its sharded object path, then
//! `sync_all` the destination directory (and the `objects/` directory
//! when this put created the shard). Nothing crosses the store
//! boundary by hardlink, in either direction.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

use verirun_core::cas::{
    PutPhase, STREAM_BUFFER_BYTES, by_exec_relative_path, object_relative_path, pin_relative_path,
    temp_file_name_known, temp_file_name_stream,
};
use verirun_core::digest::{Digest, DomainTag, begin, hash_bytes};
use verirun_platform::rename_replace;

use crate::error::{StoreError, StoreStep};
use crate::sha256::Sha256Factory;

/// This build's worker identity in temp file names. The scheduler of
/// Milestone 2 passes real worker ids through the observed variants'
/// internals; the public put methods all speak for worker 0.
const WORKER_ID: u32 = 0;

/// Process-wide counter making temp file names unique per attempt.
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Per-process nonce making temp file names unique across
/// processes, minted once from the clock and this process's id.
/// The counter alone cannot see across processes, so after pid
/// reuse a name minted from pid and counter alone could meet
/// crash debris from the pid's earlier holder and fail a put
/// spuriously (finding F9). Two processes that hold the same
/// pid one after another start at different times, so their
/// nonces differ.
static PROCESS_NONCE: OnceLock<u64> = OnceLock::new();

/// This process's temp name nonce, minted on first use.
pub(crate) fn process_nonce() -> u64 {
    *PROCESS_NONCE.get_or_init(|| {
        let elapsed = crate::clock::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        elapsed.as_secs()
            ^ (u64::from(elapsed.subsec_nanos()) << 32)
            ^ (u64::from(std::process::id()) << 1)
    })
}

/// Observes a put in progress.
///
/// The fault suites use this seam to record step order, chunk sizes,
/// and to simulate a crash at a chosen phase by panicking. Production
/// callers use [`NoopObserver`] through the plain put methods.
pub trait PutObserver {
    /// Called for each buffer of bytes streamed into the temp file,
    /// with the buffer length.
    fn on_chunk(&mut self, _byte_len: usize) {}

    /// Called as the put crosses each phase boundary, after the work
    /// of the phase has completed.
    fn on_phase(&mut self, _phase: PutPhase) {}
}

/// A [`PutObserver`] that records nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopObserver;

impl PutObserver for NoopObserver {}

/// Observes a read in progress.
///
/// The fault suites use this seam to prove that verification reads
/// each distinct object exactly once (INV-LAT-3). Production
/// callers use [`NoopReadObserver`] through the plain read methods.
pub trait ReadObserver {
    /// Called once for each object read, with the object's digest,
    /// before the read begins.
    fn on_read(&mut self, _digest: &Digest) {}
}

/// A [`ReadObserver`] that records nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoopReadObserver;

impl ReadObserver for NoopReadObserver {}

/// An open content-addressed store. Cheap to share by reference:
/// concurrent puts through one `&Cas` are safe by the protocol design
/// (unique temp names, atomic renames, identical bytes per digest).
#[derive(Debug)]
pub struct Cas {
    root: PathBuf,
    factory: Sha256Factory,
}

fn io_error(path: &Path, step: StoreStep, source: std::io::Error) -> StoreError {
    StoreError::Io {
        path: path.to_path_buf(),
        step,
        source,
    }
}

/// Syncs a directory through the platform seam, so the entries
/// the put protocol created or renamed are offered to durable
/// storage on both platforms: a directory fsync on Unix, and a
/// flush of a directory handle opened with backup semantics on
/// Windows.
pub(crate) fn sync_directory(path: &Path, step: StoreStep) -> Result<(), StoreError> {
    verirun_platform::sync_directory(path).map_err(|err| io_error(path, step, err))
}

/// Removes a file that may carry the read only attribute
/// the store sets on its objects and on a put's temp file
/// before the rename. Unix unlink ignores the attribute.
/// Windows refuses to delete a read only file with an
/// access denied failure, and that is the one failure
/// clearing the attribute can cure, so only an access
/// denied failure of a read only regular file earns the
/// retry. Every other failure returns as it came, and a
/// link is never followed. If the retry also fails, the
/// attribute is restored before the error returns, so a
/// failed removal leaves the file exactly as it found it.
///
/// # Errors
///
/// Returns the failure that ends the attempt, the first
/// removal failure for anything the retry does not cover,
/// the attribute failure, or the retry's removal failure.
pub(crate) fn remove_stored_file(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(first) => {
            if first.kind() != std::io::ErrorKind::PermissionDenied {
                return Err(first);
            }
            let Ok(meta) = std::fs::symlink_metadata(path) else {
                return Err(first);
            };
            if meta.file_type().is_symlink() || !meta.permissions().readonly() {
                return Err(first);
            }
            let mut permissions = meta.permissions();
            #[allow(
                clippy::permissions_set_readonly_false,
                reason = "deleting a stored file on Windows requires clearing its read only attribute first"
            )]
            permissions.set_readonly(false);
            std::fs::set_permissions(path, permissions)?;
            match std::fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(second) => {
                    let mut restore = meta.permissions();
                    restore.set_readonly(true);
                    let _ = std::fs::set_permissions(path, restore);
                    Err(second)
                }
            }
        }
    }
}

impl Cas {
    /// Opens the store at `root`, creating the layout directories when
    /// absent. On Unix, refuses a root whose `tmp/` and `objects/`
    /// directories resolve to different devices.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Io`] when a layout directory cannot be
    /// created, and [`StoreError::CrossDevice`] when the same-device
    /// check fails.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, StoreError> {
        let root = root.as_ref().to_path_buf();
        for layout in ["objects", "tmp", "pins", "by-exec"] {
            let dir = root.join(layout);
            std::fs::create_dir_all(&dir)
                .map_err(|err| io_error(&dir, StoreStep::CreateLayout, err))?;
        }
        Self::open_checked(root)
    }

    /// Opens the store at `root` without creating anything: the
    /// root and every layout directory must already exist.
    /// Read-only commands open through here, so naming a store
    /// that is not there fails cleanly instead of conjuring an
    /// empty store at a mistyped path. On Unix, the same-device
    /// check of [`Cas::open`] applies unchanged.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::MissingStore`] when the root or
    /// any layout directory is absent,
    /// [`StoreError::CrossDevice`] when the same-device check
    /// fails, and [`StoreError::Io`] when a path that stands
    /// cannot be examined.
    pub fn open_existing(root: impl AsRef<Path>) -> Result<Self, StoreError> {
        let root = root.as_ref().to_path_buf();
        Self::require_dir(&root, &root)?;
        for layout in ["objects", "tmp", "pins", "by-exec"] {
            Self::require_dir(&root, &root.join(layout))?;
        }
        Self::open_checked(root)
    }

    /// One existence check of the existing-store open: `path`
    /// must stand as a directory. Absence, including a path
    /// that stands as something else, is a missing store at
    /// `root`. A path that cannot be examined at all, a parent
    /// without search permission or a symlink loop, is the
    /// I/O failure it is, never an absence.
    fn require_dir(root: &Path, path: &Path) -> Result<(), StoreError> {
        match std::fs::metadata(path) {
            Ok(meta) if meta.is_dir() => Ok(()),
            Ok(_) => Err(StoreError::MissingStore {
                root: root.to_path_buf(),
            }),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                Err(StoreError::MissingStore {
                    root: root.to_path_buf(),
                })
            }
            Err(err) => Err(io_error(path, StoreStep::CreateLayout, err)),
        }
    }

    /// The checks both opens share once the layout stands: on
    /// Unix, `tmp/` and `objects/` must resolve to one device.
    fn open_checked(root: PathBuf) -> Result<Self, StoreError> {
        let tmp_dir = root.join("tmp");
        let objects_dir = root.join("objects");
        let tmp_meta = std::fs::metadata(&tmp_dir)
            .map_err(|err| io_error(&tmp_dir, StoreStep::CreateLayout, err))?;
        let objects_meta = std::fs::metadata(&objects_dir)
            .map_err(|err| io_error(&objects_dir, StoreStep::CreateLayout, err))?;
        #[cfg(not(unix))]
        let _ = (&tmp_meta, &objects_meta);
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if tmp_meta.dev() != objects_meta.dev() {
                return Err(StoreError::CrossDevice {
                    root,
                    tmp_device: tmp_meta.dev(),
                    objects_device: objects_meta.dev(),
                });
            }
        }
        Ok(Self {
            root,
            factory: Sha256Factory,
        })
    }

    /// The store root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The factory this store hashes with, for callers that need to
    /// compute framed digests against the same seam.
    #[must_use]
    pub const fn factory(&self) -> &Sha256Factory {
        &self.factory
    }

    /// The absolute object path for a digest, whether or not the
    /// object exists.
    #[must_use]
    pub fn object_path(&self, digest: &Digest) -> PathBuf {
        self.root.join(object_relative_path(digest))
    }

    /// Whether an object exists under `digest`. A stat only: this
    /// carries no integrity claim.
    #[must_use]
    pub fn contains(&self, digest: &Digest) -> bool {
        self.object_path(digest).is_file()
    }

    /// Pins a manifest: creates its empty pin file under `pins/`
    /// (section 6.1), marking the manifest and everything it
    /// reaches as preserved for garbage collection (INV-GC-1).
    /// Pinning is idempotent: an existing pin is success.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the pin file cannot be
    /// created.
    ///
    /// # Panics
    ///
    /// Never panics in the implementation.
    #[allow(
        clippy::missing_const_for_fn,
        reason = "the implementation performs filesystem I/O; it cannot be const"
    )]
    pub fn pin_manifest(&self, digest: &Digest) -> Result<(), StoreError> {
        let path = self.root.join(pin_relative_path(digest));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                file.sync_all()
                    .map_err(|err| io_error(&path, StoreStep::SyncFile, err))?;
                sync_directory(path.parent().unwrap_or(&self.root), StoreStep::SyncPin)
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
            Err(err) => Err(io_error(&path, StoreStep::CreatePin, err)),
        }
    }

    /// Removes a manifest's pin. Unpinning a manifest that is
    /// not pinned is success: the post-state is what the caller
    /// asked for.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when an existing pin file cannot
    /// be removed.
    ///
    /// # Panics
    ///
    /// Never panics in the implementation.
    #[allow(
        clippy::missing_const_for_fn,
        reason = "the implementation performs filesystem I/O; it cannot be const"
    )]
    pub fn unpin_manifest(&self, digest: &Digest) -> Result<(), StoreError> {
        let path = self.root.join(pin_relative_path(digest));
        match std::fs::remove_file(&path) {
            Ok(()) => sync_directory(path.parent().unwrap_or(&self.root), StoreStep::SyncPin),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(io_error(&path, StoreStep::RemovePin, err)),
        }
    }

    /// Lists the digests of all pinned manifests, in digest
    /// order.
    ///
    /// Files under `pins/` whose names are not a digest followed
    /// by `.pin` are not pins and are skipped: the pin directory
    /// is a listing, and a listing may hold foreign files.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the pin directory cannot be
    /// read.
    ///
    /// # Panics
    ///
    /// Never panics in the implementation.
    #[allow(
        clippy::missing_const_for_fn,
        reason = "the implementation performs filesystem I/O; it cannot be const"
    )]
    pub fn pinned_manifests(&self) -> Result<Vec<Digest>, StoreError> {
        let pins_dir = self.root.join("pins");
        let entries = std::fs::read_dir(&pins_dir)
            .map_err(|err| io_error(&pins_dir, StoreStep::ListPins, err))?;
        let mut digests = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|err| io_error(&pins_dir, StoreStep::ListPins, err))?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let Some(stem) = name.strip_suffix(".pin") else {
                continue;
            };
            if let Ok(digest) = Digest::from_hex(stem) {
                digests.push(digest);
            }
        }
        digests.sort();
        Ok(digests)
    }

    /// Puts in-memory bytes, whose digest is computed before the temp
    /// file is named, through the full put protocol.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] on any protocol step failure. A failure
    /// leaves at most a temporary file behind.
    pub fn put_bytes(&self, bytes: &[u8]) -> Result<Digest, StoreError> {
        self.put_bytes_observed(bytes, &mut NoopObserver)
    }

    /// [`Cas::put_bytes`] with a [`PutObserver`] attached.
    ///
    /// # Errors
    ///
    /// Returns the [`StoreError`] of [`Cas::put_bytes`].
    ///
    /// # Panics
    ///
    /// Panics only if the store's own object path has no parent
    /// directory, which the store layout makes impossible. The
    /// check is a structural invariant, not input handling.
    pub fn put_bytes_observed(
        &self,
        bytes: &[u8],
        observer: &mut dyn PutObserver,
    ) -> Result<Digest, StoreError> {
        let digest = hash_bytes(&self.factory, DomainTag::Blob, bytes);
        // Presence pre-check. The digest is computed from the
        // caller's bytes before this check, and an object stored
        // under a content address is only ever trusted through
        // the read path, which rehashes what it returns. A hit
        // therefore asserts nothing new; it only skips paying
        // the temp write and sync for bytes already durable. A
        // miss, or a race that removes the object afterwards,
        // falls through to the full protocol below, and a put
        // that returns Ok has either found the object present
        // or made it durable itself.
        if self.contains(&digest) {
            // Presence alone is not durability (F7): the put
            // that landed the object may have renamed it without
            // yet syncing its directories when a crash comes.
            // Sync both directories here, so the Durable phase
            // this hit reports is one this call has established
            // itself rather than borrowed from a put still in
            // flight.
            let destination = self.object_path(&digest);
            let shard_dir = destination
                .parent()
                .expect("an object path always has a shard parent");
            sync_directory(shard_dir, StoreStep::SyncShard)?;
            sync_directory(&self.root.join("objects"), StoreStep::SyncObjects)?;
            observer.on_phase(PutPhase::Writing);
            observer.on_phase(PutPhase::FileSynced);
            observer.on_phase(PutPhase::Renamed);
            observer.on_phase(PutPhase::Durable);
            return Ok(digest);
        }
        let temp_path = self.fresh_temp_path(&temp_file_name_known(
            &digest,
            std::process::id(),
            WORKER_ID,
            TEMP_COUNTER.fetch_add(1, Ordering::SeqCst),
            process_nonce(),
        ));
        let mut file = File::create_new(&temp_path)
            .map_err(|err| io_error(&temp_path, StoreStep::CreateTemp, err))?;
        for chunk in bytes.chunks(STREAM_BUFFER_BYTES) {
            file.write_all(chunk)
                .map_err(|err| io_error(&temp_path, StoreStep::Write, err))?;
            observer.on_chunk(chunk.len());
        }
        observer.on_phase(PutPhase::Writing);
        self.finish_put(file, &temp_path, &digest, observer)
    }

    /// Streams a file into the store through the put protocol. The
    /// file is copied, never hardlinked, so later mutation of the
    /// source cannot change the stored blob.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the source cannot be read or any
    /// protocol step fails.
    pub fn put_file(&self, path: impl AsRef<Path>) -> Result<Digest, StoreError> {
        let path = path.as_ref();
        let file = File::open(path).map_err(|err| io_error(path, StoreStep::OpenSource, err))?;
        self.put_stream_observed(file, &mut NoopObserver)
    }

    /// Streams a reader into the store. The digest is known only at
    /// end of stream, so the temp file carries a nonce name until the
    /// rename. Used for live pipe drains.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the reader fails or any protocol
    /// step fails.
    pub fn put_stream(&self, reader: impl Read) -> Result<Digest, StoreError> {
        self.put_stream_observed(reader, &mut NoopObserver)
    }

    /// [`Cas::put_stream`] with a [`PutObserver`] attached.
    ///
    /// # Errors
    ///
    /// Returns the [`StoreError`] of [`Cas::put_stream`].
    pub fn put_stream_observed(
        &self,
        reader: impl Read,
        observer: &mut dyn PutObserver,
    ) -> Result<Digest, StoreError> {
        self.put_stream_sized_observed(reader, observer)
            .map(|(digest, _)| digest)
    }

    /// Streams a reader into the store and returns both the stored
    /// digest and the exact number of bytes hashed.
    ///
    /// Used by output collection so [`verirun_core::manifest::ArtifactRecord`]
    /// commits to the exact byte count hashed into the store rather
    /// than a separate metadata query.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the reader fails or any protocol
    /// step fails.
    pub fn put_stream_sized(&self, reader: impl Read) -> Result<(Digest, u64), StoreError> {
        self.put_stream_sized_observed(reader, &mut NoopObserver)
    }

    /// [`Cas::put_stream_sized`] with a [`PutObserver`] attached.
    ///
    /// # Errors
    ///
    /// Returns the [`StoreError`] of [`Cas::put_stream_sized`].
    pub fn put_stream_sized_observed(
        &self,
        mut reader: impl Read,
        observer: &mut dyn PutObserver,
    ) -> Result<(Digest, u64), StoreError> {
        let temp_path = self.fresh_temp_path(&temp_file_name_stream(
            std::process::id(),
            WORKER_ID,
            TEMP_COUNTER.fetch_add(1, Ordering::SeqCst),
            process_nonce(),
        ));
        let mut file = File::create_new(&temp_path)
            .map_err(|err| io_error(&temp_path, StoreStep::CreateTemp, err))?;
        let mut hasher = begin(&self.factory, DomainTag::Blob);
        let mut buffer = vec![0_u8; STREAM_BUFFER_BYTES];
        let mut total: u64 = 0;
        loop {
            // An interrupted read is a normal event on a busy
            // host, not a failure of the stream (F6): retry it.
            let read = loop {
                match reader.read(&mut buffer) {
                    Ok(read) => break read,
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(err) => return Err(io_error(&temp_path, StoreStep::ReadSource, err)),
                }
            };
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            file.write_all(&buffer[..read])
                .map_err(|err| io_error(&temp_path, StoreStep::Write, err))?;
            total += read as u64;
            observer.on_chunk(read);
        }
        observer.on_phase(PutPhase::Writing);
        let digest = hasher.finalize();
        let stored = self.finish_put(file, &temp_path, &digest, observer)?;
        Ok((stored, total))
    }

    /// Steps 2 to 4 of the put protocol, shared by every put shape:
    /// sync the file, set it read-only, rename it into place (or
    /// discard the temp when the object is already present), then sync
    /// the destination directories.
    fn finish_put(
        &self,
        file: File,
        temp_path: &Path,
        digest: &Digest,
        observer: &mut dyn PutObserver,
    ) -> Result<Digest, StoreError> {
        file.sync_all()
            .map_err(|err| io_error(temp_path, StoreStep::SyncFile, err))?;
        observer.on_phase(PutPhase::FileSynced);
        let mut permissions = file
            .metadata()
            .map_err(|err| io_error(temp_path, StoreStep::SetReadOnly, err))?
            .permissions();
        permissions.set_readonly(true);
        file.set_permissions(permissions)
            .map_err(|err| io_error(temp_path, StoreStep::SetReadOnly, err))?;
        drop(file);

        let destination = self.object_path(digest);
        let shard_dir = destination
            .parent()
            .expect("an object path always has a shard parent")
            .to_path_buf();
        if destination.is_file() {
            // Already present from an earlier or concurrent put of
            // the same bytes. Discard the temp. The Durable phase
            // still has to be earned here (F7): the put that
            // landed the object may not have synced its
            // directories yet, so sync them on this path too
            // before reporting durability.
            return self.complete_discard(temp_path, &shard_dir, digest, observer);
        }
        // Create the shard directory with a single create call
        // rather than an is_dir check first (F7): the check and
        // the create raced across concurrent puts, so a put could
        // see the directory present, skip the objects sync, and
        // leave the shard's own creation unsynced if the creating
        // put crashed first. Exactly one put now learns that it
        // created the shard, and that put syncs objects below.
        let shard_created = match std::fs::create_dir(&shard_dir) {
            Ok(()) => true,
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => false,
            Err(err) => return Err(io_error(&shard_dir, StoreStep::CreateShard, err)),
        };
        match rename_replace(temp_path, &destination) {
            Ok(()) => {}
            Err(_err) if destination.is_file() => {
                // A concurrent put of the same digest landed the
                // object between the presence check above and
                // this rename. On Unix the rename replaces the
                // identical bytes and hides the race; on Windows
                // replacing a read-only object is refused, so
                // the race surfaces here instead. The bytes are
                // the same by digest, so this put completes the
                // way the discard path above does, syncs and
                // phases included.
                return self.complete_discard(temp_path, &shard_dir, digest, observer);
            }
            Err(err) => return Err(io_error(temp_path, StoreStep::Rename, err)),
        }
        observer.on_phase(PutPhase::Renamed);
        sync_directory(&shard_dir, StoreStep::SyncShard)?;
        if shard_created {
            sync_directory(&self.root.join("objects"), StoreStep::SyncObjects)?;
        }
        observer.on_phase(PutPhase::Durable);
        Ok(*digest)
    }

    /// Completes a put whose object is already in place,
    /// whether it was there before this put's rename or a
    /// concurrent put landed it during this one. The temp
    /// file is discarded, the destination directories are
    /// synced, and the remaining phases fire in order.
    ///
    /// # Errors
    ///
    /// Returns the [`StoreError`] of the removal or of a
    /// directory sync.
    fn complete_discard(
        &self,
        temp_path: &Path,
        shard_dir: &Path,
        digest: &Digest,
        observer: &mut dyn PutObserver,
    ) -> Result<Digest, StoreError> {
        remove_stored_file(temp_path)
            .map_err(|err| io_error(temp_path, StoreStep::RemoveTemp, err))?;
        sync_directory(shard_dir, StoreStep::SyncShard)?;
        sync_directory(&self.root.join("objects"), StoreStep::SyncObjects)?;
        observer.on_phase(PutPhase::Renamed);
        observer.on_phase(PutPhase::Durable);
        Ok(*digest)
    }

    fn fresh_temp_path(&self, name: &str) -> PathBuf {
        self.root.join("tmp").join(name)
    }

    /// Reads a whole object into memory, verifying its digest during
    /// the read.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Missing`] when no object exists under
    /// `digest`, and [`StoreError::Integrity`] when the content does
    /// not hash to `digest`.
    pub fn read_to_vec(&self, digest: &Digest) -> Result<Vec<u8>, StoreError> {
        let mut out = Vec::new();
        self.copy_to(digest, &mut out)?;
        Ok(out)
    }

    /// Reads and verifies one object exactly as
    /// [`Cas::read_to_vec`] does, reporting the read to `observer`
    /// (see [`ReadObserver`]).
    ///
    /// # Errors
    ///
    /// Returns the [`StoreError`] of [`Cas::read_to_vec`].
    pub fn read_to_vec_observed(
        &self,
        digest: &Digest,
        observer: &mut dyn ReadObserver,
    ) -> Result<Vec<u8>, StoreError> {
        observer.on_read(digest);
        self.read_to_vec(digest)
    }

    /// Streams an object to `writer`, verifying its digest during the
    /// copy, and returns the number of bytes written.
    ///
    /// Verification completes only when the copy does, so the
    /// destination receives bytes before their verdict exists. If
    /// this returns an integrity error, `writer` may already hold
    /// some or all of the object's bytes, and the caller must
    /// discard whatever was written. A caller that cannot discard
    /// its destination should read through [`Cas::read_to_vec`]
    /// instead and write only on success.
    ///
    /// # Errors
    ///
    /// Returns the [`StoreError`] of [`Cas::read_to_vec`], plus
    /// [`StoreError::Io`] when the destination write fails.
    pub fn copy_to(&self, digest: &Digest, mut writer: impl Write) -> Result<u64, StoreError> {
        let path = self.object_path(digest);
        let mut file = File::open(&path).map_err(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                StoreError::Missing {
                    digest: *digest,
                    path: path.clone(),
                }
            } else {
                io_error(&path, StoreStep::OpenObject, err)
            }
        })?;
        let mut hasher = begin(&self.factory, DomainTag::Blob);
        let mut buffer = vec![0_u8; STREAM_BUFFER_BYTES];
        let mut total: u64 = 0;
        loop {
            // Retry interrupted reads (F6), as in the put stream.
            let read = loop {
                match file.read(&mut buffer) {
                    Ok(read) => break read,
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(err) => return Err(io_error(&path, StoreStep::ReadObject, err)),
                }
            };
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            writer
                .write_all(&buffer[..read])
                .map_err(|err| io_error(&path, StoreStep::WriteDestination, err))?;
            total += read as u64;
        }
        let actual = hasher.finalize();
        if actual != *digest {
            return Err(StoreError::Integrity {
                expected: *digest,
                actual,
                path,
            });
        }
        Ok(total)
    }

    /// Streams and verifies an object into a destination path atomically via a
    /// sibling temporary file, setting the executable mode bit on Unix when
    /// requested.
    ///
    /// If verification or writing fails, any temporary file is removed and
    /// `dest` is left untouched.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when reading, verifying, creating directories,
    /// writing, or renaming fails.
    pub fn copy_to_file(
        &self,
        digest: &Digest,
        dest: &Path,
        executable: bool,
    ) -> Result<u64, StoreError> {
        if let Some(parent) = dest.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|err| io_error(parent, StoreStep::CreateLayout, err))?;
        }
        let file_name = dest.file_name().and_then(|n| n.to_str()).unwrap_or("blob");
        let tmp = dest.with_file_name(format!(
            ".{file_name}.verirun.{}-{}-{:016x}.tmp",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed),
            process_nonce()
        ));
        let write_res = (|| -> Result<u64, StoreError> {
            let file =
                File::create_new(&tmp).map_err(|err| io_error(&tmp, StoreStep::CreateTemp, err))?;
            let mut writer = std::io::BufWriter::with_capacity(STREAM_BUFFER_BYTES, file);
            let written = self.copy_to(digest, &mut writer)?;
            writer
                .flush()
                .map_err(|err| io_error(&tmp, StoreStep::WriteDestination, err))?;
            drop(writer);
            #[cfg(unix)]
            if executable {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = std::fs::metadata(&tmp)
                    .map_err(|err| io_error(&tmp, StoreStep::SetReadOnly, err))?
                    .permissions();
                perms.set_mode(0o755);
                std::fs::set_permissions(&tmp, perms)
                    .map_err(|err| io_error(&tmp, StoreStep::SetReadOnly, err))?;
            }
            #[cfg(not(unix))]
            let _ = executable;
            rename_replace(&tmp, dest).map_err(|err| io_error(dest, StoreStep::Rename, err))?;
            Ok(written)
        })();
        if write_res.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        write_res
    }

    /// Streams bytes from `reader` verifying that its framed `DomainTag::Blob`
    /// SHA-256 digest matches `expected` before publishing the object into the CAS.
    ///
    /// If the digest mismatches, the temporary file is removed and
    /// [`StoreError::Integrity`] is returned without altering `objects/`.
    pub(crate) fn put_verified_stream(
        &self,
        expected: &Digest,
        mut reader: impl Read,
    ) -> Result<u64, StoreError> {
        let mut buffer = vec![0_u8; STREAM_BUFFER_BYTES];
        if self.contains(expected) {
            let mut hasher = begin(&self.factory, DomainTag::Blob);
            let mut total: u64 = 0;
            loop {
                let read = loop {
                    match reader.read(&mut buffer) {
                        Ok(read) => break read,
                        Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
                        Err(err) => {
                            return Err(io_error(
                                &self.object_path(expected),
                                StoreStep::ReadSource,
                                err,
                            ));
                        }
                    }
                };
                if read == 0 {
                    break;
                }
                hasher.update(&buffer[..read]);
                total += read as u64;
            }
            let actual = hasher.finalize();
            if actual != *expected {
                return Err(StoreError::Integrity {
                    expected: *expected,
                    actual,
                    path: self.object_path(expected),
                });
            }
            let destination = self.object_path(expected);
            let shard_dir = destination
                .parent()
                .expect("an object path always has a shard parent");
            sync_directory(shard_dir, StoreStep::SyncShard)?;
            sync_directory(&self.root.join("objects"), StoreStep::SyncObjects)?;
            return Ok(total);
        }

        let temp_path = self.fresh_temp_path(&temp_file_name_known(
            expected,
            std::process::id(),
            WORKER_ID,
            TEMP_COUNTER.fetch_add(1, Ordering::SeqCst),
            process_nonce(),
        ));
        let mut file = File::create_new(&temp_path)
            .map_err(|err| io_error(&temp_path, StoreStep::CreateTemp, err))?;
        let mut hasher = begin(&self.factory, DomainTag::Blob);
        let mut total: u64 = 0;
        loop {
            let read = loop {
                match reader.read(&mut buffer) {
                    Ok(read) => break read,
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(err) => {
                        drop(file);
                        let _ = std::fs::remove_file(&temp_path);
                        return Err(io_error(&temp_path, StoreStep::ReadSource, err));
                    }
                }
            };
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            if let Err(err) = file.write_all(&buffer[..read]) {
                drop(file);
                let _ = std::fs::remove_file(&temp_path);
                return Err(io_error(&temp_path, StoreStep::Write, err));
            }
            total += read as u64;
        }
        let actual = hasher.finalize();
        if actual != *expected {
            drop(file);
            let _ = std::fs::remove_file(&temp_path);
            return Err(StoreError::Integrity {
                expected: *expected,
                actual,
                path: self.object_path(expected),
            });
        }
        self.finish_put(file, &temp_path, expected, &mut NoopObserver)?;
        Ok(total)
    }

    /// Publishes an execution-cache index entry pointing `exec_digest` to a
    /// canonical `TaskRecord` blob written via the 4-step put protocol.
    pub(crate) fn write_by_exec_entry(
        &self,
        exec_digest: &Digest,
        record_bytes: &[u8],
    ) -> Result<(), StoreError> {
        static BY_EXEC_COUNTER: AtomicU64 = AtomicU64::new(0);
        let record_digest = self.put_bytes(record_bytes)?;
        let entry_path = self.root.join(by_exec_relative_path(exec_digest));
        let shard = entry_path
            .parent()
            .expect("a by-exec entry path has a shard parent")
            .to_path_buf();
        let shard_created = match std::fs::create_dir(&shard) {
            Ok(()) => true,
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => false,
            Err(source) => return Err(io_error(&shard, StoreStep::CreateShard, source)),
        };
        let unique = BY_EXEC_COUNTER.fetch_add(1, Ordering::SeqCst);
        let nonce = process_nonce();
        let temp_path = self.root.join("tmp").join(format!(
            "by-exec-{}-{}-{unique}-{nonce:016x}.tmp",
            std::process::id(),
            exec_digest
        ));
        let write_temp = |temp: &Path| -> Result<(), StoreError> {
            let mut file = File::create_new(temp)
                .map_err(|source| io_error(temp, StoreStep::CreateTemp, source))?;
            file.write_all(record_digest.to_hex().as_bytes())
                .map_err(|source| io_error(temp, StoreStep::Write, source))?;
            file.sync_all()
                .map_err(|source| io_error(temp, StoreStep::SyncFile, source))?;
            Ok(())
        };
        if let Err(err) = write_temp(&temp_path) {
            let _ = std::fs::remove_file(&temp_path);
            return Err(err);
        }
        rename_replace(&temp_path, &entry_path)
            .map_err(|source| io_error(&entry_path, StoreStep::Rename, source))?;
        sync_directory(&shard, StoreStep::SyncShard)?;
        if shard_created {
            let by_exec = self.root.join("by-exec");
            sync_directory(&by_exec, StoreStep::SyncByExec)?;
        }
        Ok(())
    }
}
