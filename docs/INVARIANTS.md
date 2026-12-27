# verirun Invariants and Traceability Matrix

Status. Current through version 0.4.0. This document is the formal invariant register for verirun, required by DECISIONS.md Q7. Every invariant has a stable id, a precise statement, its adversarial edge cases, and the enforcement that proves it. The matrix in section 13 maps each invariant 1-to-1 to its property tests, fault oracles, or benchmarks. An invariant with no row in the matrix does not exist, and a test with no invariant is decoration. When a milestone adds behaviour, it adds or amends invariants here in the same pull request.

## How enforcement works

- Property test: a `proptest` property over generated inputs. Volume comes from `PROPTEST_CASES`, 1000 on pull requests and 10000 on main on the Linux job. The Windows and macOS jobs run 1000 on pull requests and 100 otherwise, and the msrv job pins 100, as ci.yml sets them. No test hardcodes its own case count.
- Fault oracle: a test that injects a specific corruption, crash point, or hostile input and asserts the specified failure, including exit code and named digests.
- Unit and vector test: a fixed case with an expected byte string or digest, including the RFC 8785 Appendix B vectors.
- Benchmark: a hand-rolled benchmark harness built on `std::time::Instant` that must compile and run under `cargo bench --workspace -- --test` in CI. Benchmarks prove the streaming and throughput shape of an implementation. CI never gates on wall-clock numbers.
- Every seeded runner prints its active seed (`--seed`, else `SIM_SEED`, else 0) on every run, and a failure reproduces from that seed alone.

Test locations. Core tests live in `crates/verirun-core/tests/`, platform tests in `crates/verirun-platform/tests/`, store tests in `crates/verirun-store/tests/`, and CLI tests in `crates/verirun-cli/tests/`. Benchmarks live in the owning crate's `benches/` directory.

## 1. Canonical encoding invariants (CAN)

### INV-CAN-1. UTF-16 key order
For any object, the canonical encoding orders members by the UTF-16 code unit sequence of their names, recursively. The order holds in particular for the discriminating pair: a name starting with a supplementary plane character (high surrogate range U+D800 to U+DBFF) sorts before a name starting with a character in U+E000 to U+FFFF.
Edge cases: equal prefixes with different lengths, names that are empty strings, names containing surrogate pair characters at every position, nested objects.

### INV-CAN-2. Canonical round trip
For any in-domain value v, `parse(encode(v))` equals v, and `encode(parse(encode(v)))` is byte-identical to `encode(v)`. Canonical bytes are a fixed point of parse and encode.
Edge cases: empty object, empty array, empty string, deeply nested arrays up to the depth limit, strings with every control character.

### INV-CAN-3. Number domain
Negative zero encodes as `0`. NaN and both infinities are rejected. The safe-integer rule is purely value-based: any f64 whose value is integral, meaning it has no fractional part, with magnitude above 9007199254740991 is rejected with `IntegerOutOfSafeRange`. The rule never inspects the literal form, because the encoder sees values, not source text. Every finite f64 at or above 2^52 in magnitude is integral, so no large non-integral value exists that this rule could wrongly catch. A literal that overflows f64 is rejected at parse with its byte offset. Rejection through the CLI exits with code 3.
Edge cases: -0.0, 9007199254740991 (accepted, encodes as itself), 9007199254740992 (rejected), 1e20, 1e21, 1.5e21, and 1e30 (all integral in value, all rejected), 4503599627370495.5 (non-integral, just below 2^52, accepted), 1e999 (parse rejection), 5e-324 (smallest subnormal, accepted).

### INV-CAN-4. ECMAScript number layout
Every accepted value encodes byte-identically to the ECMA-262 `Number::toString` layout of ARCHITECTURE.md section 4.3, including the explicit exponent sign in scientific notation. Under the value-based domain of INV-CAN-3, the large-magnitude region of that layout is unreachable, because every value large enough to enter it is integral and rejected before layout. The operative layout boundaries inside the domain are the small-end scientific threshold below 1e-6 and plain integer formatting up to the safe bound.
Edge cases: 0.000001 encodes as `0.000001`, 0.0000001 as `1e-7`, 9007199254740991 as itself, 4503599627370495.5 with the decimal point inside the digit string, subnormals, values whose shortest digit string ends in zeros after parsing the standard library form. RFC 8785 Appendix B vectors above the safe bound are asserted as specified rejections under INV-CAN-3, never as layout cases.

### INV-CAN-5. String escaping minimality
Canonical output escapes exactly the quotation mark, the backslash, and control characters U+0000 to U+001F (short escapes where RFC 8785 defines them, lowercase `\u00xx` otherwise). All other characters, including `/`, U+007F, and all non-ASCII text, emit as raw UTF-8.
Edge cases: a string holding all 32 control characters, DEL, solidus, combining characters, emoji, and text that looks like an escape sequence.

### INV-CAN-6. Parser strictness
The parser rejects, each with a byte offset and never with a panic: duplicate object keys, trailing bytes after the top level value, lone high or low surrogate escapes, raw control characters in strings, leading zeros and other malformed numbers, empty input, and nesting deeper than 128 levels.
Edge cases: duplicate key at depth, a valid surrogate pair split by whitespace (rejected, the pair must be adjacent escapes), depth exactly 128 (accepted) and 129 (rejected), fuzzed truncations of valid documents at every byte position.

### INV-CAN-7. Duplicate keys never reach the encoder
No code path can construct or encode an object with a duplicate key. Parsing rejects duplicates (INV-CAN-6), and programmatic construction through the value API keeps pairs unique by rejection on insert.
Edge case: a run file that declares the same env key twice inside one task object, which is a duplicate key at the JSON level and exits with code 3.

## 2. Hashing invariants (HASH)

### INV-HASH-1. Domain separation
Two digests computed under different domain tags are computed over different byte strings by construction, because the tag and its 0x00 separator are the first bytes hashed. No payload crafted under one tag can be reinterpreted as a payload under another tag.
Edge case: a blob whose raw bytes begin with a valid tuple framing for another domain. The tag prefix still separates the hash inputs.

### INV-HASH-2. Tuple framing is unambiguous
Pattern T framing (ARCHITECTURE.md section 5.1) is injective. Two different field sequences never frame to the same byte string, because every variable length field is length-prefixed as u64 little-endian and every fixed field has a stated width. All integers in framing are little-endian.
Edge cases: adjacent text fields whose concatenation is ambiguous without lengths (`"ab","c"` versus `"a","bc"`), empty text fields, fields of length 0 and of length above 4 GiB in generated framing tests (length arithmetic only, no allocation of the payload).

### INV-HASH-3. Streaming equals one-shot
For any byte stream, feeding a `StreamingHasher` in any chunking gives the same digest as one update with the whole stream. The hasher is order-sensitive: any permutation of chunks that changes byte order changes the input, and the digest follows the bytes.
Edge cases: chunk sizes of 1 byte, chunk boundaries at every position of a small stream, an empty stream, a stream of exactly one 64 KiB buffer.

### INV-HASH-4. Execution tuple completeness
Any change to the executable string, the ordered arguments, the declared environment pairs, the fixed defaults, the set of input path and content pairs, or the declared output paths changes the execution digest, up to SHA-256 collision resistance. Host workspace path, worker count, and `TMPDIR` value changes never change it.
Edge cases: argument order swap (changes the digest), env pair insertion order in the file (never changes it, pairs sort), the same content at a different input path (changes it), different content at the same input path (changes it).

## 3. Content-addressed store invariants (CAS)

### INV-CAS-1. Atomic visibility
A blob is never observable in a partial state. At the destination path, a reader sees either no file or the complete file whose bytes hash to the name. This holds during concurrent puts and across a crash at any step of the put protocol.
Edge cases: crash during write, after file sync, and after rename before directory sync, per the ARCHITECTURE.md section 6.2 table.

### INV-CAS-2. Durability ordering
`put` reports success only after the file sync, the rename, and the destination directory sync have all completed, in that order. When the put created the shard directory, the `objects/` directory sync after the rename is part of the required order, so the shard entry is durable along with the file entry. A success result followed by a power loss never loses the blob on a filesystem that honours sync semantics. The directory sync runs on both platforms, as a directory fsync on Unix and as a flush of a directory handle opened with backup semantics on Windows, and the mapping stands in ARCHITECTURE.md section 6.2. Finding PF-1 of the perfection register, the directory entry gap this step once left on Windows, stands resolved in the successor register.
Edge case: fault injection that records the call order of sync and rename operations through a test filesystem seam, asserting the order rather than the timing, including a put into a shard directory that does not exist yet.

### INV-CAS-3. Immutability and read-only storage
A stored object is never modified after its rename. Objects are stored read-only. No API opens an object for writing, and repair means delete plus re-derive.
Edge case: an attempt to write through a stored object path fails on permissions for a non-root process, and the byte content is verified unchanged after the attempt.

### INV-CAS-4. Content identity
A put of bytes B always yields the blob digest of B, and a get of that digest returns exactly B or an integrity error. Putting the same bytes twice leaves exactly one object, and the second put reports already present.
Edge cases: empty bytes, bytes that are themselves a valid manifest, binary bytes covering all 256 values.

### INV-CAS-5. Concurrent writer safety
Parallel workers putting identical digests concurrently never corrupt a blob, never fail with a temporary file collision, and never produce a torn read. Parallel workers putting distinct digests never interfere. After any such storm, every object in the store re-hashes to its name.
Edge cases: 32 writers on one digest from a barrier start, mixed identical and distinct digests, a reader looping gets during the storm asserting INV-CAS-1 on every read.

### INV-CAS-6. Same-filesystem renames
Temporary files are always created inside `<cas>/tmp/` on the same filesystem as `<cas>/objects/`, so renames never fail with EXDEV. A CAS root whose `tmp/` and `objects/` resolve to different devices is refused at open with exit code 3.
Edge case: a store root assembled with a mounted or symlinked `tmp/` on another device, detected through device id comparison.

### INV-CAS-7. No aliasing across the sandbox boundary
No hardlink ever connects a sandbox file and a stored object, in either direction. All transfers across the boundary are streamed copies. A task modifying its sandbox files after collection can never change a stored blob.
Edge case: put a file, then rewrite the source file in place and append to it. The stored blob still hashes to its digest. Materialize a blob, modify the copy, re-verify the store: unchanged.

### INV-CAS-8. Bounded streaming memory
Putting or getting a blob of any size uses a bounded buffer (64 KiB). Peak memory of the transfer is independent of blob size. No code path reads a whole blob into memory to hash, copy, or verify it.
Edge case: a generated blob far larger than the buffer, transferred through a counting sink that records chunk sizes and asserts the bound on every call.

### INV-CAS-9. A refused write leaves no partial object
When the filesystem refuses a put's temp write, a full disk being the natural case, the put fails as a store error naming the write step. No object becomes visible under the digest, any partial temp file is debris for the collector under INV-GC-3, and the store stays fully usable: the same payload put again without the refusal lands and verifies.
Edge case: a child process under a file-size limit far below the payload size attempts the put, so the refusal arrives partway through the first chunk, and reports the failing step to the parent test.

## 4. DAG invariants (DAG)

### INV-DAG-1. Cycles rejected upfront
A graph with any dependency cycle is rejected before execution with exit code 3, and the error lists exactly the tasks Kahn's algorithm leaves with nonzero indegree, sorted.
Edge cases: a self dependency, a two cycle, a cycle inside a large acyclic graph, a diamond that is not a cycle (accepted).

### INV-DAG-2. Missing dependencies rejected upfront
A `depends_on` entry that names no task in the run is rejected with exit code 3, naming the task and the missing id.
Edge case: a dependency on a task id that differs only in case or trailing whitespace (both are different ids, both missing).

### INV-DAG-3. Duplicate task ids rejected upfront
Two tasks with the same `task_id` are rejected with exit code 3, naming the id.
Edge case: duplication across non-adjacent positions in the file.

### INV-DAG-4. Colliding outputs rejected upfront
A declared output path claimed by two tasks, or twice by one task, is rejected with exit code 3, naming the path and both task ids.
Edge cases: collision after path normalization (two spellings of one path), a path that collides only when `.` components are removed.

### INV-DAG-5. Deterministic first error
For a spec with several violations, validation always reports the same first error, because checks run in the fixed order of ARCHITECTURE.md section 7.1. The same spec bytes produce the same error on every host and every run.
Edge case: a spec that is simultaneously cyclic and has a duplicate id reports the duplicate, in every process and at every seed.

### INV-DAG-6. Schema strictness
Unknown task fields, a missing required field, a wrong-typed field, an empty `task_id` or `executable`, a `task_id` that is not a single safe path component (it contains a slash or a backslash, or it is "." or "..", or its Win32-stripped form is empty), a declared runner-managed env key (`TZ`, `LC_ALL`, `SOURCE_DATE_EPOCH`, `TMPDIR`), a declared `PATH` or `HOME`, and `timeout_ms` below 1 are each rejected with exit code 3 before execution. The env key comparison runs through the same case fold as the path checks of INV-DAG-7, because environment lookup on Windows is case-insensitive, so a declared `Path` is rejected as `PATH` on every platform. Because the fold runs through the upcase form, it also covers the letters the NTFS upcase table maps to ASCII capitals where the Unicode lowercase mapping does not follow (long s to S, dotless i to I), so a declared key spelled with such a letter is rejected as the fixed or refused key it resembles, rather than passing as a distinct key a Windows child's lookup could answer from.
Edge cases. `timeout_ms` of 1 and `MAX_SAFE_INTEGER` (`9007199254740991`) are accepted while 0 is rejected, and an env object declaring `TZ` or `TMPDIR` is rejected so no declared `TMPDIR` can enter `exec_digest` and be overwritten at spawn. An env object declaring `PATH` or `HOME` is rejected because a declared `PATH` steers the child's own command lookups and a declared `HOME` its file lookups. A task id of `../escape` is rejected while an id with interior dots such as `a.b-c` is accepted.

### INV-DAG-7. Case-colliding declared paths rejected upfront
Two declared output paths that differ only in letter case are rejected with exit code 3, naming both paths and both task ids, and two input paths declared by one task that differ only in letter case are rejected the same way, naming the task and both paths. A case-insensitive filesystem would give such a pair one file, so the spec's meaning would depend on the host filesystem. Folding maps each character to the lowercase form of its upcase form where that form is a single character, and to its own lowercase form where it is not. The mapping is a pure function of the path, so the refusal is identical on every platform. The NTFS upcase table maps each character to the single capital its volume's table holds, so a pair the table maps to one capital is one file on NTFS whatever their lowercase forms are, and folding through the upcase form refuses every such pair by construction, the long s, final sigma, and dotless i spellings and the micro sign against mu and the Greek symbol variants among them. A volume's table is fixed when the volume is formatted and its contents vary with the Windows version that formatted it, so the fold follows the current Unicode upcase table rather than any one volume's, and a pair the current table folds together may name two files on a volume formatted under an older table, which the refusal treats as one out of caution.
Edge cases: a collision through a directory component alone (`Data/out.txt` against `data/out.txt`), fold-equal inputs declared by different tasks (accepted, each task materializes its own inputs), an exact duplicate (reported under INV-DAG-4 or as a duplicate input when it is the violation the checks reach first in file order).

### INV-DAG-8. Trailing-colliding declared paths rejected upfront
Two declared output paths whose components differ only in trailing spaces and dots are rejected with exit code 3, naming both paths and both task ids, and two input paths declared by one task that differ that way are rejected the same way, naming the task and both paths. Win32 strips trailing spaces and dots from each component when it opens a file, so such a pair is one file on Windows and two files elsewhere. The comparison runs on the case-folded Win32-stripped form of the whole normalized path, so a pair differing in both letter case and trailing characters is refused as well, and the refusal is identical on every platform.
Edge cases: a collision through a directory component alone (`dir /f.txt` against `dir/f.txt`), a lone declared path carrying a trailing dot or space (accepted, the refusal needs a pair), paths differing in more than the trailing characters (accepted).

### INV-DAG-9. Case-colliding task ids rejected upfront
Two task ids that differ only in letter case are rejected with exit code 3, naming both ids. Each task's sandbox is a directory named by its id under the work root, so a case-insensitive filesystem would give two such tasks one sandbox, and one task's sandbox preparation would erase the other's. Folding is the mapping INV-DAG-7 defines, so the refusal is identical on every platform.
Edge cases: an exact duplicate id (reported as a duplicate, which check 2 reaches first), ids differing in more than letter case (accepted).

### INV-DAG-10. Trailing-colliding task ids rejected upfront
Two task ids that differ only in trailing spaces or dots are rejected with exit code 3, naming both ids. Each task's sandbox is a directory named by its id under the work root, and Win32 strips trailing spaces and dots from a path component when it opens a file, so two such ids name one sandbox directory on Windows, and one task's sandbox preparation would erase the other's. The comparison runs on the case-folded Win32-stripped form of INV-DAG-8, so ids differing in both letter case and trailing characters are refused under this invariant, and the refusal is identical on every platform.
Edge cases: an exact duplicate id (reported as a duplicate, which check 2 reaches first), a case-colliding pair (reported under INV-DAG-9, which check 2 reaches first), ids differing in more than trailing spaces, dots, and letter case (accepted). A single id whose stripped form is empty, such as "..." or " ", is refused earlier, as a schema error under the safe path component rule, because on Windows it would name the tasks directory itself rather than a sandbox inside it.

### INV-DAG-11. Strip-to-empty path components rejected upfront
A declared path with a component made only of spaces and dots is rejected with exit code 3, naming the path. Win32 strips trailing spaces and dots from a component when it opens a file, so such a component is stripped to nothing and the path names the component's parent directory instead of a file. The refusal is a property of the single path, enforced in path validation, so it covers inputs, outputs, and sandbox relative executables identically on every platform. It is the path counterpart of the strip-to-empty task id refusal under INV-DAG-6.
Edge cases: a component that merely contains spaces or dots, such as `a b` or `c.d`, names a file and is accepted. The `.` component is normalized away and `..` is refused under the parent rule, both before this check, so the check sees only the remaining spellings (`...`, ` `, `. `, and their kin) in whole, middle, and final positions.

## 5. Execution invariants (RUN)

### INV-RUN-1. Hermetic environment
A child process observes exactly its declared env pairs, the three fixed defaults, and the runner-set `TMPDIR`, and nothing else. No host variable, including `PATH`, `HOME`, and locale variables, is present unless declared, and `PATH` and `HOME` can never be declared (INV-DAG-6), so they are never present.
Edge case: the test host exports a sentinel variable. A task that dumps its environment produces a blob whose content is checked pair by pair against the expected sorted set.

### INV-RUN-2. Fixed defaults hold
Every child observes `TZ=UTC`, `LC_ALL=C`, and `SOURCE_DATE_EPOCH=0`, whatever the host shell holds. A task printing its timezone and locale observes the fixed values under a host set to a different zone and locale.
Edge case: host `TZ` set to a non-UTC zone and `LC_ALL` set to a non-C locale during the test run.

### INV-RUN-3. Concurrent drain, raw bytes
Stdout and stderr are drained concurrently as raw bytes into separate blobs. Any interleaving and any byte content, including NUL bytes and invalid UTF-8, is preserved exactly. A child can fill both pipe buffers many times over without blocking.
Edge cases: 1 MiB on each stream in alternating writes, all output on stderr with stdout empty and the reverse, a child that writes and then sleeps (drains must not wait for exit to make progress, proven by the timeout case below).

### INV-RUN-4. Timeout enforcement
A task exceeding its `timeout_ms` is killed, reaped, and recorded with status `timed_out`. Deadlines are computed with `Instant::checked_add` so large schema-valid `timeout_ms` budgets up to `MAX_SAFE_INTEGER` never overflow or panic worker threads. Drain threads finish and are joined, surviving group members are terminated on timeout and when `ProcessGroup` drops on both Unix and Windows, dependents are skipped, and the CLI exits with code 1. No child or drain thread survives the run.
Edge cases. A task that floods both pipes and then sleeps past its deadline, a task that exits just before the deadline, `timeout_ms` absent, `timeout_ms` at `9007199254740991`, and a background group member spawned by a child that exits zero.

### INV-RUN-5. Worker-count independence
The same graph and inputs executed with 1 worker and with N workers produce byte-identical manifests, at a fixed cache disposition (INV-MAN-1). Scheduling affects wall-clock time only.
Edge case: a wide graph with many independent tasks of uneven duration, where completion order visibly differs between the two runs.

### INV-RUN-6. Failure propagation is exact
When a task fails or times out, exactly its transitive dependents are recorded `skipped`. Independent tasks still run. The manifest holds one record per spec task in all outcomes, and the run exits with code 1. Recording a skipped task puts the empty blob into the store through the normal put protocol, so every digest a skipped record names exists in the store the run produced. A manifest containing skipped records passes `verirun verify` against that store with exit code 0. The fault test for this invariant asserts that verification pass explicitly, because a skipped record whose empty blob was never put would fail its own verification.
Edge cases: a failure at the root of a chain, a failure in one branch of a diamond (the other branch and the join's other inputs still resolve, the join itself is skipped), a graph where everything fails, a run whose manifest holds only skipped records apart from one failed root, verified clean after the run.

### INV-RUN-7. Cache soundness
A cached task is reused only when its execution digest matches, its record is internally consistent (a succeeded status with exit code 0, the only pairing an execution files), its recorded artifact paths are the task's declared outputs, and every recorded output and log blob still exists, re-hashes correctly, and matches the byte length recorded in `ArtifactRecord.bytes`. A cache entry pointing at missing, corrupted, wrong-path, or wrong-length blobs is ignored and the task re-executes. Cache state can never change a manifest's meaning because a run served fully from cache and the same run executed cold produce identical manifests apart from the `cached` status markers defined in the record semantics, and identical artifact and log digests.
Edge cases. Delete one output blob of a cached task, re-run, and observe re-execution of that task. A cache record whose blobs all verify while naming wrong artifact paths or wrong `ArtifactRecord.bytes` is likewise ignored and the task re-executes. A cache record whose exit code disagrees with its succeeded status, or that carries no exit code, is likewise ignored and the task re-executes, because an execution files succeeded only for exit code 0.

### INV-RUN-8. One run per work root
A run holds its work root exclusively from admission to completion through a create_new lock file named `run.lock` in the work root. A second run against the same work root fails with `RunError::WorkLocked` before any task executes, and the CLI exits with code 3. The lock file is removed when the run ends, however it ends, so a later run over the same work root is admitted.
Edge case: a lock file planted in the work root before the run starts. The run refuses, no sandbox is created or touched, and the planted file is left in place, because a lock the run did not take is not the run's to remove.

### INV-RUN-9. Exit-code and status fidelity
When a spawned child process terminates with an operating-system exit code (`0` or nonzero), `TaskExecution.exit_code` and the resulting `TaskRecord.exit_code` record that exact signed integer value; when the child dies by signal on Unix, is killed at its deadline (`timed_out`), fails to spawn, or is skipped, `exit_code` is `None` (`null` in canonical JSON). A task files `status: "succeeded"` if and only if `!timed_out`, `exit_code == Some(0)`, and output collection succeeds (`failure_detail.is_none()`); any nonzero exit code or collection failure files `status: "failed"` with an empty `artifacts` list.
Edge cases: a child exiting with a specific nonzero code (`exit 7`) propagates `Some(7)` without setting `timed_out`, a child exiting `0` while missing a declared output files `status: "failed"` with `exit_code: 0` and empty `artifacts`, and a cache entry whose stored `exit_code` is missing or disagrees with `status: "succeeded"` is rejected and re-executed.

## 6. Sandbox invariants (SBX)

### INV-SBX-1. No parent traversal
A declared input or output path containing a `..` component is rejected during validation with exit code 3. No task input or output is ever read or written outside its sandbox.
Edge cases: `../escape`, `a/../../escape`, `a/../b` (rejected as well: any `..` component is rejected, not only escaping ones, so the rule has no judgement calls).

### INV-SBX-2. Absolute paths rejected
A declared path that is absolute is rejected during validation with exit code 3.
Edge cases: `/etc/passwd` as an output, a Windows-style rooted path on a Unix host (still a path string with components that fail the relative rule or the component rules).

### INV-SBX-3. Symlink path components rejected
At collection, every component of the joined path is opened relative to a held handle for its parent directory, starting from the sandbox root, not only the final path. At input materialization, every component of the joined path is examined with `symlink_metadata`, walking each prefix from the sandbox root. Any component that is a symbolic link fails the task at collection, or aborts materialization, whatever the link target and whatever its position in the path. At collection the examination is the open itself, so no component is ever opened through a path that was checked in a separate pass. Checking the final component alone is a known insufficient form of this invariant: a symlinked intermediate directory would carry the joined path outside the sandbox undetected.
Edge cases: a final-component link to a file inside the sandbox (still rejected), a final-component link to a file outside the sandbox, a dangling link, a link created by the task itself during execution pointing at a host file whose content must never enter the store, an intermediate directory component that is a symlink to a directory outside the sandbox (the escape this invariant exists to catch), an intermediate symlink to a directory inside the sandbox (still rejected, the rule admits no judgement about targets), and an intermediate symlink planted in the input area before materialization.

### INV-SBX-4. Collection is exact and metadata is normalized
Collection gathers exactly the declared outputs, in sorted path order. Each artifact record carries only relative path, content digest, byte length, and the executable bit. No timestamps, owners, or host paths appear in any record.
Edge cases: undeclared files in the sandbox (ignored), a declared output that is a directory (task fails), a declared output that never appears (task fails), an output with the executable bit set and one without, in one task.

### INV-SBX-5. Input materialization is verified
Inputs are copied into the sandbox from the store with hash verification during the copy. A stored input that fails verification aborts the run with exit code 2 before the task starts, naming the digest.
Edge case: corrupt one byte of an input blob in the store, then run a graph that consumes it.

### INV-SBX-6. The sandbox starts empty
Every execution starts from an empty sandbox. Before a task spawns, whatever a previous execution of the same task id left in its sandbox is removed whole, without following symlinks, so every artifact collection gathers can only have been written by the execution the record describes. A sandbox that cannot be cleared fails the task before it spawns, with the reason recorded as the task's failure detail.
Edge cases: an earlier run's file sitting at a declared output path while the current execution writes nothing there (the task fails as a missing output, and the stale file is never collected), read-only directories left by an earlier execution (still removed), and a leftover symlink at the sandbox path itself (unlinked as a link, its target untouched).

## 7. Manifest invariants (MAN)

### INV-MAN-1. Manifest byte determinism
Executing the same graph with the same inputs produces the same manifest bytes, and therefore the same manifest digest, regardless of worker count, completion order, and host workspace directory, at a fixed cache disposition. The cache disposition qualifier is normative, and the carve-out is exactly the one INV-RUN-7 defines: across different dispositions, manifests for identical work may differ only in task status fields (`cached` in place of `succeeded`) and in the record and root digests derived from those fields. Artifact digests, log digests, execution digests, and the task set are identical across dispositions. There are no timestamps or host values in a manifest to break this.
Edge cases: the two runs happen from different absolute workspace paths with different directory names, a warm-cache and a cold run of the same graph compared field by field to prove the difference is confined to status-derived fields.

### INV-MAN-2. Portability of the manifest digest
A manifest produced on one host verifies on another host against a store holding the same blobs. Nothing in verification depends on the producing host's paths, locale, timezone, or user.
Edge case: copy the store and the manifest digest to a fresh directory tree with different absolute paths and verify there.

### INV-MAN-3. Blob tamper detection
Flipping any single byte in any stored artifact, stdout, or stderr blob causes `verirun verify` to exit with code 2 and to report the expected digest, the actual digest, and the referencing task and path.
Edge cases: a flip in the first byte, the last byte, and a middle byte of blobs of each role, plus a truncated blob and an extended blob.

### INV-MAN-4. Manifest tamper detection
Flipping any single byte in the manifest blob itself causes verification to fail with exit code 2, either at the manifest re-hash step or at the canonical re-encode step. There is no byte position in a manifest whose change goes unnoticed.
Edge case: exhaustive single-byte flips across a small manifest, every position, in the fault suite.

### INV-MAN-5. Pointer swap and metadata tamper detection
Swapping two digest pointers inside a manifest (such as exchanging the stdout digests of two tasks or the artifact digests of two paths) or forging `ArtifactRecord.bytes` while recomputing the Merkle root causes verification to fail with exit code 2, at the Merkle root recomputation or at the blob byte-length check (`VerifyError::ArtifactSizeMismatch`), naming the inconsistent record.
Edge cases. Swapping digests of two blobs with identical lengths so length checks alone cannot catch it, and mutating `ArtifactRecord.bytes` with a recomputed Merkle root so root checks alone cannot catch it.

### INV-MAN-6. Merkle root correctness
The stored `merkle_root` equals the root recomputed from the record fields under the construction of ARCHITECTURE.md section 9.2, including the odd-leaf promotion rule and the empty manifest rule. A manifest whose root field alone is edited fails verification with both roots reported.
Edge cases: manifests with 0, 1, 2, 3, and 5 tasks (promotion at one and two levels), a root edited to the root of a different valid manifest.

### INV-BND-1. Canonical bundle framing determinism
`VRB1` bundles encode the 56-byte header, canonical manifest bytes, and referenced blobs in strict ascending `Digest` order, so exporting the same verified manifest twice yields byte-identical bundles across independent stores.
Edge case: two separate `verirun export` invocations over one manifest produce identical byte streams.

### INV-BND-2. Strict bundle wire and closure rejection
`decode_bundle`, `verify_bundle_bytes`, and the streaming verifier behind `verify-bundle` and `import` reject bad magic, unsupported versions, nonzero reserved flags, truncated payloads, trailing bytes, out-of-order or duplicate blob digests, unreferenced smuggled blobs (`ExtraneousBlob`), single-byte manifest or blob corruption, missing blobs, and artifact size mismatches, exiting `2` at the CLI with `--json` `kind` parity.
Edge cases: flipped magic byte, nonzero flags, appended byte, truncated tail, extraneous unreferenced blob, single-byte payload tamper, reversed blob order, and a duplicated blob record.

### INV-BND-3. Verify-before-write import isolation
`verirun import` verifies the entire `"VRB1"` bundle in memory before creating or mutating any file inside the destination `--cas` store. A tampered bundle fails at exit `2` and leaves a nonexistent `--cas` directory uncreated and an existing `--cas` tree untouched.
Edge case: `verirun import` on a 1-byte-tampered bundle targeting a fresh `--cas` path exits `2` with zero directories created.

### INV-BND-4. Offline verify-bundle parity
`verirun verify-bundle <file>` performs full cryptographic, canonical RFC 8785, Merkle root, and blob-closure verification offline without requiring or creating a CAS store, while reporting missing bundle file paths as exit `3` (`INV-CLI-1`).
Edge case: valid `.vrb` verifies at exit `0` offline, tampered `.vrb` exits `2`, missing `.vrb` path exits `3`.

## 8. Garbage collection invariants (GC)

### INV-GC-1. Pinned reachability is preserved
`verirun gc` verifies the blob hash, canonical encoding, and Merkle root of every pinned manifest before planning a sweep, aborting with exit code 2 if any pinned manifest is missing or invalid, and never deletes a blob reachable from a pinned manifest (including the manifest blob, its artifact and log blobs, and the `by-exec` record blobs its records use). `verirun pin` verifies a manifest before creating its pin, while `verirun unpin` removes a pin unconditionally.
Edge cases. A store where two manifests share most blobs and only one is pinned keeps the shared blobs and sweeps the unshared unpinned blobs past the grace threshold. A pinned manifest with a corrupted Merkle root aborts `gc` before any object is deleted.

### INV-GC-2. Grace protects in-flight work
An unreachable blob or temporary file younger than the grace threshold is never swept. Only age past the threshold makes an unreachable object a candidate.
Edge cases: an object one second below the threshold and one second above it, a fresh temporary file from a running put, `--grace-secs 0` (every unreachable object is a candidate).

### INV-GC-3. Stale temporary files are reclaimed
Temporary files under `tmp/` older than the grace threshold are deleted by gc, whatever put left them. Temporary files are never treated as reachable content.
Edge case: a temp file whose name embeds a digest that is also a pinned blob. The temp file is still reclaimed and the blob is untouched.

### INV-GC-4. Dry run deletes nothing
`verirun gc --dry-run` prints the exact plan a real run would execute and deletes no file. The store tree is byte-identical before and after a dry run.
Edge case: dry run followed by a real run on an unchanged store executes exactly the printed plan.

### INV-GC-5. An interrupted sweep is safe to rerun
A collection stopped at any point, by a crash, a kill, or an error, leaves a consistent store. The deletions already made are exactly a prefix of the plan in the sweep's deterministic order, every object not yet deleted is intact, and no reachable object is ever in the plan. A later collection replans from the live store and completes exactly the remaining work, and a collection after that finds nothing to do.
Edge case: a sweep interrupted after two of six planned deletions, simulated by deleting the plan's prefix directly, then rerun to completion with the pinned graph verified intact at every stage.

### INV-GC-6. A stale collection lock is broken, a fresh one refuses
The collection lock is debris once it is a day old, because a sweep is bounded work and no live collection holds its lock that long. A collection that finds a lock older than the threshold breaks it and proceeds. A lock younger than the threshold is a live collection and refuses, and the refusal names the remedy of removing the file when no collection is active. Ages are read against the collector's one clock read, and a lock dated in the future reads as fresh.
Edge case: a planted lock aged past the threshold by the fabricated now is broken and the sweep runs; a planted lock at the current now refuses with the remedy in its message.

## 9. CLI invariants (CLI)

### INV-CLI-1. Exit code totality
Every CLI outcome maps to exactly one documented code: 0 success or verified, 1 task execution or timeout failure or a differing `diff`, 2 integrity or tamper failure, 3 invalid schema, DAG, canonicalization, path, argument, or configuration error. No outcome exits with any other code, and argument parsing failures exit 3, never 2.
Edge cases: a usage error (exits 3), a tampered store under `verify` (exits 2), a timed out task under `run` (exits 1), a cyclic graph under `run` (exits 3).

### INV-CLI-2. JSON output parity
For every command, `--json` output carries the same information content as the text output, including digests, statuses, and error context. Malformed digest arguments, malformed `--input` bindings, and invalid `SIM_SEED` values likewise emit structured `error_json` on stdout when `--json` is passed. The JSON form is never the only place a failure is explained. The completions command is the exception for `SIM_SEED`, since it resolves no seed, so a malformed value cannot fail it and it emits its script object instead.
Edge cases. A verification failure rendered both ways names the same expected and actual digests in both, and malformed digest invocations under `--json`, and malformed `SIM_SEED` values on the store commands, emit valid JSON on stdout alongside the stderr message. Every integrity failure (exit 2) carries a `kind` in the JSON form naming its class, under every command and not only for verification failures: a collection refusal names the pinned manifest (`pinned_manifest_missing`, `pinned_manifest_invalid`), a store object failure under run, gc, or a store read is `object_missing` or `object_mismatch`, and a store named by verify or show but not there is `store_missing`.

### INV-CLI-3. Seed reporting and reproduction
Every store command prints its active seed. The completions command is the exception, because it prints a static script, touches no store, and resolves no seed. Seeded property and simulation runners produce byte-identical traces in separate processes at the same seed, and different traces at a different seed for generators with enough entropy to differ.
Edge case: the same seed passed once through `--seed` and once through `SIM_SEED` produces identical traces.

### INV-CLI-4. Diff semantics
`verirun diff` exits 0 for equivalent runs, 1 for runs that differ in any compared field, and 2 when either side fails verification. Its report names the differing tasks in task id order. Under `--ignore-cache-status`, a status difference between `succeeded` and `cached`, in either direction, does not by itself make two runs differ; every other compared field still decides.
Edge cases: a task present on one side only, a status change with identical digests, identical runs (exit 0), a corrupted side (exit 2, never reported as a mere difference).

### INV-CLI-5. Show verifies first
`verirun show` renders a manifest only after the verification of section 9.3 has passed over it in full. A manifest that fails any check, or is absent from the store, is never rendered in whole or in part; the command reports the verification failure and exits 2. A malformed digest argument exits 3, like every argument error.
Edge cases: a tampered artifact blob under a sound manifest (exit 2, empty stdout), an absent manifest (exit 2), a malformed digest (exit 3).

### INV-CLI-6. Attestation form and determinism
`verirun attest` verifies the manifest before attesting it, and emits the attestation deterministically: two invocations over the same manifest and store produce byte-identical output. By default the attestation is an in-toto Statement v1 whose predicate is SLSA Provenance v1.0, over the manifest and its task artifacts. With `--dsse` the same statement is wrapped in a DSSE envelope with payload type `application/vnd.in-toto+json` and an empty signatures list. `--builder-id` names the builder in the predicate, and a blank builder id is an argument error.
Edge cases: a corrupted manifest blob (exit 2, no attestation), a blank `--builder-id` (exit 3), the same manifest attested twice (byte-identical output).

### INV-CLI-7. Explain predicts without writing
`verirun explain` reports, for every task in the given run file, a disposition from a closed vocabulary: `cache_hit`, `spec_or_input_changed`, `upstream_changed`, `new_task`, or `uncached_same_digest`, computed against the baseline manifest named by `--against`, and names the baseline tasks the run file no longer contains as removed. The command is read-only against the store: it opens the store without creating it and writes no object, so the store's object count is unchanged by any explain invocation. A missing `--input` binding exits 3, and a baseline that fails verification is an integrity failure.
Edge cases: an identical run file and inputs (every task `cache_hit`), a changed input (the task `spec_or_input_changed`, its dependents `upstream_changed`), a task absent from the baseline (`new_task`), a baseline task dropped from the run file (named removed), a matching digest with no valid cache entry (`uncached_same_digest`), a missing input binding (exit 3), a corrupted baseline (exit 2).

### INV-CLI-8. Graph renders the validated DAG
`verirun graph` renders a run file's DAG only after the run file validates, in three forms over the same validated structure: Mermaid flowchart text, Graphviz DOT text, and a JSON form naming the format, the task order, and the edges with the artifacts each edge carries. A cyclic run file is rejected with exit 3, as INV-DAG-1 requires of every DAG consumer.
Edge cases: a two-task chain in all three forms (the edge names the artifact it carries), a cyclic run file (exit 3).

### INV-CLI-9. Events ride stderr, output unchanged
With `--events`, `verirun run` emits each task's lifecycle as one NDJSON object per line on stderr, `task_started` then `task_completed` with the task's final status, in the order the tasks start and complete. A task skipped because an upstream task failed never starts, and emits only its `task_completed`, with status `skipped`. Stdout carries exactly the run's ordinary output, so under `--json` the summary object parses from stdout exactly as it does without the flag. The seed line and any diagnostics share stderr with the events; event consumers take the lines that open a JSON object, as the Python SDK's parser does.
Edge cases: a two-task chain (four events, started and completed in task order), a task skipped after an upstream failure (a lone `task_completed`), `--events` with `--json` (the stdout summary unchanged).

### INV-CLI-10. Inspection verifies before output
`verirun cat` and `verirun extract` emit only verified content. Each reads its blobs through the store's verifying path, so a blob whose bytes no longer match its digest is convicted with exit 2 and the corrupted bytes are never written to stdout, to a `--output` file, or to the extraction directory. `cat` writes out a whole blob by digest, or one task's artifact when `--task` and `--artifact` are given together, one without the other being an argument error. `extract` materializes every artifact of a manifest, preserving executable bits where the platform has them, and refuses to overwrite an existing destination unless `--force` is passed.
Edge cases: a tampered artifact blob under `cat` and under `extract` (exit 2 in both), `--task` without `--artifact` (exit 3), extraction over an existing destination without `--force` (exit 3), an extracted script keeping its executable bit.

## 10. Latency and resource invariants (LAT)

### INV-LAT-1. Streaming throughput shape
Canonical encoding, hashing, and CAS transfer all stream in bounded chunks, so throughput benchmarks scale linearly with bytes and peak memory stays flat. The benchmarks for encoding, hashing, and put throughput are hand-rolled harnesses that time each workload with `std::time::Instant` and report throughput from the measured byte totals.
Edge case: benchmark inputs at two sizes an order of magnitude apart show the flat memory shape through the counting sink assertions of INV-CAS-8.

### INV-LAT-2. Pipe drain deadlock bound
A task writing unbounded output to both pipes is bounded by its timeout or by completion, never by a drain deadlock. The drain stress suite runs under a hard test deadline: exceeding the deadline is a failure, not a hang.
Edge case: 16 MiB split across both streams from a child that never closes either stream until the end.

### INV-LAT-3. Verification is single pass
Verifying a manifest re-hashes each distinct named blob exactly once, deduplicated by digest across all records, and recomputes each record digest exactly once. A blob shared by many records is read once per verify run, not once per reference. Verification cost is linear in distinct bytes plus record count. No blob is read twice in one verify run, and no record triggers a rescan of the store.
Edge case: a manifest with many tasks sharing one large blob reads that blob exactly once, proven by the counting reader in the test double, which also proves no record triggers a rescan of the whole store.

### INV-LAT-4. Validation precedes work
All validation errors (DAG family, SBX-1, SBX-2, CAN family) are reported before any sandbox is created, any blob is written, or any process is spawned. An invalid run leaves the store and the work directory untouched.
Edge case: a graph whose last task is invalid, run against a fresh store. The store stays empty.

## 11. Platform invariants (PLAT)

### INV-PLAT-1. Cross platform manifest identity
The same run spec, executed on Linux, macOS, and Windows, produces the same manifest digest whenever its named tools write identical bytes. The environment digest excludes host specific values, artifact records frame declared paths rather than host paths, and the `verirun-platform` seam keeps execution semantics equal across all three operating systems, so nothing host shaped reaches the manifest.
Edge cases. A portable two-task graph (`printf` and `tr`) produces one identical manifest digest across Linux, macOS, and Windows without platform conditionals, and the tutorial spec produces identical execution digests everywhere and identical manifest digests on Linux and Windows Git Bash.

## 12. Adversarial case catalogue

The cases below cut across families and are named here so the fault suites cannot quietly drop them:

- A run file that is valid JSON but not valid UTF-8 in a string (rejected by the parser with an offset).
- A task id that sorts differently in byte order than in locale collation (byte order wins everywhere).
- Two tasks whose outputs differ only by a `.` component (collision after normalization, INV-DAG-4).
- A child that replaces a declared output file with a symlink between the existence check and collection (the handle relative open at collection time is the one that counts, INV-SBX-3).
- A child that keeps a pipe open through a grandchild process after the child itself exits (drains see the pipe held open; the task is not complete until the pipes close or the deadline fires, INV-RUN-4).
- A store with a blob file whose name is a valid digest but whose permissions deny reading (verify reports an integrity class failure naming the digest, never a panic).
- A manifest digest given to `verify` that names no object in the store (exit code 2, reported as a missing manifest, never a panic or a code 3).
- Concurrent `run` invocations sharing one CAS root (INV-CAS-5 covers the writer side; pins and by-exec writes follow the same atomic rules).
- A GC sweep racing a put: the grace rule (INV-GC-2) is the specified protection, and the race test sets a long grace and asserts survival.

## 13. Traceability matrix

Enforcement key: P property test, F fault oracle, V unit or vector test, B benchmark (compile and smoke run in CI).

| Invariant | Enforcement | Test or benchmark | Milestone |
| --- | --- | --- | --- |
| INV-CAN-1 | V, P | `canonical_vectors::vec_utf16_discriminating_pair`, `canonical_prop::prop_key_order_matches_utf16_reference` in `crates/verirun-core/tests/` | M1 |
| INV-CAN-2 | V, P | `canonical_prop::prop_parse_encode_roundtrip`, `tests::canonical_json_handles_jcs_equivalence_and_rejects_bad_inputs` in `playground/src/lib.rs` | M1 |
| INV-CAN-3 | V, F | `canonical_vectors::vec_number_domain_boundaries`, `cli_exit_codes::fault_cli_integer_out_of_range_exits_3` in `crates/verirun-cli/tests/` | M1, M3 |
| INV-CAN-4 | V, P | `canonical_vectors::vec_rfc8785_appendix_b_in_domain`, `canonical_prop::prop_number_layout_matches_oracle` | M1 |
| INV-CAN-5 | V, P | `canonical_vectors::vec_escaping_table`, `canonical_prop::prop_no_unlisted_escapes` | M1 |
| INV-CAN-6 | F, P | `canonical_faults::fault_parser_rejection_table`, `canonical_prop::prop_parser_never_panics_on_truncation`, `tests::canonical_json_handles_jcs_equivalence_and_rejects_bad_inputs` in `playground/src/lib.rs` | M1 |
| INV-CAN-7 | F | `canonical_faults::fault_duplicate_key_rejected_at_construction` (core, M1), `cli_exit_codes::fault_duplicate_env_key_in_run_file` in `crates/verirun-cli/tests/` (exit 3) | M1, M3 |
| INV-HASH-1 | V | `digest_vectors::vec_domain_separation_prefixes`, `sha256_vectors::framed_blob_digest_matches_independent_hash` in `crates/verirun-store/tests/` | M1, Perfection 4 |
| INV-HASH-2 | P | `digest_prop::prop_tuple_framing_injective` | M1 |
| INV-HASH-3 | P, V | `digest_prop::prop_streaming_chunking_invariant`, `sha256_vectors::streaming_chunking_invariance_real_hash` in `crates/verirun-store/tests/` | M1, Perfection 4 |
| INV-HASH-4 | P, V | `digest_prop::prop_exec_tuple_sensitivity`, `digest_vectors::vec_exec_tuple_fixed` | M1 |
| INV-CAS-1 | F | `cas_faults::fault_crash_at_each_put_step` in `crates/verirun-store/tests/`, plus the recovery half `crash_recovery::fault_crash_recovery_store_stays_consistent` and `crash_recovery::fault_crash_recovery_pinned_manifest_survives` in `crates/verirun-store/tests/` | M1, M4 |
| INV-CAS-2 | F, V | `cas_faults::fault_put_call_order_recorded` in `crates/verirun-store/tests/`, `directory_sync::sync_directory_accepts_an_existing_directory` and `directory_sync::sync_directory_rejects_a_missing_directory` in `crates/verirun-platform/tests/` | M1, Perfection 4 |
| INV-CAS-3 | F | `cas_faults::fault_stored_object_write_attempt` | M1 |
| INV-CAS-4 | P, F | `cas_prop::prop_put_get_identity`, `cas_faults::put_stream_sized_returns_exact_byte_count` in `crates/verirun-store/tests/` | M1, 0.2.0 |
| INV-CAS-5 | F, P | `cas_concurrent::stress_parallel_identical_and_distinct_puts`, `cas_temp_names::puts_survive_debris_minted_under_a_reused_pid` in `crates/verirun-store/tests/` | M1, Perfection 4 |
| INV-CAS-6 | F | `cas_faults::fault_cross_device_tmp_refused` | M1 |
| INV-CAS-7 | F | `cas_faults::fault_source_mutation_after_put` | M1 |
| INV-CAS-8 | F, B | `cas_faults::fault_counting_sink_chunk_bound`, benchmark `cas_bench::bench_put_throughput` | M1, M4 |
| INV-CAS-9 | F | `cas_faults::fault_put_disk_full_at_write_step` | R3 |
| INV-DAG-1 | F | `dag_faults::fault_cycle_table` in `crates/verirun-core/tests/`, `cli_p1::graph_renders_mermaid_dot_and_json_and_rejects_cycles` in `crates/verirun-cli/tests/` | M2, Perfection 5 |
| INV-DAG-2 | F | `dag_faults::fault_missing_dependency` | M2 |
| INV-DAG-3 | F | `dag_faults::fault_duplicate_task_id` | M2 |
| INV-DAG-4 | F | `dag_faults::fault_colliding_outputs_incl_normalized` | M2 |
| INV-DAG-5 | F | `dag_faults::fault_first_error_stable` | M2 |
| INV-DAG-6 | F | `dag_faults::fault_schema_rejection_table` | M2 |
| INV-DAG-7 | F | `dag_faults::fault_case_colliding_paths` in `crates/verirun-core/tests/`, `cli_exit_codes::fault_case_colliding_outputs_exit_3` in `crates/verirun-cli/tests/`, `test_sdk::VerirunSdkTests::test_pipeline_builder_rejects_invalid_specs_upfront` in `python/tests/` | Successor |
| INV-DAG-8 | F | `dag_faults::fault_trailing_colliding_paths` in `crates/verirun-core/tests/`, `cli_exit_codes::fault_trailing_colliding_outputs_exit_3` in `crates/verirun-cli/tests/`, `test_sdk::VerirunSdkTests::test_pipeline_builder_rejects_invalid_specs_upfront` in `python/tests/` | Successor |
| INV-DAG-9 | F | `dag_faults::fault_case_colliding_task_ids` in `crates/verirun-core/tests/`, `cli_exit_codes::fault_case_colliding_task_ids_exit_3` in `crates/verirun-cli/tests/`, `test_sdk::VerirunSdkTests::test_pipeline_builder_rejects_invalid_specs_upfront` in `python/tests/` | Successor |
| INV-DAG-10 | F | `dag_faults::fault_trailing_colliding_task_ids` in `crates/verirun-core/tests/`, `cli_exit_codes::fault_trailing_colliding_task_ids_exit_3` in `crates/verirun-cli/tests/`, `test_sdk::VerirunSdkTests::test_pipeline_builder_rejects_invalid_specs_upfront` in `python/tests/` | Successor |
| INV-DAG-11 | F | `paths_faults::fault_stripped_to_empty_component_table` in `crates/verirun-core/tests/`, `dag_faults::fault_stripped_to_empty_path_components` in `crates/verirun-core/tests/`, `cli_exit_codes::fault_stripped_to_empty_path_component_exit_3` in `crates/verirun-cli/tests/`, `test_sdk::VerirunSdkTests::test_pipeline_builder_rejects_invalid_specs_upfront` in `python/tests/` | Audit 2 |
| INV-RUN-1 | F | `runner_env::fault_sentinel_variable_absent` and `runner_portable::environment_is_hermetic` in `crates/verirun-store/tests/` | M2, Perfection 4 |
| INV-RUN-2 | F | `runner_env::fault_fixed_defaults_under_hostile_host_env` | M2 |
| INV-RUN-3 | F | `runner_pipes::stress_both_pipes_past_capacity`, `runner_portable::streams_are_captured_byte_exactly` and `runner_portable::streams_at_volume_are_byte_exact` in `crates/verirun-store/tests/` | M2, M4, Perfection 4 |
| INV-RUN-4 | F | `runner_timeout::fault_timeout_kills_and_reaps`, `runner_timeout::fault_timeout_under_pipe_flood`, `runner_timeout::fault_max_safe_integer_timeout_does_not_overflow` in `crates/verirun-store/tests/`, `traversal::dropping_process_group_terminates_background_members` in `crates/verirun-platform/tests/`, `runner_portable::timeout_capture_is_an_exact_prefix`, `runner_portable::cut_stream_is_an_exact_prefix` (Unix only) and `runner_portable::timeout_kills_the_whole_tree` in `crates/verirun-store/tests/` | M2, M4, 0.2.0, Perfection 4 |
| INV-RUN-5 | P | `scheduler_prop::prop_worker_count_independence` | M2 |
| INV-RUN-6 | F | `scheduler_faults::fault_failure_propagation_sets`, `manifest_faults::fault_skipped_records_verify_clean` | M2 |
| INV-RUN-7 | F | `scheduler_faults::fault_cache_missing_blob_reexecutes`, `scheduler_faults::fault_cache_record_with_wrong_artifact_paths_reexecutes`, `scheduler_faults::fault_cache_record_with_wrong_artifact_bytes_reexecutes`, `scheduler_faults::fault_cache_record_with_disagreeing_exit_code_reexecutes`, `scheduler_faults::fault_cache_record_without_exit_code_reexecutes`, `scheduler_faults::fault_cache_hit_files_the_asking_tasks_id`, `scheduler_faults::fault_cache_hit_dependent_twin_files_its_own_id`, `scheduler_faults::fault_cache_hit_across_runs_names_the_asking_task` in `crates/verirun-store/tests/`, `cli_pin_and_inputs::run_with_inputs_and_pin_flag`, `cli_exit_codes::run_identical_twin_tasks_exit_0_and_name_both` in `crates/verirun-cli/tests/`, `test_sdk::VerirunSdkTests::test_cache_hit_across_runs_names_the_asking_task` in `python/tests/` | M2, Audit R2, 0.2.0, Audit 2 |
| INV-RUN-8 | F | `scheduler_faults::fault_work_root_lock_blocks_second_run` | Audit R2 |
| INV-RUN-9 | F | `runner_portable::exit_code_is_propagated`, `scheduler_faults::fault_cache_record_with_disagreeing_exit_code_reexecutes`, and `scheduler_faults::fault_cache_record_without_exit_code_reexecutes` in `crates/verirun-store/tests/` | 0.2.6 |
| INV-SBX-1 | F | `paths_faults::fault_parent_traversal_table` in `crates/verirun-core/tests/` | M2 |
| INV-SBX-2 | F | `paths_faults::fault_absolute_path_table` | M2 |
| INV-SBX-3 | F | `runner_collect::fault_symlink_output_rejected` in `crates/verirun-store/tests/`, `traversal::linked_component_is_rejected` and `traversal::traversal_never_collects_the_decoy_during_a_swap` in `crates/verirun-platform/tests/`, `runner_portable::linked_output_component_is_rejected` in `crates/verirun-store/tests/` | M2, Perfection W3, Perfection 4 |
| INV-SBX-4 | F | `runner_collect::fault_collection_exactness_and_metadata`, `runner_portable::nested_outputs_are_collected` in `crates/verirun-store/tests/` | M2, Perfection 4 |
| INV-SBX-5 | F | `runner_collect::fault_corrupt_input_aborts_before_spawn` | M2 |
| INV-SBX-6 | F | `runner_collect::fault_stale_output_from_earlier_run_not_collected` in `crates/verirun-store/tests/` | Audit R2 |
| INV-MAN-1 | P | `manifest_prop::prop_manifest_determinism_across_workers_and_workspaces` in `crates/verirun-cli/tests/` | M2 |
| INV-MAN-2 | F | `manifest_faults::fault_verify_from_relocated_store` in `crates/verirun-cli/tests/` | M3 |
| INV-MAN-3 | F | `tamper_suite::fault_bitflip_leaf_blobs` in `crates/verirun-cli/tests/` | M4 |
| INV-MAN-4 | F | `tamper_suite::fault_bitflip_manifest_exhaustive_small` | M4 |
| INV-MAN-5 | F | `tamper_suite::fault_digest_pointer_swaps`, `tamper_suite::fault_artifact_size_tampered_with_recomputed_root` in `crates/verirun-cli/tests/` | M4, 0.2.0 |
| INV-MAN-6 | V, F | `manifest_vectors::vec_merkle_shapes_0_1_2_3_5`, `tamper_suite::fault_root_field_edited` | M2, M4 |
| INV-BND-1 | V, F | `bundle::tests::encode_verify_roundtrip_is_deterministic` in `crates/verirun-core/src/bundle.rs`, `cli_bundle::export_verify_bundle_and_import_across_stores_with_pin_and_tamper_isolation` in `crates/verirun-cli/tests/` | 0.3.0 |
| INV-BND-2 | F | `bundle::tests::rejects_bad_header_trailing_order_and_extraneous_blobs`, `bundle::tests::rejects_single_byte_tamper_in_manifest_or_blob`, and `bundle::tests::rejects_out_of_order_and_duplicate_blob_records` in `crates/verirun-core/src/bundle.rs`, `bundle_stream::streaming_verifier_accepts_valid_and_rejects_order_and_duplicates` in `crates/verirun-store/tests/`, fuzz target `fuzz/fuzz_targets/bundle_parse.rs`, `tests::dag_session_caches_diffs_and_verifies_vrb1_attacks_and_drop` in `playground/src/lib.rs` | 0.3.0 |
| INV-BND-3 | F | `cli_bundle::export_verify_bundle_and_import_across_stores_with_pin_and_tamper_isolation` in `crates/verirun-cli/tests/`, `test_sdk::VerirunSdkTests::test_export_verify_bundle_and_import_sdk_roundtrip` in `python/tests/` | 0.3.0 |
| INV-BND-4 | F | `cli_bundle::export_verify_bundle_and_import_across_stores_with_pin_and_tamper_isolation` in `crates/verirun-cli/tests/` | 0.3.0 |
| INV-GC-1 | F, V | `gc_faults::fault_gc_preserves_pinned_reachability`, `gc_faults::fault_gc_corrupt_pinned_manifest_root_aborts` in `crates/verirun-store/tests/`, `cli_pin_and_inputs::pin_and_unpin_govern_garbage_collection` in `crates/verirun-cli/tests/`, `gc_plan::reachable_set_composition` and `gc_plan::sweep_candidates_respect_reachability_and_strict_grace` in `crates/verirun-core/tests/` | M3, 0.2.0, Perfection 4 |
| INV-GC-2 | F, V | `gc_faults::fault_gc_grace_boundary`, `gc_plan::sweep_candidates_respect_reachability_and_strict_grace` in `crates/verirun-core/tests/` | M3, Perfection 4 |
| INV-GC-3 | F, V | `gc_faults::fault_gc_reclaims_stale_tmp_only`, `gc_plan::temp_staleness_uses_the_same_strict_comparison` in `crates/verirun-core/tests/` | M3, Perfection 4 |
| INV-GC-4 | F | `gc_faults::fault_gc_dry_run_deletes_nothing` | M3 |
| INV-GC-5 | F | `gc_faults::fault_gc_interrupted_sweep_rerun_completes` | R3 |
| INV-GC-6 | F | `gc_faults::fault_gc_breaks_a_stale_lock_and_sweeps`, `gc_faults::fault_gc_fresh_lock_refuses_and_names_the_remedy` | Audit R16 |
| INV-CLI-1 | F | `cli_exit_codes::fault_exit_code_table`, `cli_exit_codes::fault_verify_and_show_refuse_a_missing_store` in `crates/verirun-cli/tests/`, `cas_faults::fault_open_existing_refuses_missing_root`, `cas_faults::fault_open_existing_refuses_partial_layout`, `cas_faults::open_existing_opens_a_real_store` in `crates/verirun-store/tests/`, `cli_verify_access::fault_verify_reports_unreadable_manifest_not_missing` and `cli_verify_access::fault_verify_reports_unreadable_blob_not_missing` in `crates/verirun-cli/tests/`, `cli_completions::invalid_and_missing_shell_exit_3_with_json_parity` in `crates/verirun-cli/tests/`, `cli_inspect::cat_streams_and_verifies_blobs_and_artifacts`, `cli_inspect::logs_streams_stdout_stderr_and_json` and `cli_inspect::extract_writes_files_preserves_exec_and_convicts_tamper` in `crates/verirun-cli/tests/`, `cli_p1::attest_emits_deterministic_in_toto_and_dsse_and_detects_tamper`, `cli_p1::explain_reports_hits_input_changes_cascades_new_and_removed_without_cas_writes` and `cli_p1::graph_renders_mermaid_dot_and_json_and_rejects_cycles` in `crates/verirun-cli/tests/` | M3, Perfection 2, Perfection 4, Perfection 5 |
| INV-CLI-2 | F | `cli_exit_codes::fault_json_parity_on_failure`, `cli_exit_codes::fault_json_parity_on_argument_and_seed_errors`, `cli_exit_codes::fault_gc_missing_pinned_manifest_exit_2_with_kind`, `cli_exit_codes::fault_gc_invalid_pinned_manifest_exit_2_with_kind`, `cli_exit_codes::fault_run_missing_input_object_exit_2_with_kind`, `cli_exit_codes::fault_run_mismatched_input_object_exit_2_with_kind`, `cli_exit_codes::fault_verify_and_show_refuse_a_missing_store` in `crates/verirun-cli/tests/`, `test_sdk::VerirunSdkTests::test_gc_missing_pinned_manifest_carries_kind` in `python/tests/`, `cli_completions::invalid_and_missing_shell_exit_3_with_json_parity` in `crates/verirun-cli/tests/`, `cli_verify_access::fault_verify_reports_unreadable_manifest_not_missing` and `cli_verify_access::fault_verify_reports_unreadable_blob_not_missing` in `crates/verirun-cli/tests/`, `cli_inspect::logs_streams_stdout_stderr_and_json` in `crates/verirun-cli/tests/` | M3, 0.2.0, Audit 2, Perfection 2, Perfection 4, Perfection 5 |
| INV-CLI-3 | P, F | `cli_seed::prop_seed_trace_reproducibility`, `cli_seed::seed_defaults_to_zero_and_prints_when_unsupplied` | M3, Perfection 6 |
| INV-CLI-4 | F, V | `cli_diff::fault_diff_semantics_table`, `cli_diff::diff_ignore_cache_status_and_artifact_delta_details`, `gc_plan::diff_reports_presence_status_and_digest_changes_in_id_order` and `gc_plan::diff_of_identical_manifests_is_empty_and_exec_only_changes_do_not_count` in `crates/verirun-core/tests/` | M3, Perfection 4 |
| INV-CLI-5 | F | `cli_show::fault_show_verifies_before_display` | R5 |
| INV-CLI-6 | F | `cli_p1::attest_emits_deterministic_in_toto_and_dsse_and_detects_tamper` | Perfection 6 |
| INV-CLI-7 | F | `cli_p1::explain_reports_hits_input_changes_cascades_new_and_removed_without_cas_writes`, `cli_p1::explain_reports_uncached_same_digest_for_a_failed_baseline_task` | Perfection 6 |
| INV-CLI-8 | F | `cli_p1::graph_renders_mermaid_dot_and_json_and_rejects_cycles` | Perfection 6 |
| INV-CLI-9 | F | `cli_p1::run_with_events_emits_ndjson_to_stderr_while_preserving_stdout_json`, `cli_p1::run_with_events_marks_skipped_dependent_without_starting_it` | Perfection 6 |
| INV-CLI-10 | F | `cli_inspect::cat_streams_and_verifies_blobs_and_artifacts`, `cli_inspect::extract_writes_files_preserves_exec_and_convicts_tamper` | Perfection 6 |
| INV-LAT-1 | B | `canonical_bench::bench_encode_throughput`, `cas_bench::bench_hash_throughput` in the owning crates' `benches/` | M4 |
| INV-LAT-2 | F | `runner_pipes::stress_unbounded_output_under_deadline`, `runner_pipes::stress_never_closes_pipes_at_full_size` | M4, R3 |
| INV-LAT-3 | F, B | `manifest_faults::fault_verify_single_pass_counting_reader`, benchmark `cas_bench::bench_verify_throughput` | M4 |
| INV-LAT-4 | F | `dag_faults::fault_invalid_run_leaves_store_untouched`, `cli_pin_and_inputs::invalid_input_bindings_leave_store_and_work_untouched` in `crates/verirun-cli/tests/` | M2, 0.2.0 |
| INV-PLAT-1 | F | `platform_identity::tutorial_spec_manifest_digest_is_platform_identical`, `platform_identity::portable_spec_manifest_digest_is_identical_across_all_platforms` in `crates/verirun-store/tests/` | Perfection W5, 0.2.0 |
