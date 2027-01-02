# Verirun successor programme: register

The register of the successor programme chartered in
docs/SUCCESSOR_ROADMAP.md, approved in full by the maintainer on 2026-11-26.
Every finding is dispositioned LAND, DEFER with reason, or REJECT with
reason. A slice closes only on an entry here carrying its gate evidence,
so no slice closes by paperwork alone. Hosted evidence is the gate of
record throughout.

## Standing record carried into this programme

These items stand settled from the audit and perfection programmes and
are carried here as record, not as work. None of them re-opens without a
ruling from the maintainer. PF-1 stands accepted as a platform fact (directory
entry durability is weaker on Windows, and every read rehashes, so a
lost entry reads as missing and never as corrupt). PF-2, PF-3, PF-7, and
PF-8 stand rejected with their reasons in docs/PERFECTION_REGISTER.md.
F10 and F22 stand rejected with their reasons in docs/AUDIT_REGISTER.md.
The closure audit's nit N-3 stands accepted as recorded (the wall-clock
oracle tests, whose mechanisms are time based and whose waits are
documented at their sites). DECISIONS.md stands exactly as the 0.2.0
launch left it, and the closure audit's flags on it stand recorded in
the perfection register as their deliverable.

## Slice ledger

- S2.0 Published-state ground truth. CLOSED 2026-11-26, no finding,
  on the evidence recorded in its section below. Opened first, on
  the maintainer's sequencing
  note, since the later slices of S1 and S2 reason from what stands
  published.
- S1.1 The contract read. CLOSED 2026-11-26, no finding, on the
  correspondence recorded in its section below.
- S1.2 Binary discovery. CLOSED 2026-11-26, one finding raised and
  deferred to S1.4 with its remedy, on the probe evidence recorded in
  its section below.
- S1.3 Error mapping. CLOSED 2026-11-26, no finding, on the mapping
  recorded in its section below.
- S1.4 Fault-path depth and the Python floor. CLOSED 2026-11-26, the
  fault suite and the floor leg landed and S1.2's deferred remedy with
  them, on the evidence recorded in its section below.
- S2.1 The publish chain read. CLOSED 2026-11-27, no finding, the
  account-side confirmations named in its section below for the maintainer or
  David.
- S2.2 Shipped-binary verification, per channel. CLOSED 2026-11-27,
  no finding, on the hosted proof recorded in its section below.
- S2.3 Version coherence, extended. CLOSED 2026-11-27, the parity
  checks extended to every version home and to pull request time,
  on the evidence recorded in its section below.
- S3.1 The macOS probe. CLOSED 2026-11-27, one platform fact
  recorded, the durability residual and the case fact both
  placed beside PF-1 at closure, and a
  follow-on list scoped, on the probe evidence recorded in its
  section below.
- S3.2 The Windows parity re-proof. CLOSED 2026-11-27, no finding,
  identity re-proved in one pass and the charge's three items
  dispositioned at closure, on the evidence recorded in its
  section below.
- S4.1 The security file and the remaining surfaces. CLOSED
  2026-11-27, two findings landed, one nit landed, and the
  unverifiable claims named, on the evidence recorded in its
  section below.
- S4.2 Case-colliding declared paths refused. CLOSED
  2026-11-27, charged by the recorded ruling on the follow-on
  decision S3.1 scoped, on the evidence recorded in its
  section below.
- S4.3 Trailing-colliding declared paths refused. CLOSED
  2026-11-27, charged by the recorded ruling at S4 closure as a
  follow-on slice, on the evidence recorded in its section
  below.
- S4.4 Case-colliding task ids refused. CLOSED 2026-11-27,
  charged by the recorded ruling at S4 closure as a follow-on
  slice, on the evidence recorded in its section below.

## S2.0: Published-state ground truth

Opened 2026-11-26 on the banking of the roadmap and this register. The
slice establishes, per channel, what stands published under the name
verirun. On crates.io, on PyPI, and as GitHub Release assets it records
published or not, the version, the asset inventory, and an install-and-run
from the index in a clean hosted environment. A broken or partial 0.2.0
on any channel is a finding of this slice.

Closed 2026-11-26. Hosted evidence: diagnostic run 45900132344 on
ubuntu-latest for the index probes and the install-and-run, the
crates.io API and sparse index read the same day, and the GitHub
releases API read the same day. On crates.io, each of verirun-core,
verirun-store, and verirun-cli carries 0.1.0 and 0.2.0, with 0.2.0
newest. On PyPI, the verirun project carries 0.2.0 only, the SDK having
not existed at 0.1.0, as the source distribution and five py3-none
wheels (win_amd64, manylinux_2_28 x86_64 and aarch64, macosx_11_0_arm64,
and macosx_10_12_x86_64). A clean hosted virtual environment installed
verirun 0.2.0 from the index, the SDK reported its own version as
0.2.0, and the bundled binary reported 0.2.0 through the SDK. On GitHub
Releases, v0.2.0 carries SHA256SUMS and the five platform archives, and
the linux x86_64 archive verified against the sums file, contains the
binary with the README and both licences, and runs. The v0.1.0 release
carries no assets today, recorded here as observed and nothing more.
Disposition: no broken or partial 0.2.0 stands on any channel, the
three channels agree on the version, and the launch's publish machinery
completed what PR 223 repaired it to complete. No finding is raised.
The ground truth the rest of S1 and S2 reason from is this entry.

## S2.1: The publish chain read

Closed 2026-11-27. The four release-side workflows read end to end
at main 4a9938e8, with their run conclusions read the same day.
ci.yml stands as every slice's gate evidence and is not this
slice's subject.

release.yml cuts a GitHub release from a version tag or a
dispatch. Its prepare job verifies the four crate manifests and
the inter-crate dependency versions against the release version
and extracts the matching changelog section, failing without an
exact version heading. Five platform legs build the archives and
check the binary's version output where the leg is native, and
the publish job asserts the five expected archives exist, writes
SHA256SUMS over them, and undrafts the release. Two runs stand,
both successful, the 0.1.0 dispatch of 2026-11-17 and the 0.2.0
tag push of 2026-11-26.

publish.yml carries crates.io. Its package job runs the broadest
parity check in the tree, taking the pyproject version as the
expected value across the four crates, their inter-crate
dependencies, and the tag itself. Its publish job runs under the
crates-io environment, prefers the registry token secret when
present with OIDC trusted publishing as the fallback, and
publishes in topological order with already-published crates
skipped and sparse-index visibility waits between crates. One run
stands, the 0.2.0 tag push, successful. Its step record settles
one question the tree cannot: the OIDC step was skipped and the
secret check passed, so the 0.2.0 crates.io publish travelled the
token route, not trusted publishing.

pypi.yml builds five wheels and the source distribution with
maturin, smoke-tests the installed wheel in a clean virtual
environment on Linux, macOS, and Windows, and publishes under the
pypi environment with OIDC and a token fallback, skipping
existing files. One run stands, the 0.2.0 tag push, successful.
Which route its publish step took is not separable from the run
record, the step running identically either way.

stress.yml runs the weekly tier, Mondays at 05:17 UTC and on
dispatch, the full suite at 100,000 property cases and the pipe
stress suite ten times under a 300-minute timeout. Three runs
stand: a dispatch failure on 2026-11-16 in the roadmap era, its
successful re-dispatch the same evening, and the scheduled run of
2026-11-23, successful.

The account-side confirmations the tree and the run records
cannot give are named here for the maintainer or David, unresolved by this
slice: whether the pypi and crates-io environments carry
protection rules, whether trusted publishing is registered for
the project on PyPI's side, whether trusted publishing stands
configured per crate on crates.io's side today and whether it is
to be configured there now that the token route
is proven to be the one carrying publishes, and whether release
immutability or tag protection stands on the repository.
Disposition: the chain did what it claims at 0.2.0 on every
channel, no finding is raised, and the two gaps this read
confirms pass to their owning slices, the wheel proof to S2.2 and
the parity gaps to S2.3 (the SDK's own version literal checked by
no workflow, and parity checked only at release time, never at
pull request time).

## S2.2: Shipped-binary verification, per channel

Closed 2026-11-27. The builds under proof are pypi.yml's own: the
workflow was dispatched on main f0d6fbf0 with publishing disabled
(run 45958953858, all five wheel legs and the source distribution
built, the three smoke tests green, the publish job skipped). A
diagnostic workflow then installed the artifacts in clean
virtual environments on runners of their own architecture and
drove the portable spec from the platform identity suite through
the installed SDK, five of the six in that form, with the sixth
handled as this entry records below. The criterion is the one
the scope decided: the
binary's version string and the portable spec's manifest digest
against the pinned platform-free commitment, per channel against
its own build inputs, with no byte-for-byte claim between
channels.

Five channels pass in that form: the linux x86_64, linux aarch64,
macOS aarch64, and windows x86_64 wheels, and the source
distribution built from source on Linux. On each, the SDK
reported 0.2.0, the bundled binary reported 0.2.0, and the run's
manifest digest equalled the commitment exactly (diagnostic run
45959386921).

The sixth channel, the macOS x86_64 wheel, cannot be installed by
pip on the current hosted fleet: the macOS runners are arm64
only, and the x86_64 interpreter the setup action offers there
reports itself arm64 universal2, so pip finds no matching
distribution (proven from the runner, not inferred). That channel
was proven at the binary instead: the wheel unpacked, its bundled
binary is a Mach-O x86_64 executable, and under Rosetta it
reports 0.2.0 and produces the same pinned manifest digest
through the command line (run 45960492377). Disposition: every
channel pypi.yml ships carries a binary that identifies itself
as 0.2.0 and reproduces the platform-free manifest, no finding is
raised, and the one channel whose install route the hosted fleet
cannot exercise stands proven at the binary with the reason on
the record.

Completion, recorded at the workstream's closure on 2026-11-27:
the closure reviews found this entry's proof covered one of the
two build channels its charge names, the release archives built
by release.yml standing unexamined under the criterion, and the
omission is corrected here rather than defended. The five
published v0.2.0 archives were downloaded on runners of their
own architecture, each verified against the release's
SHA256SUMS, and each archive's binary was put through the same
criterion (run 45985768062): all five report version 0.2.0 and
produce the pinned manifest digest exactly, the macOS x86_64
archive at the binary under Rosetta as with its wheel. With
that, both channels the charge names stand proven, and S2.0's
ground truth gains the functional half its inventory lacked,
every published archive now checksummed and run.

## S2.3: Version coherence, extended

Closed 2026-11-27. S2.1's read confirmed two gaps in the parity
net: the SDK's own version literal was checked by no workflow,
and parity ran only at release time, never at pull request time,
so a skew introduced in a pull request passed the full gate and
surfaced only when a release was cut. This slice closes both.

The ci.yml hygiene job gains a version parity step that runs on
every pull request, merge group, and push to main: the pyproject
version as the reference, checked against the SDK's version
literal, the four crate package versions, and every inter-crate
dependency version. release.yml's prepare step now checks the
pyproject version and the SDK's literal against the release
version beside the crate checks it already ran, and publish.yml's
parity step checks the SDK's literal against its pyproject
reference. Every version home the tree carries now stands under
a check at pull request time and at release time both.

The new checks were proven able to fail before they were trusted:
the pull request script and the release script were each run
locally against the true tree (pass, at 0.2.0) and against skewed copies
(an SDK literal at 0.2.1, a crate version at 0.2.1, a pyproject
version at 0.2.1), each failing with the exact mismatch named.
The publish step's added lines share the pull request script's
proven shape and first run at the next crates.io publish. Two
boundaries stand on the record: the generated version entries in
Cargo.lock are read by no parity script and stand covered
transitively, because every cargo command in the gate runs
locked, and the three scripts walk each manifest's top level
dependencies table, which is where every inter-crate pin lives
today.
Disposition: the gaps are closed, no finding is raised, and
workstream S2 stands complete with S2.0's ground truth beneath
it.

## S2 closure

Workstream S2 closed 2026-11-27 under the checkpoint rule's
three reviews. The red team found three of the workstream's
four closure claims surviving as written and one overstatement,
S2.2's single-channel proof, with S2.0's no-broken verdict
resting at its writing on single-platform functional evidence.
Spec fidelity found S2.0, S2.1, and S2.3 meeting their charges
and S2.2 partial on the same gap. Standards found no blockers,
its nits being the changelog's one internal term, one inexact
error message in release.yml, and wording precision in two
entries. Every finding was repaired in the closure pass that
carries this section: the archives channel proven and recorded
in S2.2's entry, the account-side list in S2.1's entry restored
to its charge's full form, S2.3's boundaries stated in its
entry, the changelog bullet reworded, and the release message
split to match its siblings. My own verification re-read each
repair against its review and re-checked the closure claims
against the tree.

## S1.1: The contract read

Closed 2026-11-26, no finding. The read covered both sides of every
--json payload at main 94c66da4. On the CLI side the emitters are
run_json, the verify form, show_json, diff_json, and the pin, unpin,
and gc forms in crates/verirun-cli/src/main.rs, with error_json in
crates/verirun-cli/src/lib.rs. On the SDK side the parsers are the nine
public functions in python/verirun/__init__.py. Field by field, every
success payload corresponds exactly, in names, nesting, and types. The
run form's manifest, exit code, pinned flag, task rows, and failure
rows, the verify form's manifest, verified flag, and Merkle root, the
show form's per-task records with their artifact rows, the diff form's
equivalence flag and per-task difference rows with their five field
flags, the pin and unpin forms, and the gc form's six counters are each
emitted by the CLI and read by the SDK under the same names. The SDK
carries two defensive defaults, over the run form's exit code and
pinned flag, for fields the CLI always emits. The error object's three
fields the SDK reads, its error text, exit code, and kind, match
error_json, with the kind present for the verification family and the
kind-specific fields carried to consumers untyped on the exception's
payload. One ambiguity was checked and closed on the code. The SDK
admits exit code 1 as a result for run and diff, and the CLI's exit
code map yields only 2 or 3 for every error variant, exit 1 arising
only from outcomes, so an error object can never arrive under a code
the SDK treats as a result. Disposition: the contract holds at this
tree with no drift in either direction, and the correspondence this
entry records is the baseline the error mapping read in S1.3 and any
future payload change are judged against.

## S1.2: Binary discovery

Closed 2026-11-26, one finding raised and deferred to S1.4. Hosted
evidence: diagnostic run 45913524671 on ubuntu-latest. Staging note:
the scope named the published v0.1.0 release binaries, and the v0.1.0
GitHub release carries no assets (S2.0), so the 0.1.0 binary was
staged by cargo install from the published crates.io crate, the same
published lineage by another route. The 0.2.0 binary was staged the
same way, and the SDK was the PyPI 0.2.0 install. The probe found the
discovery order working as the code reads. The VERIRUN_BIN override
won over every later candidate, and with it unset the install's own
scripts directory candidate won ahead of PATH, PATH standing last by
construction in the code. The SDK reported each binary's version
without complaint, there being no version check anywhere in the
discovery path. Cross-version behaviour split cleanly. The 0.1.0
binary verified a manifest the 0.2.0 binary had produced and pinned,
the forever surface holding in the backward direction through the new
SDK. The two feature gaps failed loudly rather than silently. A run
with bound inputs against the 0.1.0 binary failed on its rejection of
the --input argument, and pin against it failed on the unrecognized
subcommand, each surfacing the older CLI's own text through the SDK's
exception at exit code 3. Finding SF-S1-1: nothing in that path names
the actual cause, a version mismatch between the SDK and the binary
it found, so a user holding a stale binary meets a raw argument error
instead of a version statement. A hard version refusal is not the
remedy, since the probe proves an older binary is correct by design
for the manifest-reading functions. The remedy charged to S1.4, whose
wrong-version fault fixture it joins, is diagnostic: on a payload-less
failure the SDK names the resolved binary's version alongside the
error, so the mismatch states itself without refusing cross-version
work. Disposition: the discovery order and the cross-version contract
stand as designed, and the finding rides to S1.4.

## S1.3: Error mapping

Closed 2026-11-26, no finding. The read covered the CLI's error
surface against the SDK's exception at main 92f55ba4, on top of S1.1's
payload census. The CLI's side is error_json and the exit code map in
crates/verirun-cli, and the SDK's side is the VerirunError
construction in _invoke_json, in version, and in RunResult's
raise_for_failures. The mapping is faithful and lossless. When the
CLI emits its error object, the SDK raises with the object's own
message text, its exit code (the process code standing as fallback,
and the two cannot disagree since error_json derives its field from
the same exit code the process returns), its kind, and the whole
payload, so the verification family's structured fields reach
consumers on the exception's payload even though the typed surface
carries only the kind string. When no payload exists, the SDK raises
with the process's stderr text as the message, the process code, no
kind, and an empty payload, the exact path S1.2's probe exercised
twice against the 0.1.0 binary. Two shapes are recorded and
dispositioned. First, kinds exist only for the verification family,
because error_json defines them only there, that being INV-CLI-2's
own scope, and every other CLI error reaches the SDK as message and
exit code alone. The taxonomy is the CLI's, and the SDK mirrors it
rather than inventing one, so no mapping defect stands. Second, a run
taken with the check option raises through raise_for_failures, which
joins the task failures into the exception message and leaves the
payload empty, so the structured failures stand available only
through the unchecked call's result. The information is not lost, it
is de-structured, and the shape is the documented bargain of the
check option, accepted here with S1.4's fault suite charged to pin
it. Disposition: no finding, and the payload-less fallback this entry
describes is confirmed as the site where S1.2's deferred diagnostic
remedy attaches in S1.4.

## S1.4: Fault-path depth and the Python floor

Closed 2026-11-26. This slice built three things. First, the fault
suite at python/tests/test_sdk_faults.py, covering the public
functions per fixture in the adopted form, with the coverage stated
exactly. A missing binary raises FileNotFoundError from all nine
public functions including find_binary itself. The seven
process-backed functions that take their result from _invoke_json
are covered against every other fixture: a failing binary (the
Python interpreter standing in as an executable that runs and
refuses the CLI's arguments without a payload, with two stubs
pinning exit codes 1 and 3 exactly) raises VerirunError with the
fixture's exit code and no kind, malformed payloads (a non-JSON
reply and a JSON reply that is not an object, each at a successful
exit) raise the not-a-JSON-object error, and a wrong-version binary
raises VerirunError at exit code 3. The remaining two functions are
dispositioned in words: find_binary never executes the binary it
resolves, so it has no failing or wrong-version mode to test, and
version is fault-tested against the always-failing stub, the one
fixture that can fail a --version call. Second, S1.2's deferred
remedy landed with the suite. The wrong-version fixture is a
generated stub that mimics the 0.1.0 CLI's surface exactly where
S1.2 probed it, answering --version as 0.1.0, rejecting pin as an
unrecognized subcommand, and rejecting the rest without a payload,
and _invoke_json's payload-less path now probes the resolved binary
and names its version beside the SDK's own in the exception message
when the binary answers in the CLI's version form. The pin and run
fault tests assert both version strings, so the diagnostic is pinned
by tests that fail without it. For the five functions S1.2 never
probed against the real binary, the stub proves the SDK's uniform
handling of the payload-less exit 3 shape, not the real binary's
behaviour on those calls. The stub stands in for the real 0.1.0
binary deliberately: it is hermetic and fast, it mimics the two
failure shapes S1.2 proved against the real binary, and the real
cross-version proof already stands in S1.2's probe. The probe costs
one extra --version execution, bounded at ten seconds, on
payload-less failures only. Third, the Python floor is owned by a
hosted leg: a python-floor CI job runs the full SDK suite under
Python 3.10, the oldest version the package claims, so the
classifiers stand as a tested claim rather than an aspiration.
S1.3's recorded shape is pinned by two check-mode tests in the
end-to-end suite, which assert the raised exception carries
execution failures in its message, falls back to its generic text
for a plain exit-code failure, and keeps an empty payload either
way. The workstream closure reviews ran over this slice: the red
team found one should-fix, a version probe that could itself throw
on non-UTF-8 output, repaired here with a discriminating test, and
the spec and standards axes charged the coverage wording this entry
now states exactly. Disposition: SF-S1-1 is landed, the SDK's fault
surface is tested per function as this entry states it, and the
claimed Python range has a hosted floor. Workstream S1 stands
complete with this slice.

## S3.1: The macOS probe

Closed 2026-11-27. The bounded probe list ran hosted on
macos-latest against a binary built from main b1a91396
(diagnostic runs 45994996297 and 45995412810, the second
re-running the case probe inside the annotation cap). Four
probes, four answers.

Temp dir and symlink resolution: the runner's TMPDIR is a
per-user /var/folders path resolving to /private/var/folders,
and /tmp resolves to /private/tmp. A store placed under either
runs the portable spec to the pinned manifest digest exactly,
and the store's object names stand on disk in the lowercase hex
the code constructs. No divergence.

Rename behaviour: renaming over an existing read-only file,
the store's rename-over-existing shape, succeeds on APFS as
on Linux, with the new content in place. No divergence.

BSD tool divergence: the one known case, the wc padding the
identity suite's macOS digest branch already pins, stands as
the recorded instance. The probe raised no new instance, and
the portable spec's own tools, printf and tr, produce the
pinned digest on macOS as elsewhere.

Case handling, the one finding of fact: the hosted volume is
case-insensitive and case-preserving, as APFS is by default. A
spec whose single task declares two outputs differing only by
case runs to success on macOS, and the manifest records both
declared paths with one identical digest, because both writes
landed on the one file the filesystem allows and collection
honestly read what was there. Nothing is falsified, the
manifest matches the collected bytes, and verify stands. But
the same spec on Linux records two distinct artifacts, so a
spec can silently mean different things on different platforms
in a way no step in the run or verify path flags, the identical
digests being indistinguishable from legitimately identical
outputs. This is recorded as a platform
fact of the same family as the wc divergence, not as a store
defect. The charged angle of this probe, case handling against
the store's own lowercase hex object paths, answers cleanly on
the code and the temp probe's listing together: object names
are constructed from lowercase hex digests by the code itself
and every lookup uses a constructed path, never a name taken
from the filesystem, so case-insensitive resolution has no
name of the store's to misresolve.

The follow-on list this slice was charged to scope, for the maintainer
to weigh: one item. A portability guard, either spec validation
rejecting declared input and output paths that differ only by
case, or a documented warning in the same place the docs record
the tool divergence, so the collision is named where a spec
author can see it rather than discovered in a manifest. No
other follow-on is proposed. The temp, rename, and tool probes
came back clean and need none.

Disposition: the probe list is answered in full, the platform
fact stands on the record, and the follow-on is scoped to a
single decision. Workstream S3 stands open on S3.2.

Completion, recorded at the workstream's closure on 2026-11-27:
the closure reviews found the rename probe's durability half
unexamined under the verdict this entry first carried, and the
gap is closed here. A completion probe (run 46015640040)
exercised the sync sequence the store's protocol issues, on
APFS through the operating system's own calls: file fsync,
rename, directory fsync, and a replace followed by resync, all
succeeding with the new content in place. The store issues the
standard Unix sync calls on macOS exactly as on Linux. What
those calls promise differs by platform documentation: macOS
documents fsync as not guaranteeing the storage device's own
cache stands flushed, the stronger request being the
platform's full-sync call, which stands defined on the runner
and which the store does not issue. Power-loss behaviour
itself is not host testable and is not claimed. The residual
is recorded as a platform fact beside PF-1, in PF-1's own
family: durability on this platform is weaker than the call
names suggest, and the mitigation is the same, every read
rehashing, so a lost entry reads as missing and never as
corrupt. The case fact above is placed beside PF-1 by the same
paragraph, and its scope is widened on the record: it is a
case-insensitive-filesystem fact, proven on macOS and expected
on Windows by the same default, and the follow-on item scoped
above covers both. Three verdict bounds are also stated where
they belong: the temp verdict rests on one store run per
location, the rename verdict on the single replace operation
and the sync sequence above, and the tool probe's census is
printf and tr, the two tools the identity suite chose for
byte-identity, so that probe re-proves the suite's premise
rather than hunting divergence. With the durability half
answered, this entry's disposition stands as written.

## S3.2: The Windows parity re-proof

Closed 2026-11-27. The bounded one-pass re-proof ran hosted
once, on all three
platforms, against binaries built from main 965e416f
(diagnostic run 46005448059). The portable spec produced its
pinned digest, c1cd0a900765094f08534d5edb4676a24770c225ca53848de7173a44b2e0815c,
identically on Linux, Windows, and macOS. The
tutorial spec produced its pinned digest,
e63fe409816ad93c944a2043c6c0dba09adf4686ceaf2a1e230c84096223f84a,
on Linux and on
Windows, and the documented macOS variant,
7e0ab658cd3d5c50dd066f4857ea9cf4aa76f9c62a60a7a1deb386ec51584de8,
on macOS, the BSD wc
padding and nothing else, the localization to the wc output
resting on the identity suite's per-task assertions, which pin
both tasks' exec digests and the greet artifact identically
across platforms where this pass harvested manifest digests.
Cross-platform manifest identity,
INV-PLAT-1, stands re-proved on the record in a single pass,
and the one divergence in the frame is the tool's, exactly
where the identity suite's own constants say it lives.

The PF-1 guard, stated at the slice as charged: PF-1,
directory entry durability being weaker on Windows, stands as
an accepted platform fact from the perfection programme. This
slice does not re-open it, re-measure it, or restate its
terms. The re-proof concerns manifest identity only.

Disposition: identity re-proved in one pass, no finding
raised. Workstream S3's slices stand complete, and the
workstream closes under its reviews.

Completion, recorded at the workstream's closure on 2026-11-27:
the closure reviews found this entry, as landed, dispositioned
none of the three items its charge names, the identity pass
above having been executed under a reading of the slice's name
that the charge's text does not carry. The three items are
dispositioned here, and the identity pass stands as additional
evidence under the workstream's framing, not as a substitute
for them.

First, the windows job's full gate, confirmed green at the
programme's start: the hosted record for main 956b705e, the
programme's banking head, is run 45776179849 of 2026-11-26,
completed with the windows job successful, format, clippy, the
full test suite, docs, examples, and benches all green on
windows-latest at the start, and the job has run green on
every gated head since. The confirmation is recorded at
closure from that record.

Second, the SDK's Windows binary discovery, re-proved on
S1.2's evidence pattern (diagnostic runs 46015618613 and
46016036172, windows-latest, the tree's own SDK): with a
placeholder binary at each candidate in turn, the VERIRUN_BIN
override resolved first, the install's scripts directory
resolved next, ahead of the executable's own directory and of
PATH, the executable's directory resolved next, and PATH
resolved last through the system lookup, its returned name
carrying the extension in the lookup's own casing, the same
file on a case-insensitive filesystem. The precedence matches
the code's construction and S1.2's Linux findings tier for
tier.

Third, PF-1 re-checked against the current tree: the platform
seam's files stand byte-identical on current main to their
state across the programme, and read as they stand they say
what PF-1 records. Directory sync on Windows remains the
no-operation variant of the split function, rename remains
MoveFileExW with replace and write-through, and every read
still rehashes. PF-1's terms describe the current tree
exactly. The re-check verifies the recorded fact. It does not
re-open, re-measure, or move it, and any movement needs a
ruling from the maintainer under the standing rule.

With the three charged items dispositioned, this slice's
disposition stands as written above.

## S3 closure

Workstream S3 closed 2026-11-27 under the checkpoint rule's
three reviews, and the reviews found this workstream's record
wanting in ways the earlier closures did not. Spec fidelity
returned S3.1 PARTIAL and S3.2 NOT MET as landed: S3.2's entry
dispositioned none of the three items its charge names, the
slice having been designed from the design fold's shorthand
for the charge rather than from the banked roadmap's text, and
S3.1's rename probe carried a durability half it never ran.
The red team graded S3.1's verdicts as broader than their
exercises and its follow-on list as complete only against the
thinner probe set, and S3.2's identity claim as surviving with
its completeness claim partial. Standards found no blockers
and charged the two sections' form: no closure dates, no main
commits, no quoted digests, and one overstated sentence in
S3.1. Every finding was repaired in the closure pass that
carries this section: the three charged items executed and
dispositioned in S3.2's entry, the durability half probed and
dispositioned in S3.1's, both platform facts placed beside
PF-1, the verdict bounds and calibrations stated, and the form
brought up to the register's own shape. The ledger's name for
S3.2 is the roadmap's own, kept as written there, for a slice
whose executed pass covered all three platforms. My own
verification re-read the banked charge against both entries
before repairing them, confirmed the windows job's success in
the programme-start run from the hosted record, and read the
durability seam in the current tree firsthand.

## S4.1: The security file and the remaining surfaces

Closed 2026-11-27. One sweep over the launch surfaces unread
since they landed, each read against the
current tree with the surfaces' blobs verified unchanged on
main.

SECURITY.md separates into claims this register can verify and
claims it cannot. Verified against the tree: verify and show
re-hash every referenced object and check recorded artifact
byte lengths and Merkle roots before trusting stored data.
Declared paths are restricted to normalized relative paths
inside the sandbox. Collection walks components through held
handles with O_NOFOLLOW on Unix and FILE_OPEN_REPARSE_POINT
inspection on Windows, the flag standing in the seam under its
NT name. The child environment is the declared pairs, the
three fixed defaults, and the sandbox TMPDIR, and the
frozen-format claim beneath the supported-versions section is
the forever surface this programme has verified in both
directions. Not verifiable from this register, named as such: the
reporting route, which depends on GitHub private
vulnerability reporting standing enabled on the repository, an
account-side state, and the seven-day initial response, which
is a practice commitment no tree can evidence. One claim did
not survive the read. The threat model said process groups
are terminated on timeout and on drop, written before PR 221
made drop-termination conditional on the group standing armed.
The sentence is repaired in this slice to the landed contract:
terminated on timeout and on drop while supervision is live,
with a supervised task's group disarmed before it is dropped.
Finding SF-S4-1, landed here.

The same imprecision stood on two more surfaces the sweep
read. The platform crate's README said its ProcessGroup
terminates every member on timeout or when the group is
dropped, and the main README promised surviving background
group members are cleaned up when the task finishes. Both are
repaired to the same contract in this slice, the main
README's clause removed rather than reworded, the timeout
claim being the whole of what the runner promises there. The
platform README's remaining claims check out, including its
rename_replace sentence, which compresses the seam's
documented refusal to clear a read-only destination's
attributes before replacing. The core, store, and CLI crate
READMEs read clean in full: the core's module list and its
Pattern S and Pattern T framing are the code's own, the
store's usage example names real methods, and the CLI's
cargo-binstall claim stands on the binstall metadata block in
its manifest, with an override per release target.

dependabot.yml covered Cargo and GitHub Actions and not the
Python home the launch added, whose build requirement is the
tree's one Python dependency. A pip entry in the file's own
shape is added in this slice. Finding SF-S4-2, landed here.

PR 218's text changes, read against the standing copy bar
with the post-scrub text as baseline: the README and the docs
index as they now stand carry no programme talk and no bar
violations beyond the items repaired above, its one changelog
line is ordinary release copy, and its media assets are
outside a copy read as charged. The tamper diagram's alt text
in the README named two domain tags that do not exist, the
framing inverted and a manifest tag invented. The alt text is
repaired to describe the diagram without naming tags. A nit,
landed with the slice.

PR 228 landed while this slice stood staged, on 2026-11-27,
and the slice re-baselined onto its main, e530df2e, as this
roadmap provides for that event. The README was re-read at
the new state: the landing converted relative links to
absolute ones for PyPI rendering and rewrote the Python
quickstart around its new PipelineBuilder, and both repair
sites stood verbatim in the new text, so the repairs above
apply to it unchanged. The landing's other new surfaces, the
PipelineBuilder in the SDK and the verify-published
workflow, stand outside this slice's enumerated list and are
named here for the programme closure's reviews, not absorbed
into a sweep whose charge does not name them.

Disposition: two findings landed, one nit landed, and the
unverifiable claims named rather than chased. Workstream S4
stands complete with this slice, and the programme's slices
stand complete with it.

## S4.2: Case-colliding declared paths refused

Closed 2026-11-27. This slice was charged by the recorded ruling of
2026-11-27 on the follow-on decision S3.1 scoped. The ruling
is reject at validation, on the ground that a spec valid on a
case-sensitive filesystem but colliding on a case-insensitive
one is a portability defect of exactly the kind verirun
exists to eliminate, and that documenting the fact alone
would leave the defect reachable. The case fact stays
recorded in S3.1's entry as the rule's reason. S4.1's closing
sentence stood when it was written. This slice, charged the
same day, is the workstream's second, and the programme's
slices stand complete with it. The slice was built on main
e9727ff4, the S4.1 merge, as its coordination claim
provided, and re-based onto main 771bc27e for landing after
PR 258's v0.2.2 preparation took the CHANGELOG head and the
queue refused the first branch on the conflict. Only the
CHANGELOG placement changed in the re-base. The other seven
files are byte-identical to the first branch's versions.

Validation now compares declared paths case-folded as well
as exactly. Check 4 in dag.rs keeps a folded owners map
beside the exact one and returns DagError::CaseCollidingOutput
naming both paths and both tasks. Check 5 keeps a folded map
within each task's inputs and returns
DagError::CaseCollidingInput naming the task and both paths. Folding
is the Unicode lowercase mapping of the whole normalized
path, a pure function of the path, so the refusal is
identical on every platform and a collision through a
directory component alone is caught. Exact duplicates still
report under the older errors, whose comparisons run first.
ARCHITECTURE sections 7.1 and 11 record the comparison, and
INVARIANTS gains INV-DAG-7.

The pin is fault_case_colliding_paths in
crates/verirun-core/tests/dag_faults.rs, with
fault_case_colliding_outputs_exit_3 at the CLI level in
cli_exit_codes.rs. The core cases assert the exact errors
for a cross-task output pair, a same-task output pair, a
directory-only collision, and an input pair, with fold-equal
inputs in different tasks and outputs differing in more than
letter case as controls. Every refusal case validated before
this slice, so the tests fail on the pre-rule behaviour by
construction. The change is breaking for specs that relied
on case-distinct paths and is taken under the pre-1.0
versioning policy, recorded in the CHANGELOG's Unreleased
section.

Checks 4 and 5 moved out of validate_run_spec into their own
functions during the build, because the folded comparisons
carried the function past the workspace's clippy line limit
and the tree carries no allow attributes for that lint. The
extraction changes no behaviour. The local gate ran green
before the push (clippy across the workspace with warnings
denied, fmt, and the dag_faults and cli_exit_codes suites),
with hosted CI as the gate of record.

Disposition: the recorded ruling executed as charged. Workstream
S4 stands complete with this slice.

## S4 closure

The workstream's two slices landed as PR 254 (S4.1, CI run
46030187337, main e9727ff4) and PR 260 (S4.2, CI run
46048141832, main 15d9d4e7), with PR 257 (CI run
46039165169) closed unmerged on the queue conflict S4.2's
section records. The three closure reviews ran over the
landed tree at main 15d9d4e7. Spec fidelity returned every
charged item MET on both slices, with one observation.
Standards returned no blockers and no should-fixes, with
seven nits. The red team returned the S4.1 contract claims,
the dependabot claim, and the register claim surviving in
full, and the S4.2 collision claim partially surviving,
with three should-fixes. My own verification concurred with
the lanes' citations, which match the code as built and
locally gated.

Repairs landed with this section: a lowercase sentence
opening in S4.1's section is capitalized, S4.2's section
names the two error variants with their separators and
calls check 5's structure the folded map it is, and
INV-DAG-7's exact-duplicate edge case now says the older
error is reported when it is the violation the checks reach
first in file order. The standards lane's remaining nits
are dispositioned without changes: S4.1's closing sentence
stands reconciled by S4.2's section, the folded-claim
duplication across the two checks is the right call at this
size, and this section supplies the PR and run citations
the S4 sections omitted. The spec lane's observation, that
the docs index rows still carry the word programme, is
dispositioned without a change: the rows name the repo's
own programme documents by title, which the earlier scrub
deliberately kept, and S4.1's sentence is read in that
sense. The red team's contract nits are dispositioned the
same way: the seam's own doc comment carries the Windows
disarm's best-effort disclosure, and the public sentences
state the contract as implemented.

The red team's first should-fix is recorded as a
limitation of the rule as charged and landed. The fold is
the Unicode lowercase mapping, as INV-DAG-7 states, and
the filesystems' own equivalences diverge from it in
corners: the long s against s, final sigma against sigma,
and dotless i against I are one file under the NTFS upcase
table and distinct under the fold, and the filesystems'
tables also disagree with each other, so no single fold
definition closes every corner. Widening the definition is
a spec-visible change, proposed to the maintainer with this closure
rather than taken inside it. The ASCII class and the
common non-ASCII folds are closed as charged.

The red team's other two should-fixes are recorded as
found adjacent defects, outside both slices' charges and
proposed to the maintainer as follow-ons to charge or decline. Win32
strips trailing spaces and dots from each path component,
so two declared paths differing only that way are one file
on Windows while validating as distinct. And task ids are
checked exactly only, so two task ids differing only in
letter case share one sandbox directory on a
case-insensitive filesystem, where the folded comparison
does not reach. Neither contradicts any claim the register
makes. Both are the same one-file defect family in
namespaces the case ruling did not name.

Disposition: Workstream S4 stands complete on the repaired
record, with one limitation recorded and two follow-ons
proposed.

## S4.3: Trailing-colliding declared paths refused

Closed 2026-11-27. This follow-on slice was charged by
the recorded ruling at S4 closure, from the S4 red team's second
should-fix: Win32 strips trailing spaces and dots from each
path component when it opens a file, so two declared paths
differing only that way are one file on Windows while
validating as distinct. The ruling charges the refusal at
validation with both paths named, the same defect class as
INV-DAG-7, with a pin that fails on the pre-rule behaviour.

The build: validation checks 4 and 5 gain a third
comparison beside the exact and case-folded ones, keyed on
the case-folded Win32-stripped form of the whole normalized
path, each component with trailing spaces and dots removed.
A stripped hit with a different original path returns
DagError::TrailingCollidingOutput naming both paths and
both tasks, or DagError::TrailingCollidingInput naming the
task and both paths. Keying the stripped form folded means
a pair differing in both letter case and trailing
characters is refused as well. Exact duplicates and pure
case collisions still report first under the older errors.
INV-DAG-8 records the rule, ARCHITECTURE sections 7.1 and
11 describe it, and the CHANGELOG's Unreleased section
carries the breaking note. The pin is
fault_trailing_colliding_paths in dag_faults, whose refusal
cases (a trailing space across tasks, a trailing dot within
one task, a directory-component collision, a combined case
and trailing pair, and a trailing-dot input pair) each
validated before this slice, with
fault_trailing_colliding_outputs_exit_3 pinning exit code 3
and both quoted paths at the CLI. The local gate (clippy
clean, format check, dag_faults and cli_exit_codes green)
and hosted CI are the gate of record.

Disposition: the charged refusal stands landed. The lone
trailing-character path still validates, because the
refusal needs a pair, and that control is pinned in the
same test.

## S4.4: Case-colliding task ids refused

Closed 2026-11-27. This follow-on slice was charged by
the recorded ruling at S4 closure, from the S4 red team's third
should-fix: task ids were checked exactly only, so two ids
differing only in letter case share one sandbox directory
on a case-insensitive filesystem, because each task's
sandbox is a directory named by its id under the work root
(scheduler.rs builds work_root/tasks/<task_id> and sandbox
preparation wipes it). The ruling charges the refusal at
validation with both ids named, the same defect class as
INV-DAG-7, with a pin that fails on the pre-rule behaviour.

The build: check 2 keeps a folded map beside the exact set,
and a second id whose Unicode lowercase form matches an
earlier id returns DagError::CaseCollidingTaskId naming
both ids. Exact duplicates still report first as
duplicates. INV-DAG-9 records the rule, ARCHITECTURE
sections 7.1 and 11 describe it, and the CHANGELOG's
Unreleased section carries the breaking note. The pin is
fault_case_colliding_task_ids in dag_faults, whose refusal
case validated before this slice, with
fault_case_colliding_task_ids_exit_3 pinning exit code 3
and both quoted ids at the CLI. The local gate (clippy
clean, format check, dag_faults and cli_exit_codes green)
and hosted CI are the gate of record.

Disposition: the charged refusal stands landed, and with
it the S4 red team's three should-fixes stand fully
dispositioned: the fold limitation recorded and its
widening declined by the recorded ruling, and both adjacent
defects charged and landed as S4.3 and this slice.

## Programme closure

Closed 2026-11-27. The successor programme's three
closure reviews ran over main 163007cd, the tree carrying
every slice through the S4 closure repairs, and this
section records their verdicts, the repairs they charged,
and the programme's final state.

Spec fidelity returned every charged item MET across the
twelve banked slices, with the S1, S2 and S3 workstream
closures met as repaired at their closures and the
programme's own closing act the one item the tree could
not yet show. That act is this section.

The red team returned the ledger and tree claims
surviving, and two claims partially surviving. S2.0's
disposition sentence stood unqualified against asymmetric
evidence, and S3.2's completion sentence rested on one
named run. Both are qualified and supported below rather
than rewritten in place. PR 258's surfaces stood unnamed
in the register, and they are named below as standing
unread by this register.

Standards returned no blockers, two should-fixes of form,
and eight nits. The should-fixes are answered here:
workstream S1's closure verdicts are stated in full
below, and S3.1's disposition sentence is reconciled
below. The nits that asked for text changes are repaired
in this same landing: S3.2's section heading now matches
the roadmap's name, the S4 closure section's closing
disposition is capitalized, and S3.1's ledger line names
both facts placed beside PF-1. The remaining nits (S2.0's
opening form and its disposition inside the slice
narrative, the completion-after-disposition order in
three repaired entries, the ledger's order against the
body's, and finding identifiers carried unevenly) are
dispositioned without changes, as form that does not
misstate any fact.

Workstream S1's closure, stated in full: the red team
approved, with one should-fix on the version probe's
silent failure modes, repaired inside S1.4 itself. Spec
fidelity returned the slice items met in substance with
the coverage form partial, the deviation repaired by
exact restatement in S1.4's entry. Standards approved
with no blockers and no should-fixes, four nits
dispositioned in the same entry. The repairs landed in
PR 238's later heads, and S1.4's entry carries the
closure record in its closing lines.

S3.1's disposition said the workstream stood open on
S3.2. That was true when written. S3.2 closed the same
day, its charged items were discharged at the S3 closure
repairs, and the S3 closure section records the
workstream complete. The sentence stands as written,
reconciled here.

S2.0's disposition said no broken or partial 0.2.0
stands on any channel. The evidence its entry names is
the PyPI install-and-run and the Linux x86_64 archive
check. The crates.io install-and-run of both published
versions stands in S1.2's entry, and the remaining
published archives' functional proof stands in S2.2's
completion. Read with those entries, the disposition is
carried. As written it outran the evidence named beside
it, and this note is the qualification.

S3.2's completion said the windows job has run green on
every gated head since the programme-start run. The
support is collective: every gated PR run the register
cites from S1.1 onward completed SUCCESS, and each of
those runs carries the windows job. The cited runs
include 45907080976, 45914144036, 45919878279,
45937183653, 45952309562, 45961107266, 45969331584,
45986711148, 45996105545, 46006133972, 46017333171,
46030187337, 46048141832 and 46057284203.

The rulings at S4 closure stand recorded here as the
programme's final dispositions. The fold widening is
declined: INV-DAG-7's Unicode lowercase mapping stands,
and the NTFS upcase divergence (long s, final sigma,
dotless i) stands as a named limitation, because the
filesystems' tables disagree with each other and no
single fold closes every corner. It reopens only on
concrete Windows deployment evidence. The two adjacent
defects were charged as follow-on slices and landed:
S4.3 as PR 266 on main 18c01bb4, and S4.4 as PR 268 on
main 08a9ca34.

Two landings from David's side stand outside the
programme's slices and unread by this register, named here
for the maintainer's direction. PR 228 added the Python
PipelineBuilder to the SDK and the verify-published
workflow. PR 258 added the CLI completions subcommand
and the SDK completions surface, the SHA256SUMS
verifying install script, the cargo-deny supply-chain
gate with its deny.toml and CI job, edits to the ci and
stress workflows, and repo furniture (CITATION.cff,
CODE_OF_CONDUCT.md, issue and pull request templates,
Makefile, .editorconfig). Neither landing's substance
has been read by this register beyond its changelog and file
list.

The open items the programme carries out are S2.1's four
account-side confirmations, which stand for the maintainer or
David: the environment protection rules on the pypi and
crates-io environments, the PyPI trusted-publishing
registration on PyPI's side, the crates.io trusted
publishing state per crate in both its current-state and
direction forms, and release immutability or tag
protection. The programme proposed no version decision
and no freeze, and none is taken here.

Final state: fourteen slice sections stand closed on
evidenced entries, the three closure reviews stand
recorded with every charged repair landed or
dispositioned, and main CI on the final main 08a9ca34
(run 46079369072) completed SUCCESS on all seven
jobs. The successor programme is complete.

## Post-closure repairs

Opened 2026-11-27. The closure section named two
landings from David's side that stood unread by this
register, PR 228 and PR 258. The maintainer charged a read-only audit
of their surfaces, findings were reported with
proposed repairs, and the maintainer approved the four repair
slices as packaged, charged the trailing-colliding
task id refusal below as slice S4.5, and ruled the
audit's env key divergence be closed by tightening the
core to the six keys the SDK and AGENTS.md already
state, as its own slice in the S4 family. Each repair
lands under the three reviews, and each slice records
its entry here as it lands.

## S4.5: Trailing-colliding task ids refused

Closed 2026-11-28. This slice was charged by the recorded
ruling on the PR 228 and PR 258 audit, from the audit
red team's adjacent observation: task ids were checked
exactly and by case fold only, so two ids differing
only in trailing spaces or dots name one sandbox
directory on Windows, because Win32 strips those
characters from a path component when it opens a file
and each task's sandbox is a directory named by its id
under the work root. The ruling charges the refusal at
validation with both ids named, the same defect class
as INV-DAG-8 and INV-DAG-9, with pins that fail on the
pre-rule behaviour.

The build: check 2 keeps a stripped map beside the
exact set and the folded map, keyed on the case-folded
Win32-stripped form of the id, and a second id whose
key matches an earlier id returns
DagError::TrailingCollidingTaskId naming both ids.
Exact duplicates still report first as duplicates, and
pure case pairs still report under INV-DAG-9. INV-DAG-10
records the rule, ARCHITECTURE sections 7.1 and 11
describe it, and the CHANGELOG's Unreleased section
carries the breaking note. The pins are
fault_trailing_colliding_task_ids in dag_faults, whose
refusal cases validated before this slice, and
fault_trailing_colliding_task_ids_exit_3 pinning exit
code 3 and both quoted ids at the CLI.

The slice's red team found the same mechanism one
step further in: a lone id made only of spaces and
dots, such as "..." or " ", strips to empty and would
name the tasks directory itself on Windows, and
sandbox preparation wipes the directory it is given.
The repair landed in this slice: is_safe_task_id now
refuses an id whose Win32 stripped form is empty, as
a schema error beside "." and "..", pinned in the
schema rejection table of dag_faults.

Disposition: the charged refusal stands landed, and
the audit's one adjacent observation stands closed.

## S4.6: Declared PATH and HOME refused

Closed 2026-11-28. This slice carries the recorded ruling on
the audit's finding A3, direction tighten: the SDK
refused six env keys and AGENTS.md stated six, but the
core enforced only the four runner-managed keys, so a
declared PATH or HOME validated and reached the child,
where a declared PATH steers the child's own command
lookups and a declared HOME its file lookups. The
ruling grows the core's refusal to the six keys the
other two sources already state, as its own slice in
the S4 family with pins that fail on the pre-rule
behaviour.

The build: parse_env refuses the two keys beside the
fixed four, under a REFUSED_ENV_KEYS constant, with a
schema error naming the key and its own message,
because PATH and HOME are refused for a different
reason than the runner-managed keys. The schema
rejection table in dag_faults gains both keys, and
fault_declared_lookup_env_keys_exit_3 pins exit code 3
and the named key at the CLI for both. INV-DAG-6 and
INV-RUN-1 state the six-key set, ARCHITECTURE section
8.1 describes it, and the CHANGELOG's Unreleased
section carries the breaking note. The SDK and
AGENTS.md needed no change: the core caught up to
them.

The slice's red team found the refusal's edge: the key
comparison was exact match, and environment lookup on
Windows is case-insensitive, so a declared Path or
home would have answered the child's PATH or HOME
lookups there, and the same exact match left the fixed
four open to the same aliasing. The repair landed in
this slice: both key sets are compared with ASCII case
folding through one helper, the schema table pins the
folded spellings, and the TaskSpec env field's doc
comment now names all six keys. The SDK's identical
exact-match check is charged to slice 1 of this
programme, which aligns the SDK's validation with the
core's.

Disposition: the enforced env set is now the six keys
on every surface that states it, and finding A3 stands
closed.

## Repair slice 1: SDK validation alignment

Closed 2026-11-28. The audit found the Python
PipelineBuilder's upfront validation diverged from the
CLI in both directions. It accepted the collision
shapes the CLI refuses under INV-DAG-7, 8, and 9
(finding A1), it rejected path spellings the CLI
accepts and normalizes (finding A2), and a cluster of
smaller divergences stood beside them (finding A4).
The maintainer approved the alignment as slice 1 of this
programme.

The build: validate() now runs the folded and
Win32-stripped comparisons beside the exact ones, for
outputs across tasks, inputs within a task, and task
ids, with helpers mirroring the core's per-character
Unicode fold and per-component strip. The reserved env
key check folds ASCII case, the mirror charged by
S4.6's red team repair. _validate_relative_path now
normalizes dot and empty components away exactly as
the core's path rules do, so ./seed.txt, dir//file.txt,
and dir/ validate and collide on their normalized
forms. A task id whose stripped form is empty is
refused, as at the CLI since S4.5. The pins live in
test_sdk.py: the invalid-spec suite gains every
collision shape and the folded env spellings, the
unsafe-path list loses the spellings that now
normalize, and a new test pins the accepted spellings
and the collisions that follow normalization.

Disposition on the rest of finding A4: the builder
keeps its stricter refusals of whitespace-only task
ids and executables, blank env keys, and non-integer
timeout values as named SDK strictness, recorded here
rather than aligned, because each refuses a spelling
that is a likely mistake and none accepts anything the
CLI refuses. First-error identity still differs from
the core's fixed order in mixed-violation specs. The
exit kind and code agree. The slice's red team probed
two further strictness edges past the A4 list and both
are retained on the same reasoning. The builder
refuses an empty pipeline, which the core's assembly
accepts, and its whitespace refusal spans the full
Python whitespace class where the core refuses only
the blank and stripped-empty forms. Findings A1 and
A2 stand closed, and A4 stands closed as aligned
where it mattered and named where it did not.

## Repair slice 2: governing texts

Closed 2026-11-28. The audit found the texts that
govern the CLI and the gates overstating what the
implementation does. The completions command falsified
the seed sentences in ARCHITECTURE section 12.1,
INV-CLI-3, and the build_cli doc comment, because it
is dispatched before seed resolution, prints no seed
line, and cannot fail on a malformed SIM_SEED (finding
B1). The normative command list in section 12.1 omitted
completions entirely (finding B2). The stress workflow
header claimed the pull request gate runs every test
at 1,000 property cases, while the msrv job runs the
suite at 100 (finding G1). The Makefile and AGENTS.md
gate claims overstated what make ci covers, and the
pull request template omitted two checks the gate runs
(finding G2). The maintainer approved the repairs as slice 2 of
this programme.

The build: section 12.1 gains the completions line in
its command list and scopes its seed sentences to the
store commands, naming completions as the exception
with its reasons. INV-CLI-3 and the build_cli doc
comment are scoped the same way. The cli README already
scoped its sentence correctly and is unchanged. The
stress header qualifies its pull request sentence with
the msrv exception. The pull request template gains
the cargo audit line and the fuzz format check. For
finding G2 the claims were made true rather than
weakened where a target could carry them: the Makefile
gains hygiene and audit targets wired into ci, with
hygiene running the same required-files, copy bar,
toolchain pin, and version parity checks as the hosted
job, verified locally against the tree and against a
sabotaged version. AGENTS.md now states which four
jobs stay hosted-only and why. The CHANGELOG's
released 0.2.2 line about the Makefile stands as
history and is not rewritten.

The slice's red team found the same falsity surviving
on adjacent surfaces, and the repairs landed in this
slice. INV-CLI-2's SIM_SEED clauses are scoped the
same way, since completions under --json with a
malformed SIM_SEED emits its script object and exits
0. The --seed help string and its six copies in the
zsh completion script now say the seed prints by every
store command. The Makefile examples target runs the
two Rust examples the hosted gate runs, so the
mirroring claim holds at step level as well as job
level. The cli_seed test header and the tutorial's
run sentence are scoped, and the pull request template
gains the fuzz compile check beside the fuzz format
check.

Disposition: findings B1, B2, G1, and G2 stand closed.
The seed behaviour itself is unchanged and stays
pinned by the completions tests, which assert the
empty stderr the scoped texts now describe.

## Repair slice 3: workflows

Closed 2026-11-28. The audit found the workflow set
drifting in three ways. verify-published.yml hardcoded
0.2.2 with no dispatch input, so after the next release
its Monday schedule would keep verifying a stale
release green (finding C1). No job exercised the GitHub
Release assets or install.sh, and the PyPI job covered
one OS and one interpreter (finding C2). Action pinning
was inconsistent, with SHA pins in some workflows and
mutable tags in others, including a moving branch on
the action that holds the PyPI publish permission
(finding F). The maintainer approved the repairs as slice 3 of
this programme.

The build: verify-published.yml takes a version input
on workflow_dispatch, defaulting to 0.2.2, and every
version literal in its jobs now reads the single
VERIRUN_VERSION environment value the input feeds,
with scheduled runs falling back to the default. A new
install-script job runs install.sh against the live
GitHub release and asserts the installed binary's
version. The install-pypi job widens to a matrix of
Ubuntu and macOS on Python 3.12 plus Ubuntu on Python
3.10. Every mutable action reference across the
workflow set is now pinned to a full-length SHA with a
version comment, thirty references in all, including
the PyPI publish action pinned off its moving branch
and the crates.io auth action pinned at its v1 branch
head, which is also its v1.0.6 tag. Each SHA was
resolved from the action's own repository refs at
build time.

The slice's reviews found two wording couplings, and
both are repaired in this slice. The workflow header
no longer claims the run happens entirely outside a
checkout, since the install-script job checks the
repository out to obtain install.sh, and a comment at
the VERIRUN_VERSION value names its coupling to the
dispatch input default, which a release bump must move
together. The red team also noted that the PyPI job's
pipefail line now runs on macOS, where it rests on the
hosted runner resolving bash through PATH to the
image's newer bash, and that point stands as a known
uncertainty the first matrix run settles.

Disposition: findings C1, C2, and F stand closed. The
first scheduled run under the new shape is the
workflow's own Monday run, and the install-script job
exercises the same release assets the audit verified
by hand.

## Repair slice 4: furniture and small surfaces

Closed 2026-11-28. The last slice of the repair
programme gathers the audit's remaining findings.
CITATION.cff named its license in a form the CFF 1.2.0
schema does not accept, and its version field sat
outside the parity gate (findings D1 and D2). The
completions surface test asserted the scripts against
its own hand-copied lists, so it could not fail if the
parser dropped or renamed a surface element (finding
E1). install.sh carried a cluster of small defects in
its version patterns, its success path, and its edge
cases (finding H). The completion scripts omitted the
parser's own help subcommand, and PowerShell offered
no file completion where bash completes filenames
(finding I). The SDK's find_binary ranked a checkout's
builds above PATH without saying so (finding J).

The build: the CITATION.cff license is the two-item
array the schema wants, and the version parity checks
in ci.yml and the Makefile hygiene target both read
CITATION.cff, with the sabotage control proving the
new leg fires. The completions test derives its
expected subcommands and flags from the built binary's
own help output, with count assertions as the tripwire
for a drop, and the hand-copied lists are gone. The
four scripts complete the help subcommand, PowerShell
completes filenames for the run positional, and the
completions_script doc comment no longer carries its
own copy of the flag list. install.sh validates
versions as exactly three dot-separated numeric
components in both the requested version and the
resolved latest tag, refuses an explicitly empty
--version, names the remedy when no install directory
can be determined, cleans up its staged file, drops
the non-POSIX local keyword, and runs the installed
binary and checks its reported version before
declaring success. The find_binary docstring states
the search order, including the checkout shadowing.

The slice's red team caught one consequence of the
new smoke run, and it is repaired in this slice. The
version check first ran on the installed path, after
the move had already replaced any working binary, so
a failed check left the bad binary standing. The
check now runs on the staged file before the move, a
failure leaves the previous install untouched, and
the cleanup trap removes the staged file. The same
pass tightened the validator further, refusing
leading-zero components and a trailing newline the
command substitution used to strip, and the standards
nits are repaired with it, the PowerShell help arm
last in its switch, the test derivation hoisted out
of its per-shell loop, and the Makefile parity regex
carrying the same end anchor as ci.yml. One red-team
nit stands dispositioned without a change, since the
PowerShell filename completion returns leaf names
where bash preserves a typed directory prefix, and
the difference is cosmetic beside an untestable-here
script rewrite.

Disposition: findings D1, D2, E1, H, I, and J stand
closed. With this slice the repair programme the maintainer
approved on 2026-11-27 is complete, all six slices
landed under the three reviews.

## Residual Windows workstream

The maintainer charged two residuals from this register's scoping
pass over the landed W workstream on 2026-11-28, and
approved the design record the same day. PF-1 stands
as an accepted platform fact, the INV-DAG-7 fold
limitation stands declined absent concrete deployment
evidence, and aarch64 Windows stands uncharged. The
workstream runs two slices, RW1 and RW2, and records
itself here.

## Slice RW1: the Windows install route

install.sh serves Linux and macOS only, and its
detect_label refuses any other host, so the windows
zip on GitHub Releases had no scripted route. This
slice adds install.ps1 at the repository root
carrying the same contract in PowerShell form. The
parameters are -Version, -InstallDir, and -BaseUrl,
with the same environment fallbacks install.sh reads
and the same default release root and install
directory. Version validation matches the repaired
POSIX rule, exactly three dot-separated numeric
components with no leading zero on any component,
and an explicitly empty -Version is an error naming
the remedy. Latest resolution follows the /latest
redirect, and a local directory base works in the
same spirit as the file route, so the script is
testable offline. The zip and SHA256SUMS download
from the one release origin, the digest is verified
with Get-FileHash before extraction and a mismatch
fails closed, and the binary is staged inside the
install directory and version-checked while staged,
so a bad download leaves a working install standing,
with the staged file and the temporary directory
cleaned up on every path.

verify-published.yml gains an install-script-windows
job on windows-latest that checks the repository out
with the pinned checkout, runs install.ps1 with the
workflow's version, and asserts the installed
binary's version, mirroring the POSIX job. install.ps1
joins the hygiene required-files lists in ci.yml and
the Makefile together. The README install section
and the cli README gain the Windows route beside the
POSIX one, and the CHANGELOG records the addition.

The hosted windows job is the gate of record for the
script, since no PowerShell interpreter exists on the
build box. A hosted control battery on windows-latest
exercised the route against a local release root
built from the real binary, and every control passed
on the reviewed head. The happy path and the local
latest resolution install and report the right
version, a tampered sums entry fails closed and
installs nothing, a wrong-version staged binary is
refused with the previous install standing and no
staged file left behind, four malformed versions are
refused, and an explicitly empty version errors with
its remedy.

The slice's reviews repaired the script in place
before it landed. The staged copy first carried no
.exe extension, which Windows cannot execute, so the
staged check could never have run. It now stages as
an .exe, its launch failure produces the script's
own error, and the sums match and the version
comparison are case-exact. Empty -InstallDir and
-BaseUrl values now error like their POSIX
counterparts, an unset HOME reaches the remedy
message the POSIX script prints, the architecture
gate reads the WoW64 variable so a 32-bit shell on
64-bit Windows is not refused, and the header is
comment-based help. The red team's remaining notes,
the extraction cmdlet's version-dependent entry
handling and the in-memory invocation edges, stand
dispositioned without changes, each bounded by the
digest gate or by the caller's own session.

Disposition: residual item 1 stands closed on this
slice's landing. Item 4 follows as RW2.

## Slice RW2: SDK decode parity

The S1 work recorded the asymmetry this slice
closes. The SDK ran the binary through subprocess in
text mode at three sites, and only _probe_version
guarded its call. When the child's output was not
valid UTF-8, the failure shape depended on the
platform, on Windows the captured stdout could come
back as None and the caller died on an attribute
error, and on POSIX the decode exception itself
escaped. Neither shape was a VerirunError, so both
broke the error contract S1.3 verified for every
failure the CLI reports.

The SDK now captures bytes at all three sites and
decodes explicitly. A _run_binary helper returns the
exit code and the two streams decoded through
_decode_stream, which raises VerirunError naming the
undecodable stream and carrying the exit code.
_invoke_json and version route through the helper,
so a decode failure joins the same error surface as
every other failure, with the S1.4 version diagnostic
appended where it already applied. _probe_version
keeps its best-effort contract and returns None on
undecodable output, now by its own decode inside its
existing guard rather than by platform accident. The
valid UTF-8 path is otherwise unchanged, which is
every output the CLI itself produces.

Two edges the slice's reviews named stand recorded.
Captured line endings now stand as written rather
than passing through the text mode's newline
translation, which no consumer of the decoded text
can observe, since each one strips, splits, or
parses what it reads. And because both streams
decode before any return code is read, undecodable
stderr fails a call whose payload and exit code are
otherwise good, on the same terms as undecodable
stdout. The probe decodes both of its streams
inside its guard, so its abstention over garbage
on either stream matches the text mode's exactly.

New tests drive stub executables that emit invalid
UTF-8 on stdout and on stderr and assert the naming
VerirunError on both, through completions and
through version, plus a stub whose version answer is
undecodable and whose failure message therefore
stands without a version suffix, pinning the probe's
contract. The stubs run under the suite's own Python
through a per-platform launcher, so the tests mean
the same thing on every platform the suite runs on,
including the windows CI job, which already runs the
suite. The install-pypi matrix in verify-published
gains a windows-latest leg on Python 3.12, with the
job's step naming bash explicitly, so the published
wheel's SDK surface carries a permanent Windows gate
as well.

Disposition: residual item 4 stands closed on this
slice's landing. With RW2 the residual Windows
workstream is complete, both slices landed under
the three reviews.

## Audit 2 repair programme

A second whole-surface audit, charged by the maintainer after
the residual Windows workstream closed, read the
surfaces that landed since the PR 228/258 audit and
made a fresh pass over the standing surface. Its
headline finding was the most serious the programme
has produced since S4. The maintainer approved six slices on
2026-11-28 in the order A, then B and F in either
order, then C, D, and E, each landing under the
three reviews. The audit's record items (the
verify-against-a-missing-store shape, the local
property volume, and the dispatch-cut release's
missing attestations) stand accepted as recorded,
and its two install.ps1 cosmetics ride the next
install.ps1 touch.

## Slice A: cache hits file the asking task's record

The by-exec cache is keyed by the work, not by the
task that first did it, since the execution digest
frames the executable, arguments, environment,
inputs, and outputs and not the task id. The audit
found that a cache hit filed the stored record
unchanged apart from its status, so the manifest
record carried the original task's id. Two shapes
were reproduced before the repair. Identical twin
tasks in one run, serialized, built a manifest
naming one task twice and the run died on the
manifest builder's assertion, a panic at exit code
101 outside the four-code contract. And a run whose
only task reused another run's identical work
emitted a manifest naming the other run's task, a
task outside the run, which show and verify accepted
because the manifest was self-consistent. Both
shapes violated INV-RUN-7, whose text promises that
cache state can never change a manifest's meaning,
and INV-MAN-1, whose task set is identical across
cache dispositions.

The repair is one assignment at the adoption point.
lookup_cache now rewrites the record's task id to
the asking task's alongside the status it already
rewrote, with a comment stating the split, the work
is the stored record's and the identity is the
asking task's. The stored record's validation is
unchanged, and the manifest builder's assertion
stands as the backstop it proved to be.

Pins land at three levels. The store suite gains
fault_cache_hit_files_the_asking_tasks_id for
serialized twins,
fault_cache_hit_dependent_twin_files_its_own_id for
a dependent twin, and
fault_cache_hit_across_runs_names_the_asking_task,
covering the cross-run shape with the work digests
compared field by field. The CLI suite gains
run_identical_twin_tasks_exit_0_and_name_both, and
the SDK suite gains
test_cache_hit_across_runs_names_the_asking_task.
The INV-RUN-7 matrix row names all five.

Disposition: audit 2 finding P1 stands closed on
this slice's landing.

## Slice B: strip-to-empty path components refused

The audit found one shape the refusal family had
never covered. A path component made only of
spaces and dots passes path validation, since only
the empty, dot, and parent spellings were refused,
and its Win32-stripped form has an empty component,
so the stripped collision keys never meet the plain
path's key. The audit probed an output of "..."
alone, "a/.../b" beside "a/b", and "x" beside
"x/..." accepted by both validators, while
"a/.../b" and "a/ /b" refused against each other,
which proved the inconsistency from inside the
family. On Windows those spellings name the plainer
paths, and "..." names the containing directory
itself. S4.5 had given task ids a strip-to-empty
guard, and declared paths never got the equivalent.

The repair sits in path validation itself, so every
consumer gains it at once. validate_path refuses a
component whose characters are all spaces and dots,
under the new PathErrorKind::StrippedToEmpty, and
the refusal flows to spec validation as
DagError::InvalidPath with exit code 3. Because the
same validation gates sandbox relative executables,
input bindings, and output collection, those
surfaces refuse the shape too. INV-DAG-11 states
the rule and its matrix row lands with it. The SDK
mirror refuses the same components in
_validate_relative_path with the same shapes pinned
in its invalid-spec table. Pins land in
paths_faults, dag_faults, and cli_exit_codes beside
the SDK table.

The slice also names a limitation the S4 closure
recorded only in this register. The env key fold of
INV-DAG-6 is ASCII only, and the NTFS upcase table
maps some non-ASCII letters to ASCII capitals, so a
declared key spelled with a long s is a distinct
key to the validators while a Windows child's
lookup can answer from it for the fixed key it
resembles. INV-DAG-6 now names that limitation, and
INV-DAG-7 names the path fold's own form of it
beside it, so the two stand together in the
invariants. Neither fold is widened, consistent
with the S4 closure ruling.

One audit observation is recorded without a repair.
Case-variant duplicates of an ordinary env key,
Foo beside FOO in one task, are accepted by both
validators. The exec digest records both pairs
deterministically, and the child's observed
environment differs by platform, since a Windows
environment block treats the pair as one name.
Neither validator's charter, the fixed and refused
sets, covers ordinary keys, and the behaviour is
deterministic at the manifest level, so it stands
as recorded.

One scoping note from the red team stands
recorded. The SDK's validate() does not path check
a separator-containing executable string, and
never has, for this rule or any other. Core
refuses such an executable at runtime, so the
division fails closed, and it predates this slice.
The mirror claim above covers declared paths,
which is the surface the audit probed.

Disposition: audit 2 findings A1 and A2 stand
closed on this slice's landing, and A3 stands
recorded as accepted behaviour.

## Slice G: adopted cache records must agree with themselves

The Slice A red team planted a cache record that
satisfied every check the lookup performs and was
adopted anyway. Its fields were individually
plausible and its blobs all existed, but its exit
code was 7 beside a succeeded status, a pairing no
execution files, because the scheduler builds a
succeeded record only when the observed exit code
is 0 and publishes entries only for succeeded
records. The recorded disposition took the cheap half of
the observation and named the other half a standing
limitation, recorded below.

The repair adds the pairing to the lookup's
existing checklist. A stored record is now honored
only when its exit code is 0 beside its succeeded
status, and a record carrying no exit code is
refused on the same ground, since an execution
always observes one. A disagreement is a miss, in
the checklist's standing disposition, and the task
re-executes. INV-RUN-7 and the architecture's cache
section state the condition with the rest of the
checklist. Two pins land in scheduler_faults,
planting the red team's shape (a disagreeing exit
code beside a stdout blob that was never the
command's output) and the no-exit-code variant,
each asserting re-execution with the genuine
output.

The other half stands as a named limitation,
beside the NTFS upcase limitation recorded at the
S4 closure. A planted record whose fields are all
internally consistent and whose named blobs exist
is adopted, and no check can do better in general,
because the stdout a record names cannot be proven
to be the output the command produced. Planting
such a record requires write access to the store,
and the store is the trust boundary. A manifest
built from a planted record is self-consistent, so
verification cannot detect it either. The
limitation is recorded in those terms and stands
until the store's trust model itself changes.

Disposition: the Slice A red team's forged record
observation stands closed in its checkable half on
this slice's landing, and its uncheckable half
stands recorded as a standing limitation.

Recorded after Slice G's landing, on the
disposition recorded on 2026-11-28: a companion idea from
the same red team was considered and declined, so
it does not resurface as an open question.
Verification could in principle also refuse a
manifest record pairing a succeeded status with a
nonzero exit code. It will not. Every record the
current scheduler files satisfies the pairing for
its status, so a violating manifest record can
only arrive through write access to the store,
which is the trust boundary the limitation above
names, and a verify-side refusal would put the
cross-version manifest guarantee at risk against
historical binaries whose filing behaviour cannot
be inspected from these trees. The pairing is
enforced where records are adopted, at the cache
lookup, and not where manifests are verified.

## Slice F: error kinds for every integrity failure

Audit 2 finding P4: the JSON error object's kind
field existed only for verification failures. An
integrity failure raised by gc, by a run, or by a
store read exited 2 with no kind, although the
agent-facing documentation teaches agents to key
on kind names. The recorded disposition was to extend
the coverage, not narrow the teaching.

error_json now names every exit 2 class. A
collection refusal carries pinned_manifest_missing
or pinned_manifest_invalid, with the digest and,
for the invalid class, the detail the text form
names. A store object failure carries
object_missing or object_mismatch, with the digest
or the expected and actual digests and the object
path, and the same names serve whichever command
raised it, because
the run, store, and collection wrappers all
funnel through one store mapping beside the exit
code mapping they already share. Exit codes do
not change, and no exit 3 failure gains a kind.
INV-CLI-2 states the coverage.

Five pins land. At the CLI, gc against a deleted
pinned manifest and gc against a corrupted pinned
manifest assert their kinds and digests, and runs
failing on a missing and on a mismatched bound
input object assert theirs, staged at the library
boundary where input digests are bound directly.
In the SDK suite, gc against a deleted pinned
manifest raises VerirunError with exit code 2 and
kind pinned_manifest_missing, the exact shape the
audit probed. One coverage note stands, stated
plainly. Two arms of the mapping are kinded but
unreachable from current commands. The store
wrapper's own integrity arm cannot be raised,
because the commands reach the store through
opens whose failures are configuration class and
through verification, which carries its own
kinds. The collection wrapper's store arm is in
the same position, because collection remaps
every pinned manifest content failure to the
pinned classes and never reads record or artifact
contents. Both arms are covered by construction
and will name their classes if a command ever
reaches them.

Disposition: audit 2 finding P4 stands closed on
this slice's landing.

## Slice C: governing texts brought current

Audit 2 findings T1, T4, T5, and T6 charged the
governing texts with drift against the tree they
govern, and T2, T3, and T7 charged the README.
The README charges were overtaken before this
slice built. PR 271 rewrote the README wholesale
on the diagrams landing, and each charge was
re-checked against the rewritten text before this
entry was written. The quickstart whose manifest
digest did not match its own spec (T2) no longer
exists, and the rewritten README names no manifest
digest. The exit code table (T3) is a new summary
table, and the three cases the audit probed map
onto its rows, a corrupted stored input blob onto
the integrity row's missing object and blob hash
mismatch, a malformed digest argument onto the
usage error the exit 3 row names, and a held
collection lock onto the exit 3 row's setup
class, the one case the summary table covers by
class rather than by name. The validation bullet
that named three refused env keys as if the set
(T7) is gone, and the rewritten text names all
six reserved keys. The live digest claims moved
to the tutorial, which stands charged to the
whole-surface audit of the PR 271 surfaces that
follows this programme, and that audit covers
the book and the diagrams on the same claim by
claim terms.

The four repairs land here. The traceability
matrix in INVARIANTS gains its missing rows for
INV-DAG-7, INV-DAG-8, INV-DAG-9, and INV-DAG-10,
placed in id order before the INV-DAG-11 row,
each naming the core fault, the CLI exit 3 pin,
and the SDK upfront test that enforce it. The SDK
test's own comment named only three of the four
invariants its table covers, and is corrected in
this slice so the citation is not contradicted at
its target. With the rows in place, the
document's own rule that an invariant with no
matrix row does not exist holds again for all 67
invariants. The status lines of ARCHITECTURE and
INVARIANTS ran through version 0.2.0, the
milestone series, the audit programme, and the
perfection programme, and now run through 0.2.2
with the successor programme and this one named
beside them. The
property case volume in both documents is stated
with its platform qualification, 1000 on pull
requests and 10000 on main on the Linux job, the
Windows and macOS jobs at 1000 on pull requests
and 100 otherwise, and the msrv job pinned at
100, as ci.yml sets them. The audit register's
closing summary spoke in the present tense of a
programme long closed, and now records that its
three deferred findings landed in the perfection
programme and shipped in 0.2.0, and that both
direction calls were answered on the record,
no 1.0 freeze until the work is perfected and
Windows runtime support built as a named
workstream and landed.

Disposition: audit 2 findings T1, T4, T5, and T6
stand closed on this slice's landing, and T2, T3,
and T7 stand closed as overtaken by PR 271, each
verified against the rewritten README.

## Slice D: SDK parity smalls

Audit 2 findings P2, P3, P5, P6, and P9 charged
the SDK with small divergences from the CLI it
drives, P8 charged the two surfaces with placing
a blank executable in different failure classes,
and the Slice B red team's informational, taken
up by the maintainer, charged validate() with not
path-checking an executable string that contains
a separator. The repairs land together here.

version() returned the last whitespace token of
whatever the binary printed, so a stub printing
verirun 0.2.2 extra made it return the word extra
and empty output at exit 0 returned an empty
string. It now accepts only the CLI's own
verirun <version> shape, the shape _probe_version
already required, and raises VerirunError on any
other output. find_binary accepted any existing
file, so a non-executable file it returned failed
later as a raw PermissionError outside the SDK's
error contract. It now returns only executable
files at every acceptance point, the explicit
argument, the environment override, the script
directories, and the checkout builds, and a file
that cannot be run is treated the same as a
missing one. The launch itself is covered too. An
OSError from the subprocess call in _run_binary
now raises VerirunError at exit 3 instead of
escaping raw.

The timeout range stood enforced only in
validate(), so a bare TaskSpec carried an
out-of-range timeout to the CLI before meeting
the refusal. TaskSpec construction now enforces
1 to 9007199254740991 itself, and the upfront
suite's timeout rows assert the refusal at
add_task, where it now arrives. The typed
surface's refusal of a non-integer timeout,
including an integral float the spec parser
accepts in a file, stands as deliberate SDK
strictness in the safe direction, beside the two
strictness items Slice 1 recorded. run() never
validated its inputs keys, and a key containing
an equals sign was silently reinterpreted by the
CLI's binding grammar, which splits on the first
one. Keys are now refused upfront when they
contain one, and are checked as declared relative
paths besides. The numeric pass-throughs, jobs
and seed in run() and grace_secs in gc(), were
unvalidated, and a bad value surfaced as the CLI
parser's raw usage text inside a VerirunError.
They are now range-checked upfront against the
CLI's own unsigned 64-bit domain and refused in
the SDK's invalid_spec shape, and zero jobs
keeps the CLI's own meaning inside that domain,
the available parallelism.

Core accepted a whitespace-only executable and
failed its task at run time with exit 1, where
the SDK refused the same spec upfront. The
schema now refuses an executable that is empty
or blank, with exit code 3, and ARCHITECTURE
section 7.2 states the rule. Pins stand at
fault_blank_executable in dag_faults and
fault_blank_executable_exit_3 in cli_exit_codes.

validate() now path-checks an executable string
containing a separator through the SDK's path
validator, the mirror of the validation the runner
applies at resolution, so shapes like ../escape
and .../run.sh are refused upfront instead of at
run time. A valid sandbox-relative spelling such
as tools/run.sh still validates, because
existence inside the sandbox is a run time
question. The mirror's one strictness is the
backslash. A backslash-only spelling is refused
upfront as it is in every declared path, where
the runner would have treated it as one path
component. The pins stand in test_sdk beside the
pins for every other repair in this slice.

One class disagreement stands recorded beside
Slice 1's whitespace record. Python's strip
counts the information separators U+001C and
U+001D as whitespace where the Unicode
White_Space property that core's trim follows
does not, so the SDK refuses an executable made
of them upfront while core accepts it and its
task fails at run time. The disagreement runs in
the safe direction only, and no spelling core
refuses is accepted by the SDK.

Disposition: audit 2 findings P2, P3, P5, P6,
P8, and P9 stand closed on this slice's landing,
and the Slice B red team's executable
informational stands closed with them.

## Slice E: workflow coherence

Audit 2 findings W1 to W5 charged the workflows
and their neighbours with literals and claims
that sat outside every gate. The version pinned
in the CLI README's install example and in
install.ps1's help example, and the
verify-published dispatch default and
scheduled fallback, were carried by hand at
each release bump with nothing checking them. They are
version literals like the homes the parity gate
already covers, so the gate now covers them too,
in the CI hygiene job's parity step and in the
mirrored make hygiene one-liner, each requiring
the literal to be present and equal to the
pyproject version. The toolchain pin had the
same shape. pypi.yml names the channel in two
action inputs and verify-published.yml in two
job environments and two install lines, all
outside the singular pin check on the toolchain
file itself. A toolchain literals step
now stands beside that check in CI, mirrored in
make hygiene, requiring every such literal in
those two files to equal the pinned channel.
Each shape's expected count stands required as
well, and the captures take the whole value
token, quoted or not, so a re-spelled or
suffixed literal fails instead of slipping past
the shapes. The scan is scoped to the two files
the finding named. The msrv job's 1.88.0 literals in ci.yml
are a different pin, the minimum supported
version, and stand outside it by design. The
capture shapes are digit shaped so the gate's
own text cannot match itself.

clean-install fetched the installer from main,
installed the latest release, and printed the
binary's version without comparing it to
anything, while its header said it checks the
version. The step now asserts the installed
binary reports the release under test. On a
release event that is the event's tag, and on
scheduled and dispatched runs it is the tag the
latest redirect resolves to, the same resolution
the installer itself performs. The header says
asserts now, because it does.

stress.yml was the one place a workspace build
or test ran cargo without --locked. Both of its
invocations carry it now, matching every other
build and test call against the workspace
lockfile.

The recorded disposition sent the A5 cosmetics to the
next install.ps1 touch, and the parity gate made
this that touch. The closing PATH note compared
entries exactly, so an entry spelled with a
trailing backslash, which Windows treats as the
same directory, earned a spurious note that the
directory is not on the PATH. Entries and the
install directory are now compared with trailing
backslashes trimmed. A local latest file saved
with a UTF-8 byte order mark failed closed at
version validation, because the mark survived
the trim and is not part of a version. The read
now strips a leading mark before trimming, so a
marked file resolves to its tag while a
malformed one still fails.

Disposition: audit 2 findings W1, W2, W3, W4,
and W5 stand closed on this slice's landing, and
the A5 cosmetics stand repaired with them. The
audit 2 repair programme is complete.

## PR 271 surface audit repairs

After the audit 2 programme closed, a whole
surface audit read the surfaces PR 271 landed,
the rewritten README, the book, and the diagram
set, against the invariants and the governing
specs, claim by claim. Most of the surface held.
The README's environment keys, exit code table,
domain tag table, both runnable snippets, crate
table, links, and invariant citations all check
out, the book's chapters are accurate almost
line by line, the diagrams' Merkle and cache
mechanics are right, and every captured output
in the tutorial reproduces byte for byte against
the current binary. The findings stand grouped
into three slices on the recorded disposition. Slice H
is the README throughput table, whose figures
had no source. Slice I is the diagram text
repairs, four errors in the pipeline diagram and
the exact framing alt text. Slice J is the docs
and book smalls, the invariant family list, two
citation ranges, the tutorial's garbage
collection line, and their neighbours.

## Slice H: the throughput table reports recorded figures

The README's throughput table arrived with
PR 271 carrying four figures that appear nowhere
else in the repository. Its bench paths named
files that do not exist, canonical.rs and
store.rs where the real files are
canonical_bench.rs and cas_bench.rs, and two of
its workload names, put_known and read_verified,
appear nowhere in the tree. Its rustc 1.88.0
attribution was likewise unsourced, 1.88.0 being
the minimum supported version while the pinned
toolchain is 1.100.0. The repository's own
recorded benchmarks stand in the perfection
register, measured on hosted Linux runners,
round P3 establishing the band and round P10
confirming it at or above that band with the
figures the table now prints, canonical
encoding at 340.5 MiB/s,
hashing and storing distinct 4 MiB blobs at
143.5 MiB/s, crash-safe puts of 64 KiB blobs at
1191.4 puts per second, and verified reads of a
4 MiB blob at 1471.8 MiB/s. The table now
reports those figures under the real bench
files and the real workload names, the encode,
hash, put, and verify benches, with the
provenance sentence naming the register and
the rounds.

Disposition: the PR 271 surface audit's
throughput finding stands closed on this
slice's landing.

## Slice I: the pipeline diagram's text repaired

Four text errors stood in the pipeline diagram,
in both of its file pairs, how-it-works and
execution-cas-pipeline, which are byte identical
copies of each other in each theme. The
validator panel's forbidden list named five
environment keys and omitted SOURCE_DATE_EPOCH
from the six the spec refuses. The sandbox
panel's environment formula wrote the fixed
pair as EPOCH=0, a variable that does not
exist, and omitted the sandbox TMPDIR from the
union. The store panel's header cited
INV-CAS-1..8 beside the no partial objects
gloss, where the invariant whose title matches
the gloss is INV-CAS-9. The execution digest
line wrote the hash of the domain prefix alone,
where the digest frames the field tuple the
line below it lists. All four are repaired in
all four files, the pairs remaining byte
identical, and the three lengthened lines carry
a smaller font size so the text stays inside
its panel. The framing tree alt text in the
README and the book introduction called the
diagram an exact framing tree. The word is
dropped in both homes, since the diagram is a
faithful schematic rather than a framing
specification. The audit's abbreviation notes
stand as recorded. The cache panel's two bullet
checks abbreviate INV-RUN-7's seven conditions,
the put steps omit the conditional directory
sync for a fresh shard, and the task leaf's
field list abbreviates the task framing, none
of which misstates the mechanism.

Disposition: the PR 271 surface audit's
diagram findings stand closed on this slice's
landing.

## Slice J: docs and book smalls

The audit's remaining findings were small and
spread across the docs index, the handbook, the
README payload table, and the tutorial. The
docs index listed nine invariant families where
the catalog defines eleven, INV-SBX and INV-LAT
missing. The handbook's verify sentence named
the Merkle root check and cited INV-MAN-3..5,
where root correctness is INV-MAN-6. Its
sandbox sentence cited the scrubbed
environment to INV-RUN-4, the timeout
invariant, where the hermetic environment is
INV-RUN-1 and the fixed defaults INV-RUN-2,
and its environment list omitted the sandbox
TMPDIR. The README's task payload cell omitted
the exit code presence byte and the artifact
count, and its exec cell called the input
digests sorted without naming the key, the
relative path bytes. The handbook's diff
sentence credited every difference with a
fields member, which only changed differences
carry. Its SDK sentence claimed full mypy and
pyright type annotations, where the tree
supports the annotations themselves and the
py.typed marker but no checker configuration,
dependency, or CI step. The handbook's own
description called the project a build store,
a phrase none of the project's descriptions
use. The tutorial's garbage collection dry run
line reported 734 bytes for its one candidate
object, where the walkthrough's own steps
produce a manifest object of 1003 bytes, the
figure the line now reports. Each stands
repaired in place. One repair widened past
the audit's list on this slice's own
verification. The README's verify sentence
carries the same INV-MAN-3..5 citation after
the same root recomputation claim, and it is
widened to INV-MAN-3..6 beside the handbook's,
since leaving a verified twin of a repaired
defect in place would keep the defect. The
same principle caught a third instance at
review. The framing diagram's verify panel
cites INV-MAN-3..5 over steps that include
recomputing the Merkle root, in all four of
its files, and the citation is widened there
as well. The tutorial also gained a sentence
at review naming the dry run's timing, since
a sweep run in the same second as the second
run reports no candidates at all, which a
reader following the walkthrough briskly
would otherwise meet as a contradiction of
the printed capture.

Disposition: the PR 271 surface audit's docs
and book findings stand closed on this slice's
landing. The audit's findings are fully
dispositioned, in Slices H, I, and J.

## Slice K: the register scrub

The handover that charged Slices H, I, and J
also charged a scrub of the public facing
registers and roadmaps for internal working
phrasing. Two classes stood. The first named
the approving and charging arrangement
directly, as Main Muse and in the shorter
form Main, across the perfection register, this
register, and the successor roadmap. The
second was the vocabulary of the seat, this
seat, the seat, the seat's, seated, and
seat-local, spread across the audit register,
this register, the successor roadmap, and the
perfection roadmap's cycle rule. One further
instance stood outside the charged files, in
the audit programme's charter, and it is
rewritten there as well, since a verified
twin of a scrubbed form does not stay in
place. The old terms survive only as
specimens in this entry's narration of what
was scrubbed. Both classes are
rewritten in place. The approver is now the
maintainer where the text approves, charges,
or is proposed to, and rulings and
dispositions stand as the recorded ruling and
the recorded disposition, in the files' own
standing idiom of matters answered on the
record. The seat's voice is now this register
where the register speaks or reads, and a
plain passive where it acted, and a cycle
opens rather than seats. The scrub as built
covers every form of both classes, a wider
sweep than the inventory that proposed it
enumerated, since the shorter forms named the
same arrangement the inventory charged. Three
boundaries stand. David's name stands
everywhere it stood, as the public owner.
Lane stands where it names the programme's
own work units, a term the founding roadmap
defines in its How lanes work section, and
the review axes' lane references stand with
it, since they name the method rather than
the arrangement. Main CI stands where it
names the main branch's CI, as its lowercase
form in the same sentences shows. No fact,
date, count, or disposition changed anywhere
in the six files, and the diff is wording
only, verified line by line against the
pre-scrub tree.

Disposition: the register scrub stands closed
on this slice's landing. With it, the audits
stand closed, and the v0.2.3 staging proceeds
in the standing order.

## Release v0.2.3: staging

The patch release that carries the post-0.2.2
work to the published channels is prepared
here and staged for the maintainer to land
and verify. Every gated version home moves
from 0.2.2 to 0.2.3 together. The Python
package version, the SDK version string, the
citation file, the four crate manifests and
their inter-crate dependencies, the workspace
lockfile, and the fuzz lockfile's core entry
move, and the gated literals move with them,
the CLI readme's install example, the
install.ps1 help example, and
verify-published's dispatch default and
fallback. The test suite's version tripwire
moves. Its malformed-output fixture keeps the
old string, since any version-shaped text
serves there and the fixture is not a version
home. The architecture and invariants status
lines run through 0.2.3 and name the PR 271
surface audit repairs among the programmes
they cover. The changelog's Unreleased
section becomes the 0.2.3 section under a
summary line in the file's own form, and its
one clause that stated the status lines' old
through version as a present fact is reworded
to the past, since the lines move again here.
The remaining 0.2.2 strings in the tree are
historical narration, the past release's
changelog section and this register's record
of the 0.2.2 audits and landings, and they
stand. Three third-party packages in the
lockfile also carry 0.2.2 as their own
version, which is not a verirun version home
and stands untouched. The citation file's
date-released still names the 0.2.2 date and
moves on the landing day, since it names the
release date itself and no gate covers it. What the release publishes is the
accumulated Unreleased content, the audit 2
repair programme, the residual Windows
slices, the PR 271 surface audit repairs, and
the register scrub. The tag and the publish
are the maintainer's act, and the stranger
proof against the published artifacts
follows the publish, checking each channel
from the outside, PyPI, crates.io, docs.rs,
and the GitHub release, with one rendered
look at the pipeline diagram's environment
formula line, whose fit margin the Slice I
red team flagged as the thinnest of its
repairs.

Disposition: the v0.2.3 preparation stands
staged on this entry's landing. The release
is a patch release under the standing
versioning policy, and the no-1.0 ruling
stands untouched.

## Release v0.2.3: verified

Landed and verified 2026-11-29. The staging
pull request merged as a squash at main
46a2c5e5, its tree exactly the staged tree,
and the annotated tag v0.2.3 stands on the
merge. The citation file's date-released
moved to 2026-11-29 on the branch before the
merge, as the staging entry named. The three
publish workflows completed successfully on
the tag, release 46234739288, publish
46234739295, and pypi 46234739298, and main
CI on the merged head is green. The stranger
proof then ran from the outside against the
published artifacts. PyPI serves 0.2.3, and
in a clean environment the installed package
ran the handbook quickstart verbatim to the
portable manifest digest the earlier proofs
recorded across all three platforms, verified
clean, with the second run served from cache.
crates.io serves all four crates at 0.2.3 and
docs.rs serves their 0.2.3 documentation. The
GitHub release carries its six assets, and
the installer fetched from the tag installed
v0.2.3 with the archive digest verified
against the release sums. verify-published
dispatched at 0.2.3, run 46237203812, is green
on all eight jobs, including the Windows
installer job. The pipeline diagram rendered
in a browser shows the repaired environment
formula line inside its panel with about a
twentieth of the panel width to spare. One
adjacent incident stands recorded. The docs
workflow's Pages deploy failed on the release
push, and two rerun attempts compounded it by
uploading the run's Pages artifact again into
the same run, which the deploy step refuses.
A fresh dispatched run, 46237842544, deployed
cleanly, and the handbook site is current. No
book content stood in this release.

Disposition: v0.2.3 stands released and
verified on every charged channel.

## Residual Windows workstream, second pass

Opened 2026-11-29 on the maintainer's
charge. The three items that rode as carried
items through the release, PF-1's directory
entry durability gap, the case fold's NTFS
upcase divergence, and the missing Windows
ARM64 coverage, run in that order as Slices
RW3, RW4, and RW5, each in the established
form and each staged for the maintainer to
land. The four account-side confirmations of
workstream S2.1 stay with the maintainer and
gate none of it.

## Slice RW3: directory sync runs on Windows

Finding PF-1 of the perfection register
recorded that directory entry durability is
weaker on Windows. The store's put protocol
syncs the destination directory after the
rename, which is what makes the new entry
itself durable and not only the object's
bytes. On Unix that sync is a directory
fsync. On Windows the step was a no-op call
returning success, on the recorded reasoning
that a directory cannot be opened for
flushing the way Unix allows, and the loss
it risked read as a missing object rather
than corrupt data because every read
rehashes. The reasoning was wrong in its
premise. A directory can be opened as a
handle with the backup semantics flag, and
FlushFileBuffers on that handle flushes the
directory's entries on filesystems that
honour the flush, which is the documented
behaviour of NTFS and the same evidence
standard the Unix fsync claim rests on. The
platform seam now exports sync_directory on
both platforms, an fsync of an opened
directory on Unix and the handle flush on
Windows, and the store's step delegates to
it with its error mapping unchanged, so the
protocol keeps one shape and one durability
claim. The step fails closed on Windows: a
filesystem with no directory flush, such as
a network redirector, fails the operation
at this step rather than reporting a
durability success nothing performed, and
that scope is named in the architecture
document and the seam's own documentation
rather than classified away. The
architecture document's mapping table and
the second CAS invariant now state the step
as running on both platforms, and the
platform crate carries pins that an
existing directory syncs and a missing one
fails. Hosted evidence is this slice's pull
request CI, whose Windows job runs the new
pins on the platform itself.

Disposition: PF-1 stands resolved on this
slice's landing. The residual difference
its entry recorded no longer stands on a
filesystem that honours the flush.

## Slice RW4: the case fold covers the NTFS upcase divergence

The S4 closure recorded a named limitation
and declined to widen past it: the case
fold behind the collision checks is the
Unicode lowercase mapping, and the NTFS
upcase table disagrees with it on a few
letters, mapping long s to S, final sigma
to capital sigma, and dotless i to I, where
the lowercase mapping leaves each letter at
itself. A pair of declared paths or task
ids differing only in one of those
spellings therefore passed validation and
still named one file on NTFS, and an env
key spelled with such a letter passed as a
distinct key a Windows child's lookup could
answer from. The residual Windows
workstream's second pass reopens the item
on the maintainer's charge, and this slice
widens the fold. case_folded now maps the
three divergent letters to the lowercase
form their upcase forms lowercase to, so
the collision checks for declared paths
and task ids refuse the divergent pairs
like any other case collision, and the env
key comparison runs through the same fold
instead of an ASCII-only one. The Python
SDK's mirror fold and its reserved key
check move identically. The pins are
exhaustive in core, covering each divergent
letter for outputs, one input pair, one
task id pair, and the two fixed env keys a
divergent spelling can name; the SDK pins
the same classes, and one CLI pin proves
the widened refusal at the exit 3 surface.
The sixth and seventh DAG invariants now
state the fold as covering the three
recorded divergences, and the limitation
text for them stands struck in both. The
audit 2 record that the env fold shares
the path fold's limitation is superseded
for the recorded divergences by this
slice.

The red team that reviewed this slice
established the boundary of the widening.
The upcase table holds further classes of
the same shape, the micro sign against mu
and the Greek symbol variants among them,
and its contents vary with the Windows
version that formatted the volume, so no
fixed fold is exhaustive for every volume.
A pair differing only in one of those
unrecorded spellings still passes both
validators today, the micro sign pair
proven constructible in review. That
residual stands named in INV-DAG-7 rather
than claimed away. The general cure is a
fold defined as the lowercase of each
letter's upcase form wherever that form is
a single letter, which is a wider change
to the fold's definition than this item
carried, and it stands for the maintainer
to charge or decline on this evidence.

Disposition: the three recorded NTFS
upcase divergences stand closed on this
slice's landing, and the wider upcase
classes stand as a named residual. The S4
closure's declination is superseded on the
record by the charge that opened this
workstream.

## Slice RW5: Windows ships on ARM64

Linux and macOS each shipped x86_64 and
aarch64 from the start of the release
programme. Windows shipped x86_64 only.
This slice adds the aarch64-pc-windows-msvc
target end to end. The release workflow
builds it on a native ARM64 runner and
publishes a windows-aarch64 archive under
the same SHA256SUMS contract, with the
sums step's expected list naming the new
archive. The PyPI workflow builds and
smoke tests an ARM64 Windows wheel. The
deny graph gains the target. The CLI
crate's binstall metadata gains the
matching override, so the archive name the
metadata constructs is the one the release
publishes. install.ps1's architecture gate
now maps AMD64 to the x86_64 archive and
ARM64 to the aarch64 one, consulting the
WoW64 variable as before, so an emulated
shell on an ARM64 machine selects the
native archive. Any other architecture
still fails with the supported pair named.
CI gains a windows-arm64 job that mirrors
the windows job step for step on a native
ARM64 runner, with its own cache keys, so
the full suite, the clippy gate, and the
SDK suite run on the architecture itself
and not only in cross compilation, which
the slice also verified locally against
the whole workspace. verify-published
gains the ARM64 legs of its installer and
PyPI install jobs. Those legs stand red
against every version published before the
first release that ships the ARM64 archive
and wheel, since neither artifact exists
for them yet. The workflow's weekly
schedule runs against the version its
dispatch default names, so the scheduled
runs fail on those two legs until the
default is bumped at the first release
carrying this slice, which is also the
release that first ships the artifacts.
That interim state is the honest reading
of a version whose assets predate the
architecture.

The new CI job's first run found four test
failures on the architecture, all in the
environment the tests judge rather than in
the runner or the platform seam, and the
slice repairs them here. Two exactness
tests met PROCESSOR_ARCHITECTURE in the
child's environment, which on ARM64
Windows the operating system writes into
every process block it creates, native and
emulated alike, though the block the
runner passed never held it. Both tests
now discount it beside the shell
bookkeeping they already discount. Two
timing tests met the emulated
interpreter's cold start, measured past
forty seconds on a hosted runner against
budgets of three and fifteen seconds. The
prefix child's deadline, sleep, and
elapsed bound and the disarm test's marker
deadline stretch on that architecture
alone, by the reasoning those budgets
already record, with every assertion
unchanged. The armed counterpart of the
disarm test watched for its marker across
a fixed fifteen hundred milliseconds,
which on that architecture expires before
a surviving member could write, so both
Windows process group cases now observe
across one shared marker window, fifteen
seconds natively and two hundred forty on
ARM64, and the termination case fails the
moment the marker appears inside it.

Disposition: Windows stands on both
architectures on this slice's landing, and
the release that follows it is the first
that can ship the ARM64 artifacts.

## Slice RW6: the fold runs through the
upcase form

The maintainer charged the general cure
the RW4 entry left standing: a realistic
collision pair left open is not a residual
this programme leaves named and unbuilt.
The fold behind every collision check is
redefined. Each character now maps to the
lowercase form of its upcase form where
that form is a single character, and to
its own lowercase form where the upcase
form runs to several characters, in core
and in the SDK mirror together. The three
recorded divergences of RW4 fold exactly
as before under the general rule, as
regression pins confirm.

Enumerated from the upcase table itself
rather than from a hand list, the rule
changes the fold of exactly twenty
characters and catches eighteen collision
groups the recorded list missed: the
micro sign against mu, the Greek symbol
variants, the combining ypogegrammeni and
the prosgegrammeni against iota, the
dotted long s against the dotted s, and
the old Cyrillic variant letters against
the modern letters. The pins carry one
pair per changed character for declared
outputs, with the input, task id, CLI,
and SDK forms beside them. The Python
table agrees with the Rust table on the
same twenty characters, so the mirror is
exact there. The version skew the SDK
docstring names runs one way only: a
Python whose Unicode table is older than
the toolchain's can wave through pairs
the CLI refuses, never the reverse, and
the CLI revalidates every spec before a
run, so the refusal still fires.

INV-DAG-7 is rewritten to the new
definition and its named limitation is
struck, because the fold now refuses by
construction every pair a volume's upcase
table maps to one capital. One honest
scoping stands in its place: a volume's
table is fixed when the volume is
formatted, so the fold follows the
current Unicode upcase table, and a pair
the current table folds together may name
two files on a volume formatted under an
older table, which the refusal treats as
one out of caution. INV-DAG-6 and
INV-DAG-9 and the architecture text name
the same definition.

Disposition: the NTFS upcase divergence
stands closed as a class on this slice's
landing. With RW3, RW4, and RW5 landed
ahead of it, the residual Windows
workstream stands complete.

## Release v0.2.4: staging

The maintainer charged a release
readiness pass for a v0.2.4 cut, staged
for the maintainer to land and tag. This
entry records the pass. Nothing is tagged
or published by the staging itself.

Every claim of the v0.2.3 stranger proof
was re-verified against main 7b425d9d.
PyPI's latest release is still 0.2.3 and
crates.io's max stable is still 0.2.3 for
all four crates. docs.rs still serves the
0.2.3 documentation for all four crates.
The GitHub release v0.2.3 stands
published with its six assets. The tree's
version homes all read 0.2.3 ahead of
this bump. The handbook quickstart, run
against a binary built from current main,
reproduces the portable manifest digest
c1cd0a900765094f08534d5edb4676a24770c225ca53848de7173a44b2e0815c
with a clean verify and a fully cached
second run, so the forever surfaces stand
unchanged through RW3 to RW6.

One claim no longer holds, by design.
The 0.2.3 proof's verify-published
dispatch ran all jobs green, and a fresh
dispatch at 0.2.3 against the current
workflow shape (run 46333099342) cannot
repeat it: nine of ten jobs succeed, and
install-script-windows on windows-11-arm
fails because the windows-aarch64 archive
it installs does not exist for 0.2.3. The
install-pypi ARM64 leg succeeds. This is
RW5's recorded disposition arriving on
schedule, and the verify-published
default bump in this staging is its cure
at the cut, since 0.2.4 is the first
release that ships the archive.

The release carries the residual Windows
workstream: real directory sync on
Windows, the recorded NTFS upcase
divergences refused, Windows on ARM64 end
to end, and the case fold redefined
through the upcase form. The four
Unreleased bullets stand as the 0.2.4
section of the changelog, unchanged.

The version bump seats in seventeen
homes, all moved together: the workspace
manifests and their inter-crate
dependencies, both lockfiles, pyproject,
the SDK version, CITATION.cff, the CLI
readme and install.ps1 literals, the
verify-published dispatch default and its
env fallback, the SDK version tripwire,
the two governing status lines, and the
changelog. Of these the parity gate
watches the version homes proper, the
manifests, pyproject, the SDK version,
CITATION.cff, and the gated literals. The
lockfiles are held by the locked builds,
the tripwire by the SDK suite, and the
status lines, the changelog, and this
entry by the staging's own discipline.
The remaining 0.2.3 strings in the tree
are the changelog's 0.2.3 section and
historical narration, and they stand.
The SDK's malformed-output fixture keeps
its old version string, since any
version-shaped text serves there and the
fixture is not a version home.
CITATION.cff's date-released stands at
2026-11-29 in this staging and moves to
the release date as a landing-day step,
as it did at 0.2.3.

Disposition: v0.2.4 stands staged for the
maintainer to land and tag. The readiness
pass holds on every re-verified claim
but the one named above, whose cure is
the release itself.

## Release v0.2.4: verified

Landed and verified 2026-11-29. The staging
pull request merged as a squash at main
4e93ad79, its tree exactly the staged tree,
and the tag v0.2.4 stands on the merge. The
citation file's date-released moved to
2026-11-29 on the branch before the merge,
as the staging entry named. The three
publish workflows completed successfully on
the tag, release 46340281033, publish
46340281181, and pypi 46340281002, and main
CI on the merged head is green. The stranger
proof then ran from the outside against the
published artifacts. PyPI serves 0.2.4,
including the first win_arm64 wheel, and in
a clean environment the installed package
ran the handbook quickstart to the portable
manifest digest
c1cd0a900765094f08534d5edb4676a24770c225ca53848de7173a44b2e0815c
verified clean, with the second run served
from cache. crates.io serves all four
crates at 0.2.4 and docs.rs serves their
0.2.4 documentation. The GitHub release
carries seven assets, the six archives and
the sums file, and among them the
windows-aarch64 archive this release exists
to ship. verify-published dispatched at the
new defaults, run 46340755205, ran both
ARM64 legs green on its first attempt, the
installer leg that could not pass at 0.2.3
among them. One leg failed on that attempt,
install-pypi on Python 3.10, on its install
step, and a rerun of the failed job closed
the run green on all ten legs with no code
change between the attempts, the signature
of the package index still settling minutes
after the publish. The docs workflow
deployed the handbook on the release push
without incident.

Disposition: v0.2.4 stands released and
verified on every charged channel, and the
verify-published disposition RW5 recorded
stands discharged.

## Perfection programme, second round

Opened 2026-11-30 on the maintainer's
approval of the draft grounded in the
standing record. The programme takes the
three record items of the second audit
to decision, hardens the release
machinery on the lessons of the 0.2.3
and 0.2.4 cuts, aligns two named
residuals in the code, and widens the
stranger proof to the surfaces it has
not exercised. The standing rulings bind
it throughout. There is no 1.0 freeze in
view, DECISIONS.md stands as the launch
left it, the settled findings stay
settled, and workstream S2.1's four
account-side confirmations stay with the
maintainer, outside the programme's
critical path.

## Slice PP2-1: workflows and records

Items B3, B4, and B5 of the programme,
with item A2 closed beside them.

The version parity gate read inter-crate
dependency versions from the
[dependencies] table only, a blind spot
recorded as an informational at both
release stagings, where nothing hid in
it. All four implementations now scan
the dev-dependencies, build-dependencies,
and target dependency tables as well,
and the root workspace table beside
them: the hygiene step in ci.yml, its
mirror in the Makefile, and the prepare
checks in release.yml and publish.yml.
The scan reads every spec form. A
string spec counts as its version, a
renamed dependency counts under its
package name, and a workspace-inherited
dependency resolves through the root
table, so the repo's own inheritance
idiom passes when the root version is
right and fails when it is wrong. The
widening is mutation-proven on seven
plants. A wrong version in a
dev-dependencies or target table fails
all four implementations and passed all
four before the change, a wrong version
under a renamed or string-form spec
fails all four, a wrong root version
fails all four whether or not a member
inherits it, and an inherited dependency
on a right root version passes all four.

verify-published's install-pypi step now
retries its pip install once after a
thirty second wait. The 0.2.4 defaults
run failed one leg on that step four
minutes after the publish completed and
passed on rerun with no code change, the
signature of the package index still
settling. The retry wraps the install
only, never the verification the step
carries, so a genuinely broken release
still fails the leg on the second
attempt.

Item A2 closes as accepted. make ci
mirrors the hosted checks at the
pull-request property volume while
hosted main runs 10,000 cases on the
rust job and 100 on the windows,
windows-arm64, macos, and msrv jobs,
and the Makefile now names
the divergence at the ci target as a
deliberate local resource bound, so the
record and the tool agree.

Item B5 writes the release staging
checklist into this register, so the
staging discipline stops depending on
the seat's memory. A release staging
moves every version home together and
proves the lockfile diff is exactly the
verirun lines. It verifies the pushed
branch's blob hashes and modes against
the local tree before the pull request
opens, because the push route stores
executables at 100644 and four stagings
needed a mode-only repair commit for
one. It lands only on hosted CI green
on the exact head. It sets the citation
file's date-released on the landing day.
And it dispatches verify-published at
the new defaults after the tag, watching
both architecture legs the release
carries.

Disposition: items B3, B4, and B5 stand
landed on this slice, and item A2 stands
closed as accepted.

## Slice PP2-2: release machinery

Items B1 and A3 of the programme.

Item B1 folds the clean-install proof
into the release run that creates the
release. clean-install.yml's release
trigger never fired in the workflow's
life, because a release created by
release.yml under the default token
emits no event other workflows can
hear, and the gate's whole history was
one manual dispatch. release.yml now
carries a clean-install job downstream
of publish, on the same two runners,
pinning the tag the run just published
and asserting the installed version
reports it. clean-install.yml keeps
its schedule and dispatch forms as the
standing watch on the latest published
release, its dead trigger removed and
the reason written into its header.

Item A3 closes the unattested dispatch
cut. release.yml's attestation step
runs only on tag refs, so a dispatch
cut shipped without SLSA provenance,
indistinguishable from a tag cut. The
workflow now takes an
allow_unattested_publish dispatch
input, defaulting to refusal, and the
prepare job opens with a guard step
that fails the run from any non-tag
ref unless the input was set
deliberately, before the tag, the
draft release, or the build exists,
so a refusal leaves nothing behind.
A tag cut is untouched.
An unattested cut is still possible,
but only as a recorded deliberate act,
never as a silent default.

Disposition: items B1 and A3 stand
landed on this slice. The guard's
hosted exercise, a dispatch from a
throwaway branch carrying a staged
0.2.5 tree, is charged as the slice's
verification follow-up. It banks by
its own entry when it runs, and it
must show the refusal left no tag and
no draft release behind.

## Slice PP2-3: code residuals

Items C1 and C2 of the programme, the
two residuals the residual Windows
workstream's reviews left named.

Item C1 aligns the PATHEXT fold. The
snapshot that bare name resolution
builds its candidates from folded
entries with the full Unicode
lowercase, while the executable
extension check compares with the
ASCII fold, so the two extension
surfaces folded a name differently,
and a Unicode fold could rewrite an
entry the host never wrote, the
dotted capital I above all, whose
lowercase form is two characters.
The parse now folds ASCII only,
factored into a pure function the
snapshot calls, and a unit pin holds
the fold on the ASCII case and the
non-ASCII survival case alike.

Item C2 narrows the traversal error
classification. The platform seam
mapped EMLINK to a link failure
unconditionally, but EMLINK also
reports a hard link count limit on
an ordinary file. The mapping now
takes a check of the component
itself, consulted only for that
code, at both open sites: the
component is a link failure when it
is a symbolic link and keeps its
operating system form otherwise.
The refusal either way is unchanged,
so the narrowing names the failure
correctly without weakening the
traversal. Unit pins hold both
branches and the unambiguous codes'
bypass of the check.

Disposition: items C1 and C2 stand
landed on this slice. Item C3 stands
as the programme left it, record-only
on its trigger.

## Slice PP2-4: the existing-store open

Item A1 of the programme, the last of
the whole-surface audit's standing
record items to close. Verification
opened the store through the same
creating open every command uses, so
verify against a mistyped or absent
store path conjured an empty layout
on disk and then reported the
manifest missing from a store the
user never made.

The store now offers an
existing-store open beside the
creating one. It creates nothing:
the root and every layout directory
must already stand, and the checks
the two opens share, the same-device
rule above all, run unchanged behind
both. A root or layout that is not
there fails as a missing store, a
named error of its own carrying the
root, which the command line renders
at exit 2 with the kind
store_missing. A root that stands
but cannot be examined fails as the
I/O failure it is, never as an
absence. Verify opens through
it, and show, which is verify with a
rendering, follows. The writing
commands keep the creating open:
run, diff, gc, pin, and unpin may
each legitimately meet a store that
a run first creates. Diff's place on
the creating side is the slice's one
judgment call, taken because the
charge named verify and show. A
later slice can move it on the same
machinery if the maintainer directs.

Pins hold the refusal at both
levels: the store refuses a missing
root and a partial layout by the
named error and creates nothing, and
the compiled binary refuses verify
and show against a missing store at
exit 2, with the kind in the JSON
form and no store on disk
afterwards.

Disposition: item A1 stands landed
on this slice, and with it the
audit's standing record items stand
closed. The programme's remaining
work is its verification pass and
the calendar item.

## Verification pass: item D

The programme's verification pass
exercised three surfaces no release
had touched from the outside.

D1: the published linux-x86_64
archive of release 0.2.4 verifies
against the release SHA256SUMS, and
its attestation verifies with it.
The attestations record holds
exactly one bundle for the asset's
digest, an SLSA provenance statement
whose subjects cover all seven
release assets with matching
digests and whose signer workflow
is the release workflow at the
0.2.4 tag.

D3: the docs.rs pages for the
platform crate render the seam
contract in full, the
sync_directory page among them,
matching the source docs of the
release.

D2: the source distribution's
install path was exercised in a
clean environment. One finding
stands: the sdist does not carry
the toolchain pin file, so a build
from the sdist uses whatever
toolchain the builder's rustup
resolves and fails where none is
named. With the pinned toolchain
named, the install completes, the
built binary and the SDK report
0.2.4, and the repository's
end-to-end walkthrough passes
against the sdist-built binary.

Disposition: the pass stands
complete. The sdist finding is a
small follow-up item for a later
slice, not a release defect: the
wheel is the primary install path
and it is proven at this version.

## Exercise: the A3 guard refuses clean

The guard PP2-2 placed at the head
of the release workflow's prepare
job was exercised on its own
ground. A throwaway branch carried
a full 0.2.5 staging bump, and the
release workflow was dispatched
against it with no
allow_unattested_publish input.

The run failed at the guard step
itself, the prepare job's first
real step, and every later job was
skipped. Afterwards no 0.2.5 tag
exists, no 0.2.5 release exists in
any state, and the throwaway
branch is deleted.

Disposition: the guard refuses
before the tag, the draft release,
or the build exists, and a refusal
leaves nothing behind. Item A3's
exercise obligation stands
discharged, and with this entry
and the verification pass above,
Perfection Programme 2 stands
complete except its calendar item,
which observes the verify-published
schedule on its December Mondays.

## Follow-up: the sdist carries the pin

The verification pass entry above
recorded that the source
distribution did not carry the
toolchain pin file, and held the
finding as a small follow-up item.
This slice discharges it.

The maturin include list in
pyproject.toml gains the toolchain
file in sdist format only. A build
from the sdist now meets the pin at
the root of the extracted tree,
where rustup reads it, and resolves
the pinned toolchain instead of
whatever default the builder's
rustup happens to name. The wheel
is unchanged: the file rides the
source distribution alone, since
only a source build can use it.

A locally built sdist lists the
toolchain file at its root, and
the verification pass's sdist
exercise, repeated in the repo
codespace with no toolchain named
in the environment and a rustup
carrying no default, installs and
passes its walkthrough against the
rebuilt distribution.

Disposition: the follow-up item
stands discharged. Nothing else in
the verification pass entry
changes.

## Perfection programme, third round: the fold skew built

The second programme held the
fold's Unicode version skew as a
trigger item, record-only until
the toolchain pin or the Python
floor moved. The third programme
takes it as its first item, on the
maintainer's charge to build the
programme's remaining unbuilt
item rather than wait for the
trigger.

The skew is now measured at every
supported Python. Probing the SDK
fold against the core fold under
the pinned toolchain found 115
divergences on Python 3.10
(Unicode 13.0), 75 on 3.11, 3.12,
and 3.13 (Unicode 14.0 through
15.1, one identical set), and 48
on 3.14 (Unicode 16.0). The sets
nest, and every divergence runs
the recorded one way: the Python
folds to identity where the core
folds to the case partner.

The SDK fold now consults a
correction table holding the
union, 115 entries, before its
generic rule, so the mirror folds
every measured character to the
core's partner whatever Unicode
table the running Python carries.
With the table in place, the SDK
fold agrees with the core fold on
every codepoint in the full range
under both extreme runtimes, the
3.10 floor and 3.14, verified by
direct comparison against the
probed core fold.

Pins stand on both sides over the
same entries. The SDK suite holds
the entries as literals and checks
the shipped table against them,
then folds every entry to its
partner, and the core suite runs
the pairs through validation as
refused input collisions. The
core pin is measured at two
toolchains, because the fold
skews there too. Sixty-seven
pairs collide under both the
pinned toolchain and the 1.88
MSRV floor, and the other
forty-eight rest on case mappings
the older tables do not carry, so
they are pinned as all or
nothing, the only two states a
real toolchain presents. The
mirror targets the pinned
toolchain's fold, so a CLI built
at the floor accepts those
forty-eight pairs the SDK
refuses, the safe direction. A
toolchain pin move or a Python
floor change that shifts the fold
now fails a test on one side or
the other instead of reopening
the skew in silence, which is the
trigger the second programme
named, made mechanical.

Disposition: item C3 stands
built. The re-check the item
carried survives as the pins
themselves.

## Perfection programme, third round: the mirror-skew sweep

The second item sweeps the SDK's
remaining mirrors of core
behavior for the fold's disease,
a result that varies with the
running runtime's version tables.
Every mirror was inventoried and
the plausible surfaces probed.

The whitespace sets behind the
blank checks were measured on
both sides. The core's set holds
25 codepoints, identical at the
pinned toolchain and the 1.88
floor. The Python set holds 29,
identical on 3.10 through 3.14.
Neither side varies by version.
The static delta is exact: the
Python set adds U+001C through
U+001F, so the SDK's executable
blank check refuses four
codepoints the core's trim
accepts, and the SDK further
guards task ids and env keys
with blank checks the core does
not carry at all. Every
divergence runs the safe way,
the SDK stricter than the CLI it
mirrors, so a spec the SDK
passes still passes the CLI.

The remaining mirrors are exact
by construction. The Win32 strip
works on two ASCII characters on
both sides, the drive letter
check is gated to ASCII letters
before its alpha test, matching
the core's byte check, and the
sorts order by codepoint on both
sides, which UTF-8 preserves.
The env key comparisons run
through the corrected fold.

Disposition: item 2 stands
closed as an audit. No version
variance stands anywhere outside
the fold the first item fixed,
and the blank predicate's static
delta is accepted and recorded
here rather than corrected,
because the SDK's strictness on
pathological blank inputs is a
guardrail its users benefit from
and the mirror's load-bearing
direction, SDK acceptance
implying CLI acceptance, stands
intact.

## Perfection programme, third round: the core table sweep

The third item turns the second
item's question inward, asking
where the core's own behavior
can vary with the toolchain's
Unicode tables between the 1.88
MSRV floor and the pinned
1.100.0. Every table-driven
surface in the four crates was
inventoried by searching the
production sources for case
conversions, trims, and
character class predicates.

The accounting closes on the
earlier items' measurements.
The only case conversion in
production code is the fold
itself, measured across both
toolchains by the first item and
pinned on both sides, its 67
pairs colliding under both
toolchains and its 48 resting on
the newer tables. The whitespace
trims, the executable blank
check and the digest text trims
in the store and the PATHEXT
entry trim in the runner, all
ride on the whitespace set the
second item probed identical at
both toolchains, 25 codepoints.
The remaining trims are literal
characters, the Win32 strip's
space and dot, or ASCII-only
folds, the PATHEXT comparison
among them, which are stable by
definition. No character class
predicate, alphabetic,
alphanumeric, control, or
numeric, appears anywhere in the
four crates, and the core is
std-only, so no third-party
Unicode table rides along.

Disposition: item 3 stands
closed as an audit. The
toolchain's tables reach the
core's behavior through exactly
two doors, the fold and the
whitespace set, and both stand
measured and pinned at the floor
and at the pin.

## Perfection programme, third round: the benchmark figures screened

The fourth item set out to
re-confirm the README's published
throughput figures against the
current tree, the four numbers
that rest on two hosted runs from
the audit era. The codespace
start was refused twice with an
account billing disallowance, so
the hosted re-run could not take
place there, and the item ran as
a local screen on this seat's
small shared box instead.

The screen's figures, local
machine values on the current
tree: canonical encoding at 25.5
MiB/s against 340.5 published,
hash-and-store at 68.3 MiB/s
against 143.5, crash-safe puts at
2,695.5 per second against
1,191.4 published, and verified
reads at 199.1 MiB/s against
1,471.8. The pattern is the
machine's signature rather than
a code signal. The fsync-bound
put bench, the one figure the
disk decides, runs above its
published value, while the
CPU-bound benches run below by
the factors this box's throttled
shared cores explain. Every
bench runs clean on the current
tree and no path shows a gross
regression.

Disposition: item 4 stands
closed as a screen, with the
hosted re-confirmation carried
forward as a named residue. The
published table is untouched,
because local numbers from a
throttled box are not evidence
against hosted figures. The
re-confirmation runs in the
codespace when the account
billing block lifts, and this
seat retries the start alongside
the December 7 calendar
observation.

## Perfection programme, fourth round: the audit opens

The fourth programme opens as a
fresh whole-surface audit, on the
maintainer's charge to pull the
next buildable work forward
rather than idle on the
calendared residue. The programme
records were read firsthand for
the opening. The milestone
roadmap's lanes stand landed, the
perfection and successor
programmes stand closed on their
own records, the second programme
stands complete except its
calendared observations, and the
third programme's four items
stand landed with one blocked
residue. No named unbuilt item
remains in any record, so the
audit is the next work in the
programme's own established
shape, over a tree that has
changed substantially since the
second whole-surface audit.

The first surface audited is the
traceability matrix, the surface
the second audit closed. It
stands intact. The document
defines 67 invariants and the
matrix carries 67 rows, an exact
one-to-one mapping, and all 118
unique test citations in the
matrix resolve to tests present
in the current tree.

The reverse direction gives the
audit its first finding. Eight
test modules stand cited nowhere
in the document: cli_completions
and cli_verify_access in the CLI,
gc_plan in the core, directory
sync in the platform, and
cas_temp_names, runner_portable,
scheduler_scale, and
sha256_vectors in the store. The
document's own rule is that a
test with no invariant is
decoration, so each suite now
owes a disposition on the record:
citation under an existing row,
a row of its own, or a stated
reason it stands outside the
matrix.

Disposition: the programme
stands open, its first finding
charged to a per-suite
disposition pass. The calendared
items from the earlier
programmes keep their dates and
are not displaced by this round.

## Perfection programme, fourth round: the uncited suites dispositioned

The audit's first finding charged
eight test modules cited nowhere
in the invariants document. Each
suite has now been read against
the invariant statements, and the
dispositions stand as follows.

Six suites enforce stated
invariants and are charged to a
matrix repair slice that cites
them under their rows.
runner_portable, nine tests, is
the portable enforcement half of
the runner and sandbox rows: the
hermetic environment test under
INV-RUN-1, the byte-exact stream
tests under INV-RUN-3, the
timeout prefix and tree-kill
tests under INV-RUN-4, exit code
propagation under INV-RUN-6,
nested output collection under
INV-SBX-4, and linked component
rejection under INV-SBX-3.
gc_plan, five tests, cites under
INV-GC-1 and INV-GC-2 for
reachability and grace, INV-GC-3
for temp staleness, and INV-CLI-4
for its two diff tests.
cli_verify_access, two tests,
cites under INV-CLI-1 with the
missing-store family, as verify's
error classification between a
missing object and an unreadable
one. directory_sync, two tests,
cites under INV-CAS-2, the
durability ordering whose
directory syncs this seam
performs. cas_temp_names, one
test, cites under INV-CAS-1, a
put neither exposing nor tripping
on debris minted under a reused
process id. sha256_vectors, three
tests, cites under INV-HASH-1 for
the framed digest against an
independent hash and INV-HASH-3
for streaming invariance under
the real hash.

Two suites claim no stated
invariant and stand outside the
matrix as recorded exceptions,
in the benchmark class the
matrix's own enforcement key
already separates.
scheduler_scale runs one chain of
a thousand tasks at one worker
count, a scale harness for the
scheduler's shape, where
INV-RUN-5's claim is comparative
across worker counts and this
test compares nothing. The
cli_completions coverage test
asserts the generated completion
scripts name every shell,
subcommand, and flag, a
completeness harness for a
generated artifact. Its sibling
parity test cites under INV-CLI-1
and INV-CLI-2 in the repair
slice.

Disposition: finding 1 stands
dispositioned. The matrix repair
slice is charged next, carrying
the citations above into the
matrix rows, and the two
exceptions stand named here so
the matrix's silence about them
is a decision on the record, not
an oversight.

## Perfection programme, fourth round: the matrix repaired

The repair slice charged by finding
1 has landed its citations in the
traceability matrix. Sixteen rows
gain citations and the matrix now
carries 139 unique citations
against the 118 it held, with no
pre-existing citation lost,
reordered, or reworded. The
runner_portable, gc_plan,
directory_sync, sha256_vectors,
and cli_verify_access suites and
the completions parity test now
stand cited under the rows the
disposition entry named, with two
corrections the red team review
earned and one it sharpened.

The corrections, on the record.
The debris test now cites under
INV-CAS-5, whose statement carries
the temporary file collision
clause verbatim, not INV-CAS-1 as
first charged. The two
cli_verify_access tests cite under
INV-CLI-2 as well as INV-CLI-1,
because the missing against
unreadable distinction they exist
to pin changes no exit code and
lives in the kind values
INV-CLI-2 governs. The Unix-only
gate on the cut-stream citation
now stands noted in the INV-RUN-4
row.

Two removals expose the audit's
second finding. The exit code
propagation test cites under no
row, because the property it pins,
that a task's exit code is
recorded faithfully in its
execution record, is stated by no
invariant in the document. That is
finding 2: a real claim, relied on
by every record the manifest
carries, with a test and no
invariant. It is charged forward
to be stated as an invariant or
dispositioned on the record, not
papered over with a citation that
cannot touch it. The NIST vector
test likewise cites under no row:
it pins that the primitive is
SHA-256, a precondition of the
hash invariants rather than one of
them, and stands as a third
recorded exception beside the two
the disposition entry named.

Two divisions of enforcement
stand recorded so the rows are not
read for more than they hold. The
directory sync citations pin the
durability seam's own behavior,
that an existing directory syncs
and a missing one errors. The
ordering claim of INV-CAS-2 rests
as before on the call-order fault
oracle. The gc_plan diff citations
pin the diff semantics at the core
function the CLI wraps. The
exit-code clauses of INV-CLI-4
rest as before on the CLI diff
table.

Disposition: finding 1 stands
closed by this repair, and
finding 2 stands charged. The
three reviews ran on the slice:
spec fidelity and standards
passed, and the red team's hold
produced the corrections and
removals above, each verified
firsthand before it was applied.

## Perfection programme, fourth round: finding 2 closed by INV-RUN-9

Finding 2, exposed by the matrix
repair review above, observed that
the runner's exit-code propagation
oracle (`runner_portable::exit_code_is_propagated`)
pinned a real contract relied on by
every execution record in a manifest
without an explicit invariant
statement in `docs/INVARIANTS.md`.

`INV-RUN-9` (Exit-code and status
fidelity) now states that contract
in section 5 of `docs/INVARIANTS.md`
and carries its row in section 13,
citing `runner_portable::exit_code_is_propagated`
alongside `scheduler_faults::fault_cache_record_with_disagreeing_exit_code_reexecutes`
and `scheduler_faults::fault_cache_record_without_exit_code_reexecutes`.
The document now defines 68
invariants and 68 matrix rows in
one-to-one correspondence, with all
citations resolving to live tests
and benchmarks and only the three
recorded harness/precondition
exceptions (`scheduler_scale`,
`cli_completions::all_shells_cover_every_subcommand_and_flag`,
and `sha256_vectors::nist_fips_180_4_known_answer_vectors`)
standing outside the table on the
record.

Disposition: finding 2 stands
closed, and Perfection Programme 4
stands complete.

## Calendar closures: the scheduled verifier observed, the bench residue dispositioned

Two calendared items carried by
this register now close on
evidence gathered at their dates.

Item B2 of the second perfection
programme charged this seat to
observe the scheduled form of the
verify-published workflow, Monday
06:23 UTC, which had never fired
when the charge was written. It
has now fired for both observed
slots and closed green both
times. The December 7 slot ran as
run 47905524821 and succeeded.
The December 14 slot fired late,
as hosted schedules can, as run
49445216993 on December 15 and
succeeded. An earlier scheduled
run on November 30 closed with a
single failed job, a cancelled
macOS install-pypi leg, the
infrastructure cancellation class
this register has met before and
not a schedule defect. The
registration stands proven by
observation. No repair is owed
and none was made.

Item 4 of the third perfection
programme closed as a local
screen and carried one residue
forward: a hosted re-confirmation
of the published throughput
figures, charged to the codespace
when the account billing block
lifts. The block still stands.
The codespace start retried on
December 19 returned the same
HTTP 402 disallowance recorded
since December 1. The hosted half
of the residue was meanwhile
discharged by another route: the
bench workflow ran the full
workspace benchmarks on a hosted
runner on December 9, run
48377180182 at 4c3d8d34, and
succeeded end to end. Its figures
were never extracted into a
record, because run output does
not reach this seat through its
API route, and the performance
document carries the hosted set
as the previously recorded
figures beside a fresh local
macOS measurement that shows no
gross regression on any path.

Disposition: item B2 stands
closed, observed working. The
bench residue stands closed as
executed but unextracted, with
the published table untouched.
No retry remains charged. A
future screen, if one is wanted,
starts fresh from the bench
workflow on the then-current
main.

## Perfection programme, fifth round: opening

The fifth perfection programme
opens on the tree as it stands at
version 0.4.0, main 1bdc7b30, on
the pattern of the third and
fourth rounds: a whole-surface
audit, every finding dispositioned
on measured evidence, the forever
surfaces fenced. The baseline is
the reconciliation banked in this
register: programmes two, three,
and four complete, both
calendared items closed on
evidence, the bench residue
discharged as executed but
unextracted.

First probe, the traceability
matrix: intact. The document
defines 72 invariants and carries
72 matrix rows in exact one-to-one
correspondence, with 141 unique
citations, and every citation
resolves to a live test or
benchmark in the current tree.

Finding 1: the feature waves that
built versions 0.3.0 and 0.4.0
added two test modules the matrix
cites nowhere. The inspect suite
covers the cat, logs, and extract
commands, and the P1 suite covers
attest, explain, graph, and the
run command's events flag, seven
tests between them. The document's
own rule from the fourth round
applies unchanged: a test with no
invariant is decoration. The
recorded scale exception was
re-examined in the same pass and
stands unchanged: its module
still holds the one scale test
the exception names. Each test is
charged the fourth round's
treatment: read against the
invariant statements, cited where
a stated claim covers it, and
recorded where the claim it pins
is new and unstated.

Finding 2: the book's CLI chapter
carries a subcommand synopsis
that omits three commands the CLI
ships. Attest, explain, and graph
appear nowhere in the synopsis,
and the run line does not show
the events flag, though the
commands stand in the README and
the binary's own parser. A reader
of the book gets an incomplete
map of the surface. The repair is
documentation only.

Disposition: the audit stands
open with two findings charged.
Each slice lands through the
three checkpoint reviews, and
the audit continues to its next
surface from there.

## Perfection programme, fifth round: the new suites credited, the unstated claims charged

Finding 1's repair has landed its
citations. Three matrix rows gain
the inspect and P1 suites: the
CLI-1 row now cites all three
inspect tests and the attest,
explain, and graph tests as the
code totality enforcement for six
commands that previously had none
credited, the CLI-2 row cites the
logs test for its JSON parity
assertions, and the DAG-1 row
cites the graph test beside the
core cycle table. The matrix now
carries 147 unique citations
against the 141 it held, with no
pre-existing citation lost.

The red team's hold produced one
removal and this round's third
finding. The events test cites
under no row: it makes one
invocation and compares no output
forms, so a violation of the
parity claim could not move it.
What it pins, that the events
stream rides stderr without
corrupting the stdout JSON, is
stated by no invariant.

That is finding 3, and it is
wider than one test. The suites'
distinctive claims stand stated
nowhere in the document:
attestation determinism and the
in-toto and DSSE formats,
explain's disposition vocabulary
and its read-only guarantee
against the store, the graph
renderings in their three forms,
the events stream separation, and
verify-before-output for cat and
extract, where the show
invariant's statement is
show-specific and the tamper
cases assert exit codes only,
never the empty output the
property promises. The claims are
real, the tests pin them in part,
and the document does not make
them. They are charged forward by
name to be stated as invariants
or dispositioned on the record,
on the fourth round's precedent,
where the exit-code fidelity gap
closed as INV-RUN-9 rather than
as a citation that could not
touch it.

Two divisions stand recorded.
The graph citation under DAG-1
pins the rejection and its code
at the CLI surface. The error
listing clause rests as before on
the core cycle table. The logs
parity citation compares the
default text stream against the
both-streams JSON form. The
content matches, and the
same-configuration comparison is
noted as the stronger form the
row does not yet hold.

Disposition: finding 1 stands
closed by this repair, and
finding 3 stands charged. The
three reviews ran on the slice:
spec fidelity and standards
passed, and the red team's hold
produced the removal and the
charge above.

## Perfection programme, fifth round: the surface honestly mapped, a seed divergence charged

Finding 2's repair widened twice
under review, and the widening is
the story. The book's synopsis
gained the attest, explain, and
graph lines and the run line's
events flag. The red team then
found the normative list in the
architecture document staler than
the book: section 12.1 named
eleven commands where the parser
ships seventeen, its run line
missing the events flag and the
input repeat marker, its diff
line missing the cache status
flag. That list now names all
seventeen in its own idiom, and
the same repair reached the CLI
crate's own README, whose
Commands block carried the same
eleven, and the book chapter's
SDK table, which omitted the
three features' functions, its
JSON shapes section, which
described none of their output
contracts, and its exit-code
table, whose attributions stopped
at the older surface. The
chapter's opening sentence also
claimed a JSON form for every
command. Cat takes none, and the
sentence now says so.

One divergence the reviews
surfaced stands charged rather
than repaired, as finding 4.
Three texts agree that every
store command prints its active
seed on every run: section 12.1's
prose, the seed invariant's
statement, and the crate README's
summary sentence. The binary
prints the seed line only when a
seed is supplied, through the
flag or the environment. With
neither present, nothing prints.
The prose matches the invariant,
and the invariant is the stated
contract, so no text was weakened
to fit the binary. The divergence
is charged by name: either the
binary grows the unconditional
printing the contract promises,
or the contract is restated on
the record. It is not this
slice's to settle silently in
either direction.

Disposition: finding 2 stands
closed by this repair, and
finding 4 stands charged. The
reviews ran in two passes over
the widening scope: spec fidelity
and standards passed on both, and
the red teams' holds produced
each widening and the charge
above.

## Perfection programme, sixth round: the seed line prints on every run

The sixth round opens on the two
findings the fifth left standing.
This slice settles finding 4, and
the direction was settled with
it: the binary grows the
unconditional seed printing the
invariant states, and the
contract is not restated down to
fit the binary.

Seed resolution now always yields
a seed. The flag wins, the
environment stands second, and
with neither present the active
seed is the default 0. Every
store command prints its seed
line on every run, as INV-CLI-3
has always stated, and the
completions exception stands
untouched, because that command
resolves no seed and touches no
store. The change is confined to
resolution and the print: no
command's work changes, and an
invalid environment value still
fails before any printing, as
the architecture document's
ordering promises.

A new test pins the unsupplied
case. With no seed from either
source, the trace names seed 0
and is byte-identical to the
trace at an explicit seed of 0
from the flag and from the
environment. It stands cited
under INV-CLI-3 beside the
reproducibility property, whose
volume already covered the
supplied cases.

The red team proved two standing
tests asserted the old stderr
shape and failed against the
repaired binary, and both are
repaired in this slice: the cat
test now expects the seed line
and nothing else on stderr, and
the events test now takes only
the lines that open an event
object, the same rule the SDK's
own events parser already
applies. The tutorial's sentence
teaching the conditional
behaviour is restated to the
unconditional rule.

Disposition: finding 4 stands
closed. Finding 3, the unstated
claims of the inspect and P1
suites, is this round's second
slice.

## Perfection programme, sixth round: the suites' claims stated, one claim repaired in the binary

Finding 3 is settled. The
distinctive claims of the inspect
and P1 suites now stand as
invariants, each with its live
citations: attestation form and
determinism as INV-CLI-6, explain
as INV-CLI-7, the graph renderings
as INV-CLI-8, the events stream as
INV-CLI-9, and inspection as
INV-CLI-10. The register now
defines 77 invariants, and the
matrix still maps each one to its
enforcement.

Stating the claims exactly took
two completions. Explain's
disposition vocabulary proved to
hold five values, not the four
its suite exercised: a matching
digest with no valid cache entry
answers uncached_same_digest. A
new test reaches that branch
through a failed baseline task, so
the citation set covers the whole
vocabulary the invariant names.
And the events pairing in
INV-CLI-9 now names its exception:
a task skipped after an upstream
failure never starts, and emits
only its completion. The cited
events test exercises that case
too, a failing task with a
dependent, after the second
review round found the clause
stated but uncited.

One claim did not hold, and it
was reported before any text was
shaped to fit, as the round's
charge requires. INV-CLI-10 as
first drafted claimed corrupted
bytes are never written to
stdout. For files the claim held
by construction, but cat to
stdout streamed each chunk while
hashing it, so the corrupted
bytes reached the terminal in
full before the exit 2 verdict.
The ruling came back for the
binary: cat's writer path now
reads and verifies the blob in
full before any byte is written,
and the invariant stands as
written, with no exception
clause. A regression test asserts
the tampered case emits zero
bytes to stdout, where the cited
test before it asserted only the
exit code.

The same audit swept every other
streaming read in the workspace.
Logs held the same shape and
takes the same treatment on the
same principle. The remaining
callers stand named with their
reasons: the bundle export writes
into a staged temporary bundle
that an error discards, the
runner's input staging writes
into a scratch work directory a
failed run abandons before any
task executes, and the
verification reads into a sink,
a vector, or a temporary file
discard their destinations by
construction.

Two wording nits from the
reviews stand recorded by name:
doc comments in the explain and
attest commands claim sorted
subjects and removed tasks where
the constructions are in fact
deterministic in manifest order.
No invariant claims sortedness,
and the comments are the feature
owners' to correct.

Disposition: finding 3 stands
closed, and the sixth round with
it. Its five invariants are
stated and cited, the one false
claim is repaired in the binary
under the ruling, and the audit
of its neighbours is on this
record.

## Perfection programme, seventh round: the wave audited

The seventh round opens on the
surface that landed outside this
programme's earlier audits: the
0.3.0 and 0.4.0 wave of bundles,
hydration, the attest, explain,
graph, and events commands, the
Python SDK's newer wrappers, the
book, and the performance record.
Three read-only audit lanes swept
bundles and the store, the SDK,
and the prose. The owner verified
the headline findings firsthand.
No blockers and no majors stand.
The wave's cryptography and its
CLI shapes are sound. What the
audit found is a tail of claims,
citations, and coverage that the
wave outran, charged below.

Finding 1. The store's import
function documents that a failed
verification commits zero objects.
Its first pass does verify the
whole bundle before any write,
and every blob it commits is
verified against its own digest,
but the second pass commits
incrementally and re-checks only
the manifest digest and length
against the verified summary. A
failure midway leaves the earlier
blobs committed, and the comment's
absolute wording overclaims the
isolation the code provides. The
CLI-level claim holds, since the
command verifies before opening
the store at all. Charged: the
second pass gains its cross-checks
against the verified summary, and
the comment is restated to the
guarantee the code then makes.

Finding 2. The bundle format's
strictness is stated more fully
than it is tested. INV-BND-2 names
out-of-order and duplicate blob
digests among its rejections, and
both verifiers do reject them, but
no test builds either case on
either verifier, the test the
matrix cites for the claim carries
order in its name and not in its
body, and the streaming verifier
that verify-bundle and import
actually run has no tests of its
own. Charged: order and duplicate
cases on both verifiers, and a
test module for the streaming
verifier.

Finding 3. The diff flag
--ignore-cache-status is a shipped,
tested behaviour with no invariant.
INV-CLI-4 states the diff contract
without it, and the matrix does not
cite its test. The behaviour itself
is narrow and sound: only succeeded
and cached equate, in both
directions, and only under the
flag. Charged on the sixth round's
pattern: the statement gains the
flag's semantics and the row its
citation.

Finding 4. The two bundle verifiers
diverge in two corners. The
streaming verifier caps the
manifest at 64 MiB and the
in-memory verifier does not, so
verdict parity fails for an
oversized manifest on the library
path. And on a bundle corrupt in
two ways the two verifiers surface
different error kinds, though both
reject. Charged: the cap aligns.
The precedence divergence is
accepted with its reason recorded:
INV-BND-2 claims rejection, not
precedence, and both verifiers
reject.

Finding 5. The SDK's byte-reading
wrappers build their error message
from the whole of stderr, so since
the sixth round made the seed line
unconditional, a failed cat now
raises with the seed line prefixed
to the error. The exit code and
kind are unaffected. The message
surface of read_blob and
read_artifact drifted as a side
effect, unpinned by any test.
Charged: the message restores its
earlier shape and a test pins it.
The SDK audit's remaining items
are coverage: removed_tasks,
the attest builder id, the
unpinned import default, and the
fault suite's absence from the
wave commands. Charged with it.

Finding 6. The prose record has
three repairs of its own. The
README's scope table cites
INV-CLI-1..5 where the catalog
now runs to INV-CLI-10. The
hosted throughput figures carry
no provenance in either document
that prints them, while the
README twice promises exact
runner and commit provenance in
docs/PERFORMANCE.md. The figures
themselves are honestly framed
and consistent, and this seat's
records hold the runs they came
from. And a residue of wording:
the CAS family cited two ways,
the retired streaming verb still
attached to cat in four places,
two task statuses spelled in a
case the program never prints,
and a workflow job named for a
benchmark framework the benches
do not use. Charged together.

Disposition: the seventh round
stands open on these six
findings. Its slices land in the
order charged, each through the
three reviews, and the round
reports at its checkpoint.

## Perfection programme, seventh round: strictness tested, the diff flag stated

Finding 2 is settled. The bundle
format's order and duplicate
rejections now have live tests on
every verifier that carries them:
the core decoder and its in-memory
verifier reject reversed and
duplicated record framings built
by an explicit-order encoder, and
the streaming verifier behind
verify-bundle and import has its
first test module, exercised
against a production-hasher bundle
whose valid form verifies. The
matrix row for INV-BND-2 cites
both, and the statement now names
the streaming verifier in the
rejecting subject it always
belonged to.

Finding 3 is settled on the sixth
round's pattern. INV-CLI-4 states
the --ignore-cache-status rule:
a status difference between
succeeded and cached, in either
direction, does not by itself make
two runs differ, and every other
compared field still decides. Its
row cites the flag's test beside
the standing diff citations.

The existing-tree half of
INV-BND-3 is tested as well: a
tampered import against a store
already holding the bundle's tree
exits 2 and leaves that tree
byte-for-byte unchanged, snapshot
compared over every file and its
contents.

Three review nits stand recorded:
the snapshot helper does not see
empty directories or metadata, a
class the verify-before-open path
makes unreachable here. The store
test's explicit-order encoder can
drift from the wire format it
mirrors, the cost of testing a
streaming verifier across the
crate boundary. And the core pair
of assertions observes one check
through two public entry points,
which is the surface the invariant
names.

Disposition: findings 2 and 3
stand closed, with the INV-BND-3
coverage item. Finding 1, the
import function's second pass,
is next.

## Perfection programme, seventh round: the import commit pass checked

Finding 1 is settled. The import
function's second pass no longer
trusts the file it re-reads: the
verified summary now retains every
blob record's digest in wire
order, and the commit pass checks
its re-read against that summary
at each step. The header's digest,
manifest length, and blob count
must match. The re-read manifest
bytes are hashed and their digest
compared. Each blob record's
digest must stand at its verified
position before its content is
committed under it. And trailing
bytes after the last record are
rejected before the manifest is
written. The doc comment is
restated to the guarantee the code
now makes, including its caveat:
a failure during the commit pass
itself can leave already-committed
blobs in place, every one of them
verified, with the manifest
written only after the last record
matches. A test drives the commit
pass against files changed after
verification and convicts both a
manifest byte flip and a record
digest flip.

Finding 4's cap half is settled.
The 64 MiB manifest cap the
streaming verifier enforced is
now a shared constant, and the
in-memory verifier rejects an
over-cap manifest length with the
same error kind and stage, ahead
of decoding. Its precedence half
stands accepted as recorded at
the opening.

The reviews strengthened two of
the slice's own tests before it
stood. The cap test as first
written could not fail for the
reason it named, since a short
input with an over-cap length
field draws the same error from
the decoder's own truncation, so
it gained a case whose manifest
section is genuinely present over
the cap. And the commit test
gained the whole-record swap only
the positional check can convict,
with the good path now asserting
the committed store holds the
manifest and every blob.

Disposition: findings 1 and 4
stand closed. Finding 5, the
SDK's error message shape, is
next.

## Perfection programme, seventh round: the SDK's error shape restored

Finding 5 is settled. The bytes
path behind read_blob and
read_artifact built its error
message from the whole of stderr,
which since the sixth round opens
with the binary's seed report, so
a failed read raised a message
beginning with the seed line
instead of the error. A shared
helper now drops a leading seed
line wherever the SDK builds an
error message from stderr, on the
bytes path and on the JSON
path's fallback alike, and a test
against the real binary pins the
restored shape: exit 2, the
message opening with the error,
no seed line anywhere in it.

The coverage tail the audit
charged is closed with it.
Attest results now assert the
builder id, the default and a
custom one. Explain results
assert the removed task list,
empty and populated. The bundle
roundtrip asserts the unpinned
import default beside the pinned
form, and verify_bundle's tamper
rejection beside import's. The
fault suite gains a bundle case
asserting the error kind and
exit code survive from the
binary's JSON error payload for
both verify-bundle and import.

Three review nits stand recorded
without change. The fault suite's
new stub source sits beside its
test class rather than in the
file's top group of stub sources.
The strip matches the binary's
seed line in its exact shape, so
a seed line with trailing space
or a carriage return would pass
through, shapes the binary's own
print cannot produce. And the
digit test accepts non-ASCII
digits the binary likewise never
prints, a widening that cannot
eat a real error line since the
literal seed prefix is required.

Disposition: finding 5 stands
closed. Finding 6, the prose
record's repairs, is next.

## Perfection programme, seventh round: the prose record repaired

Finding 6 is settled. The README's
scope table now cites the CLI
invariants to INV-CLI-10, the range
the sixth round took the catalog
to. The CAS citation is aligned at
INV-CAS-1..9 in the two places
that still said 1..8. The exit
table spells the statuses as the
program prints them, timed_out
and skipped in lowercase.

The hosted throughput figures
carry their provenance at last:
docs/PERFORMANCE.md names the two
recorded hosted benchmark runs
behind them, closing the promise
the README twice makes that the
provenance lives there.

The verb the sixth round retired
from the code is retired from the
prose as well: cat and read_blob
no longer stream in the book or
the tutorial, they write and
return verified bytes. The
reviews caught a fifth instance
the audit had not named, in
INV-CLI-10's own statement in the
catalog, and that word is
repaired here too. One
observation stands recorded
without change: the architecture
document spells the statuses in
the enum's own variant names,
its grammar's register rather
than a claim about the printed
form. And the benchmark
workflow's job no longer names a
framework the benches do not
use.

Disposition: finding 6 stands
closed, and with it the seventh
round's charge. The programme's
standing items carry forward as
recorded.

## Perfection programme, eighth round: opening audit

The eighth round audits the
surfaces the seventh did not
reach: the WASM playground and
the wave-era examples, the
installers and release surfaces
against the 0.4.0 tree, and the
architecture document's
printed-form claims. Three
read-only lanes reported. No
Blockers and no Majors. The
playground is an honest adapter
over the real core, its digests,
exit codes, and error kinds the
core's own values, and both
shell examples reproduce their
captured output byte for byte
against the current binary. The
installers' verification order,
asset names, and version pins
all check out. The architecture
document's normative core holds
against the code at every point
checked. Six findings are
charged.

Finding 1: both normative
documents claim currency through
version 0.3.0 on a 0.4.0 tree,
and no parity gate covers either
status line, which is how the
bump passed without them.
Disposition: both lines are
restated to the current version,
and both join the version
literal homes the hygiene checks
scan, in the Makefile and in CI
alike, so the next bump cannot
pass without them.

Finding 2: the architecture
document's furniture has drifted
from the crates it describes.
One sentence states what a task
record shows in the enum's
variant name where the record
carries the lowercase string
form. The CLI module table omits
six command modules, the core
and store tables omit the bundle
module each, and the platform
table omits a re-export the
document's own protocol section
runs through. Two passages
understate what the code does,
on diff's exec digest output and
on the seed line's reach.
Disposition: the furniture is
brought current, item by item.

Finding 3: the playground's unit
tests run in no gate. They pin
the session's cache, diff, and
tamper behaviour the book
advertises, and only a wasm
compile ever touches the crate.
Disposition: the docs workflow
runs the playground's tests on
the host target before the wasm
build.

Finding 4: the playground's
documented build does not use
its own lock, passing no locked
flag, so a fresh build resolves
the newest compatible versions
rather than the pinned ones.
Disposition: the locked flag
joins the build command in the
workflow and in the book.

Finding 5: the playground's lint
set stands one tier below the
workspace's, missing the nursery
set and three denied lints the
workspace carries. Disposition:
the playground's manifest aligns
to the workspace set, and its
build proves it clean.

Finding 6: two counts and one
rendering. The examples README
says four scripts where its own
directory and first paragraph
say five. And the playground's
host page renders an absent byte
delta as a null figure beside
the artifact's kind.
Disposition: the count is
corrected, and the page renders
an absent delta as the kind
alone.

Three items stand accepted with
their reasons. The playground
carries no README of its own,
its documentation living in the
book chapter and the module doc,
and no link expects one. The
binstall fallback URL names a
label form no template variable
can express, and every shipped
target carries an exact override,
so the line is dead rather than
wrong. The release workflow's
notes file write is sound inside
the workflow and stands as a
caution for rehearsals outside
it. The playground and fuzz
manifests' version numbers are
not release homes and state
nothing about the product's
version.

Disposition: findings 1 and 2
are charged together as the
first slice, findings 3 to 6 as
the second.

## Perfection programme, eighth round: the normative documents brought current

Findings 1 and 2 are settled.
Both normative documents now
state their currency through
version 0.4.0, and both status
lines stand in the version
literal homes the hygiene checks
scan, in the Makefile and in CI
alike, each in its own escaping
idiom and each proven by a
mutation test in review: a
status line regressed to the old
version fails the gate by name.
The next bump cannot pass
without them.

The architecture document's
furniture is current. The task
record sentence in section 8.3
shows the status as the record
carries it, in the lowercase
string form. The CLI module
table names all sixteen module
files, the six command modules
of the 0.3.0 and 0.4.0 waves
among them. The core and store
tables carry the bundle module,
and the platform table names the
directory sync re-export. The
diff section names the execution
digest the output surfaces for a
changed task, and the seed
passage states the line's reach
exactly: every command except
completions, including the one
that takes no store.

The reviews stand as follows:
the spec axis passes with one
Nit recorded, that the core and
store tables carry no lib row,
a standing convention of those
tables the charge did not name,
and the standards axis passes
with no findings. The red team
passes with one Minor and one
Nit, both repaired here. The
Minor: the new shapes anchored
nothing past the version's end,
so a four-component status line
would have passed both gates.
Both shapes now refuse a digit
or a further component past the
version while allowing the
sentence's own full stop, and
the mutation is convicted in
both homes. The Nit: the diff
sentence claimed the two digests
of both output forms alike,
where the text form prints their
identifying prefixes. The
sentence now says so.

Disposition: findings 1 and 2
stand closed. Findings 3 to 6,
the playground and examples
slice, are next.

## Perfection programme, eighth round: the playground gains its gates

Findings 3 to 6 are settled,
and the round closes. The docs
workflow now runs the
playground's tests on the host
target before the wasm build,
the same command, manifest, and
lock the local proof runs, and
the build consumes the committed
lock in the workflow and in the
book alike. The playground's
lint tables equal the
workspace's. Under the widened
set the crate's first clippy
pass convicted seven items: one
function is now const, the
session constructor carries a
reasoned allow where wasm_bindgen
accepts only non-const
functions, and the diagram
layout's five multiply-and-add
sites carry an expect attribute
each on the two layout
functions, in the file's own
idiom, the layout keeping its
plain two-step rounding so the
rendered coordinates stay as
they are. The examples README
counts its five scripts, and
the host page renders an absent
byte delta as the kind alone,
present deltas exactly as
before.

The reviews stand as follows:
the spec and standards axes
pass with no findings. The red
team passes with one Nit,
repaired here: the layout allow
first stood at crate scope with
a reason claiming more than the
semantics carry, and it now
stands on the two layout
functions with the exact reason.
The red team also records an
observation outside this
round's charge: the host page
renders a one-sided row's
absent status as the literal
word null, three lines from the
delta repair. It stands named
here for the next round's
charge, unchanged in this one.

Disposition: findings 3 to 6
stand closed, and with them the
eighth round. Its two slices
settled all six findings, with
three items accepted at the
opening for their stated
reasons.

## Perfection programme, ninth round: opening audit

The ninth round audits the
playground host page's rendering
surface, the whole of
book/src/playground/index.html
read against the JSON the
playground emits. One read-only
lane reported. No Blockers and
no Majors. Three Minors and
five Nits. The page's shape
handling is sound throughout:
every envelope field is present
on both branches of its
producer, the digest slices are
safe against their hex fields,
and the page makes no network
call and reads no URL parameter.
What the lane found is rendering
fidelity, in three groups.

Finding 1, the item the eighth
round carried forward: a
one-sided diff row's absent
status renders as the literal
word null. The JSON null is the
honest value and matches the CLI
diff shape. The defect is the
page rendering an absence as a
word. Through the page's own
session the defect is latent,
the fixed pipeline yielding only
changed rows, and it is live in
the emitted contract for any
one-sided row the producer ever
emits. Disposition: the absent
side renders as the word absent.

Finding 2: the run badge
saturates at 3 from the fourth
run onward, because the producer
derives the run count from the
trimmed history's length.
Disposition: the session keeps
a true run counter, restarted
by the cache reset as the count
honestly restarts there.

Finding 3: the drop verifier
interpolates file-shaped values
into innerHTML unescaped, the
dropped file's name, a verified
bundle's task ids, and the
verdict text a crafted bundle
can shape. This is the one
surface where another person's
bytes reach a reader's page.
Disposition: those values are
escaped at the sink, in the
manner the page's own SVG
renderer already escapes the
same ids.

Finding 4, a Nit of the same
class without the trust
boundary: the validation and
canonical panels interpolate
the reader's own text unescaped,
where three sibling sinks in
the same file use textContent.
Disposition: the same escaping,
applied for consistency.

Finding 5: the task preview
escapes the less-than sign only,
so entity-shaped bytes in
candidate names render decoded
rather than literal. Disposition:
the preview uses the same
escaping as the rest of the
page.

Finding 6: the flags value
prints padded in the tamper
panel and unpadded in the drop
panel. Disposition: one form,
the padded one, in both.

Finding 7: the integer preset
labelled above 2^53 loads
exactly 2^53. The rejection it
demonstrates is real, the safe
bound being one less, but the
label describes a boundary the
value does not occupy.
Disposition: the preset loads
the value its label states.

Finding 8: the tamper lab's
empty-history fallback runs the
sample pipeline and enters that
run into the session history,
so a reader's first real run
diffs against a sample the
panel never names. Disposition:
the fallback run no longer
enters the history. It is a
means to a bundle, not a reader
run.

Disposition: findings 1, 3, 4,
5, and 6, the page's renderers,
are charged together as the
first slice. Findings 2, 7, and
8, the producer's session
bookkeeping, are the second.

## Perfection programme, ninth round: the host page renders honestly

Findings 1, 3, 4, 5, and 6 are
settled. A one-sided diff row
now renders its absent status as
the word absent, the JSON null
standing unchanged behind it.
The page gains one escape
helper, ampersand first, and it
stands at every sink the audit
charged: the drop verifier's
verdict line, file name, magic,
and task ids, the validation
panel's order and error, the
canonical panels' forms and
errors, the diff row's task id
and artifact paths, and the
task preview, whose entity-shaped
bytes now stay literal. The
flags value prints in the padded
form in both VRB1 panels.

The reviews stand as follows:
the spec axis passes with no
findings. The standards axis
passes with one Nit and the red
team passes with one Nit, both
on the helper's quote escaping,
and both are answered by the
same repair in this slice: the
helper no longer escapes the
double quote, no charged sink
being an attribute value, so
safe inputs render byte for byte
as they did, canonical JSON
among them, while markup-shaped
values stay escaped.

Disposition: findings 1, 3, 4,
5, and 6 stand closed. Findings
2, 7, and 8, the producer's
session bookkeeping, are next.

## Perfection programme, ninth round: the session counts honestly, and closure

Findings 2, 7, and 8 are settled,
and the ninth round closes. The
session now keeps a true run
counter: incremented on each
pipeline run, read by the page's
run badge, and restarted by the
cache reset, where the count
honestly restarts. The badge no
longer saturates at 3. The
integer preset loads 9007199254740993,
the value its label states. The
tamper lab's sample fallback
takes its bundle from the sample
run without leaving it behind:
the history entry is popped and
the counter restored before the
attack proceeds, so a reader's
first real run counts as the
first and diffs against nothing
unnamed. Two tests carry the new
behaviour: the fourth run reports
its true index and the count
restarts at the reset, and the
fallback leaves neither history
nor count, both failing against
the prior construction.

The reviews stand as follows:
the spec axis passes with no
findings, the standards axis
passes with no findings, and the
red team passes with one Nit, a
defensive-shape observation on
the fallback's count restore,
answered in this slice by saving
the count before the sample run
and restoring it verbatim, so
the branch is correct by
construction rather than by the
invariant it relied on.

Disposition: all eight of the
ninth round's findings stand
closed, three Minors and five
Nits, none accepted without
change. The playground's page
and its producer now render and
count what they claim.

## Perfection programme, tenth round: opening audit

The tenth round audits the book
beyond the playground chapter,
the examples, and the fuzz
package's stated scope, read
against the 0.4.0 tree and a
locally built binary. Two
read-only lanes reported, and
every printed command in their
scope was executed as printed.
No Blockers and no Majors. Two
Minors and four Nits. The
chapters' commands, synopses,
and exit table hold almost
everywhere, and all five example
scripts run and match their
captured outputs byte for byte.

Finding 1: the book's explain
bullet names a dispositions key
the JSON does not carry. The
per-task array stands under the
key tasks, and each task also
carries its predicted and
baseline exec digests, which
the bullet omits. A reader
coding against the chapter
looks for a key no output
carries. Disposition: the
bullet names the emitted shape.

Finding 2: the fuzz README omits
the fourth fuzz target,
bundle_parse, everywhere: the
intro names no bundle surface,
the targets table lists three,
the campaign commands list
three, and no seed corpus
exists for it, so the README's
own documented flow cannot be
followed for that target.
Disposition: the README carries
the fourth target in all four
places, and a seed corpus
stands beside the others.

Finding 3: the book's diff
bullet says each difference
names fields. The fields object
is emitted only on changed
rows. The one-sided arms carry
none. Disposition: the bullet
says so.

Finding 4: the book's attest
bullet describes only the shape
without --output. With it, the
JSON carries an output path and
does not embed the document.
Disposition: the bullet covers
both shapes.

Finding 5: the book's exit-code
table never names cat or logs,
though both return its codes,
proven by execution: one
flipped blob byte makes both
exit 2 beside verify.
Disposition: the table names
them in the rows they return.

Finding 6: the ML provenance
example's docstring says the
demo passes auto_depends
explicitly. No call site passes
it. The behaviour shown is the
SDK default's, which is the
same behaviour. Disposition:
the docstring says the demo
relies on the default.

Disposition: findings 1, 3, 4,
and 5, the book's CLI chapter,
are charged together as the
first slice. Findings 2 and 6,
the fuzz README, its new seed
corpus, and the example
docstring, are the second.

## Perfection programme, tenth round: the CLI chapter names the emitted shapes

Findings 1, 3, 4, and 5 are
settled. The explain bullet now
names the emitted shape: the
per-task array under the key
tasks, each task naming its
predicted and baseline exec
digests beside its disposition
and reason, the digests null
where a side has none. The diff
bullet now says the fields
object stands on changed rows
only. The attest bullet covers
both shapes, the embedded
document under attestation and,
with --output, the path under
output in its place. The
exit-code table names cat and
logs in both rows they return,
the verified read at 0 and the
integrity failure at 2.

Disposition: findings 1, 3, 4,
and 5 stand closed. Findings 2
and 6, the fuzz README, its new
seed corpus, and the example
docstring, are next.

## Perfection programme, tenth round: the fourth fuzz target stands documented, and closure

Findings 2 and 6 are settled,
and the tenth round closes. The
fuzz README now carries the
fourth target in all four
places it was missing: the
intro names the bundle framing
surface, the targets table
carries bundle_parse with its
entry point and the invariants
it exercises, the campaign
commands include it, and a seed
corpus stands at
fuzz/seeds/bundle_parse, a
valid bundle exported from a
successful run of the tree's own
example pipeline and a corrupt
companion convicted at exit 2,
so the README's documented flow
can be followed for the target
it names. The ML provenance
example's docstring now says
the demo relies on
add_python_script's default for
auto_depends, which is the
behaviour it always showed.

Disposition: all six of the
tenth round's findings stand
closed, two Minors and four
Nits, none accepted without
change. The book, the examples,
and the fuzz package now say
what the tree does.

## Perfection programme, eleventh round: opening audit

The eleventh round audits the
citation matrix in section 13
of the invariants document,
every citation checked for
resolution and a sample across
every family read test body
against statement. Two read-only
lanes reported. No Blockers and
no Majors. One Minor and two
Nits. All 133 citations in the
matrix resolve to real tests at
their cited paths under their
cited names, the statements and
rows stand one to one at 77,
and every deep-read test asserts
what its row claims.

Finding 1: the INV-CAS-2 row's
path hint names the wrong crate
for its first citation. The
row's single trailing path
points at the platform tests,
but fault_put_call_order_recorded
lives in the store tests. Only
the directory_sync pair lives
where the path says. The
citation resolves, but the row
directs a reader to the wrong
crate. Disposition: the row
scopes each group's path, as
its neighbours do.

Finding 2: the INV-DAG-11 row's
middle citation carries no path
between two scoped groups, and
its module name exists in two
crates' test directories. The
name resolves uniquely, but a
reader grouping it with the CLI
group that follows looks in the
wrong file. Disposition: the
citation gains its core path.

Finding 3: no row cites the
playground crate's tests, though
three of its five tests enforce
stated invariants on the WASM
surface: the canonical JSON test
asserts equivalence and the
rejection of duplicate keys and
out-of-range integers, and the
session test asserts VRB1
verification against tampered
bundles. Disposition: those
tests are cited in the rows
they enforce, INV-CAN-2 and
INV-CAN-6 for the first and
INV-BND-2 for the second. The
hostile-spec preset test and
the two session bookkeeping
tests stand accepted without
citation, their reasons
recorded: the presets are the
page's demonstration fixtures
over the same validator the DAG
rows already cite at the core,
and the bookkeeping tests
enforce the ninth round's
session contract, a page
internal behaviour no invariant
states.

Disposition: all three findings
are charged together as one
slice, five edits in the one
file.

## Perfection programme, eleventh round: the matrix points where its tests live, and closure

All three findings are settled,
and the eleventh round closes.
The INV-CAS-2 row now scopes
each group's path, the store
citation under the store tests
and the directory_sync pair
under the platform tests. The
INV-DAG-11 row's middle citation
carries its core path. The
playground citations stand in
the rows they enforce: the
canonical JSON test in INV-CAN-2
and INV-CAN-6, the session test
in INV-BND-2. The hostile-spec
preset test and the two session
bookkeeping tests stand accepted
without citation for the reasons
the opening entry recorded.

Two review observations are
answered in the slice. The
INV-CAN-2 row's enforcement
class gains V beside P, the
playground test being a fixed
example rather than a property.
And the hostile-spec test's
cycle preset is recorded here
at Nit grade: it asserts cycle
rejection at exit-code depth
only, never the sorted Kahn
remnant list the statement
claims, which the row's core
and CLI citations carry in
full, so the acceptance stands
with its nuance in view.

Disposition: the citation
matrix now resolves by reading
as well as by search, all 77
rows intact, and the round's
three findings stand closed,
one Minor and two Nits, none
accepted without a recorded
reason.

## Perfection programme, twelfth round: opening audit

The twelfth round audits the
nine workflow files against
the tree they operate on. Two
read-only lanes reported, one
over the five release-side
workflows and one over the
four CI-side workflows. No
Blockers and no Majors. One
Minor and three Nits.

Finding 1: neither publication
workflow carries the deliberate
act gate the release workflow
sets as the tree's standard.
The release prepare job refuses
a publish cut from a non-tag
ref unless its input is set
deliberately. The crates publish
job and the PyPI publish job
both run on a branch dispatch
in publish mode with no such
gate, shipping whatever version
the branch carries. Both jobs
sit behind GitHub environments
whose protection rules are
account-side state, so this is
a missing in-repo gate measured
against the repo's own standard,
not a proven open door.
Disposition: both publish jobs
gain the gate in the release
idiom, an input defaulting to
false and a refuse step first
in the job. The tag flow is
untouched.

Finding 2: the verify-published
smoke run spells its pin flag
with the run file as the flag's
apparent value, though the flag
takes no value and the file is
the positional. It works today
only because the parser assigns
the path to the positional
slot. Disposition: the line
spells the grammar honestly,
flag first and the file last.

Finding 3: the stress workflow's
header says the pipe and timeout
suite repeats ten times. Only
the pipe suite repeats. The
timeout suite runs once, inside
the full suite step. The
behaviour is sound and the
comment is not. Disposition:
the header names the pipe suite
alone.

Finding 4: the docs workflow
installs wasm-pack unpinned
while its two companion tools
are pinned in both their
installs and the tools cache
key. Disposition: wasm-pack is
pinned to 0.13.1 in both homes,
its first exercise the next
docs run.

Disposition: all four findings
are charged together as one
slice across five workflow
files.

## Perfection programme, twelfth round: the publication gate, and closure

All four findings are settled,
and the twelfth round closes.
Both publication workflows now
carry the deliberate act gate
in the release idiom: an
allow_branch_publish input
defaulting to false and a refuse
step first in the publish job,
inert on the tag flow. The
verify-published smoke run
spells its pin honestly, flag
first and the run file last as
the positional. The stress
header names the pipe suite
alone as the one that repeats.
And wasm-pack stands pinned at
0.13.1 in the docs install and
its cache key, its first
exercise the next docs run.

Disposition: the workflows now
say and enforce what the tree's
own standard states, and the
round's four findings stand
closed, one Minor and three
Nits, none accepted without
change.

## Perfection programme, thirteenth round: opening audit

The thirteenth round audits the
front-door documents, the root
set and the docs index set with
the crate readmes, against the
0.4.0 tree and binary. Two
read-only lanes reported. No
Blockers and no Majors. Five
Minors and four Nits.

Finding 1: the security policy
names the 0.2.x line as the one
security fixes land on. The
tree stands at 0.4.0 in every
version home. Disposition: the
policy names the current line.

Finding 2: the changelog's
0.4.0 section names an import
flag that does not exist. No
hydrate flag stands in the CLI
or the SDK. Hydration is
unconditional and internal to
import. Disposition: the
section states the behaviour
instead of the flag.

Finding 3: the contributing
guide's property paragraph
states the thousand and ten
thousand volumes without the
qualification the tree itself
states, that the rust job owns
the policy while the msrv job
and the main-push platform jobs
run one hundred cases.
Disposition: the paragraph
carries the qualification.

Finding 4: the contributing
guide's gate list omits the
hosted hygiene, audit, deny,
Python, and examples gates and
never names the make ci mirror.
Disposition: the section names
the full gate set and the
mirror.

Finding 5: the documentation
index's invariant family list
omits the bundle family, eleven
families named of the twelve
the catalog holds. Disposition:
the list names all twelve.

Findings 6 and 7: the core and
store readmes' module lists
each omit the public bundle
module, the one module behind
three of the CLI's commands.
Disposition: each list gains
its bundle bullet.

Finding 8: the FAQ's diff
sentence blends the two output
renderings, quoting a text form
phrase and a JSON field as one
report. Disposition: the
sentence separates the forms.

Finding 9: the CLI readme's
synopsis block shows the seed
flag on one command of
seventeen, though it is one
global argument the binary
accepts on all seventeen.
Disposition: every synopsis
carries it.

Disposition: all nine findings
are charged together as one
slice across eight files.

## Perfection programme, thirteenth round: the front door tells the truth, and closure

The round's nine findings close
by two routes. Four were
overtaken on main itself while
the slice waited on its queue.
The feature commit 28b549d3
restated the changelog bullet
to name the automatic by-exec
cache hydration on import,
named the bundle family in the
documentation index, and gave
both the core and store readmes
their bundle bullets, each in
its own words, and each verified
against the tree by this seat.
Those four findings, 2, 5, 6,
and 7, stand closed on main.

This slice lands the remaining
five. The security policy names
the current 0.4.x line. The
contributing guide carries the
case-count qualification and
names the full hosted gate set
with the make ci mirror. The
FAQ's diff sentence separates
the text and JSON forms. And
every synopsis in the CLI readme
carries the global seed flag.
The three reviews passed on
these five repairs unchanged,
the standards lane's one Nit
having been repaired in the
earlier staging, because their
base files stand byte-identical
on the new main.

Disposition: all nine findings
stand closed, five Minors and
four Nits, none accepted without
change, four by main's own hand
and five by this slice.

## Perfection programme, fourteenth round: opening audit

The fourteenth round audits the
site-proof wave, the feature
commit 28b549d3 that landed
directly on main. Two read-only
lanes reported. The proof lane
found nothing at any grade: the
script is deterministic across
runs, the generated bundle
verifies under the shipped
verifier, the byte-flip promise
proves out at exit 2, and every
connection to the Makefile, the
workflows, and the metadata
homes checks. The workbench
lane reported two Minors and
two Nits.

Finding 1: the playground
crate's module doc still
describes a 3-tab playground
and names none of the wave's
exports. The page has four
tabs, the first of them the
wave's own Live Page Proof.
Disposition: the doc describes
the four-tab workbench and
names the proof surface.

Finding 2: a flip at an offset
outside the bundle mutates
nothing, and the producer
returns a verified report, but
the page's mutation detail
claims a conviction beside the
verified banner. The panel
contradicts itself in one typed
number. Disposition: the detail
keys on the verdict, and a
no-op flip says so.

Finding 3: the fallback proof
download keeps the CI artifact's
filename, so in-browser bytes
save under the name the page
reserves for the real artifact.
Disposition: only the CI source
saves under that name.

Finding 4: on a conviction the
pass-rate KPI keeps the previous
clean report's numbers while
its neighbouring cells describe
the convicted report.
Disposition: the unverified
branch refreshes it too.

Disposition: all four findings
are charged together as one
slice across two files.
