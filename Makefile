SIM_SEED ?= 20261112
PROPTEST_CASES ?= 1000

.PHONY: ci fmt lint fuzz-check playground site-proof test doc bench deny audit hygiene python-test examples book clean

# make ci mirrors the hosted checks at the pull-request property
# volume (PROPTEST_CASES ?= 1000 above). Hosted main runs 10,000
# cases on the rust job and 100 on the windows, windows-arm64,
# macos, and msrv jobs. The
# divergence is deliberate, a local resource bound, and stands
# accepted on the record as item W6 of the second audit.
ci: hygiene fmt lint deny audit fuzz-check playground test doc bench python-test examples site-proof

hygiene:
	@for f in Cargo.toml Cargo.lock deny.toml CITATION.cff CODE_OF_CONDUCT.md Makefile .editorconfig install.sh install.ps1 README.md AGENTS.md CONTRIBUTING.md CHANGELOG.md SECURITY.md DECISIONS.md docs/ARCHITECTURE.md docs/INVARIANTS.md docs/FAQ.md docs/COMPARISON.md docs/WHY.md book/book.toml book/sync-docs.sh scripts/build_site_proof.py examples/README.md examples/reproducible_eval_pipeline.py examples/model_regression_gate.py examples/ml_eval_provenance.py examples/run_and_verify.sh examples/repeat_digest.sh fuzz/Cargo.toml fuzz/Cargo.lock crates/verirun-core/README.md crates/verirun-platform/README.md crates/verirun-store/README.md crates/verirun-cli/README.md rust-toolchain.toml .github/workflows/ci.yml .github/pull_request_template.md .github/ISSUE_TEMPLATE/bug_report.md .github/ISSUE_TEMPLATE/feature_request.md .github/ISSUE_TEMPLATE/config.yml; do \
		test -f "$$f" || { echo "missing required file: $$f"; exit 1; }; \
	done
	@python3 -c "import pathlib, sys; bad = [str(p) for p in pathlib.Path('.').rglob('*.md') if '.git' not in p.parts and (chr(0x2014) in p.read_text(encoding='utf-8') or chr(0x2013) in p.read_text(encoding='utf-8'))]; print('em dash or en dash found in:', bad) if bad else None; sys.exit(1 if bad else 0)"
	grep -E '^channel = "[0-9]+\.[0-9]+\.[0-9]+"' rust-toolchain.toml
	test "$$(grep -c '^channel' rust-toolchain.toml)" = "1"
	@python3 -c "import pathlib, re, sys, tomllib; e = tomllib.loads(pathlib.Path('pyproject.toml').read_text(encoding='utf-8'))['project']['version']; m = re.search(r'^__version__ = \"([^\"]+)\"', pathlib.Path('python/verirun/__init__.py').read_text(encoding='utf-8'), re.M); sys.exit('SDK __version__ does not match pyproject.toml') if not m or m.group(1) != e else None"
	@python3 -c "import pathlib, re, sys, tomllib; e = tomllib.loads(pathlib.Path('pyproject.toml').read_text(encoding='utf-8'))['project']['version']; m = re.search(r'^version: (\S+)$$', pathlib.Path('CITATION.cff').read_text(encoding='utf-8'), re.M); sys.exit('CITATION.cff version does not match pyproject.toml') if not m or m.group(1) != e else None"
	@python3 -c "import pathlib, sys, tomllib; e = tomllib.loads(pathlib.Path('pyproject.toml').read_text(encoding='utf-8'))['project']['version']; ms = ['crates/verirun-platform/Cargo.toml', 'crates/verirun-core/Cargo.toml', 'crates/verirun-store/Cargo.toml', 'crates/verirun-cli/Cargo.toml']; ds = [tomllib.loads(pathlib.Path(x).read_text(encoding='utf-8')) for x in ms]; ws = tomllib.loads(pathlib.Path('Cargo.toml').read_text(encoding='utf-8')).get('workspace', {}).get('dependencies', {}); wsv = {kk: vv for k, s in ws.items() for kk, vv in [(s.get('package', k) if isinstance(s, dict) else k, s if isinstance(s, str) else s.get('version') if isinstance(s, dict) else None)]}; pairs = [(ee, vv) for d in ds for t in [d.get(n, {}) for n in ('dependencies', 'dev-dependencies', 'build-dependencies')] + [x.get(n, {}) for x in d.get('target', {}).values() for n in ('dependencies', 'dev-dependencies', 'build-dependencies')] for k, s in t.items() for ee, vv in [(s.get('package', k) if isinstance(s, dict) else k, s if isinstance(s, str) else s.get('version') if isinstance(s, dict) and 'version' in s else wsv.get(s.get('package', k)) if isinstance(s, dict) and s.get('workspace') is True else None)]]; ok = all(d['package']['version'] == e for d in ds) and all(vv == e for ee, vv in pairs if ee.startswith('verirun-')) and all(vv == e for ee, vv in wsv.items() if ee.startswith('verirun-')); print(f'hygiene ok, version parity at {e}') if ok else sys.exit('crate version parity check failed')"
	@python3 -c "import pathlib, re, sys, tomllib; e = tomllib.loads(pathlib.Path('pyproject.toml').read_text(encoding='utf-8'))['project']['version']; homes = [('crates/verirun-cli/README.md', r'--version v([0-9][^\s]*)'), ('install.ps1', r'-Version v([0-9][^\s]*)'), ('.github/workflows/verify-published.yml', r'default: \"([0-9.]+)\"'), ('.github/workflows/verify-published.yml', r\"\\|\\| '([0-9.]+)'\"), ('docs/ARCHITECTURE.md', r'current through version ([0-9]+\.[0-9]+\.[0-9]+)(?![0-9]|\.[0-9])'), ('docs/INVARIANTS.md', r'Current through version ([0-9]+\.[0-9]+\.[0-9]+)(?![0-9]|\.[0-9])')]; found = [(f, m) for f, s in homes for m in re.findall(s, pathlib.Path(f).read_text(encoding='utf-8'))]; missing = [f for f, s in homes if not re.findall(s, pathlib.Path(f).read_text(encoding='utf-8'))]; bad = [(f, m) for f, m in found if m != e]; sys.exit(f'version literal mismatch: {bad} missing: {missing}') if bad or missing else print(f'version literals ok at {e}')"
	@python3 -c "import pathlib, re, sys; ch = re.search(r'^channel = \"([^\"]+)\"', pathlib.Path('rust-toolchain.toml').read_text(encoding='utf-8'), re.M).group(1); exps = [('.github/workflows/pypi.yml', [(r'rust-toolchain: \"?([0-9][^\"\s]*)\"?', 2)]), ('.github/workflows/verify-published.yml', [(r'RUSTUP_TOOLCHAIN: \"?([0-9][^\"\s]*)\"?', 2), (r'rustup toolchain install \"?([0-9][^\"\s]*)', 2)])]; res = [(f, re.findall(s, pathlib.Path(f).read_text(encoding='utf-8')), n) for f, ss in exps for s, n in ss]; bad = [(f, v) for f, vs, n in res for v in vs if v != ch]; counts = [(f, len(vs), n) for f, vs, n in res if len(vs) != n]; sys.exit(f'toolchain literal mismatch: {bad} counts: {counts}') if bad or counts else print(f'toolchain literals ok at {ch}')"

audit:
	cargo audit

fmt:
	cargo fmt --all -- --check
	cargo fmt --manifest-path fuzz/Cargo.toml --all -- --check
	cargo fmt --manifest-path playground/Cargo.toml --all -- --check

lint:
	cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

fuzz-check:
	CARGO_TARGET_DIR=$(CURDIR)/target cargo check --manifest-path fuzz/Cargo.toml --locked --bins

playground:
	cargo fmt --manifest-path playground/Cargo.toml --all -- --check
	cargo clippy --manifest-path playground/Cargo.toml --all-targets --locked -- -D warnings
	cargo test --manifest-path playground/Cargo.toml --locked

site-proof:
	cargo build --locked -p verirun-cli --bin verirun
	python3 scripts/build_site_proof.py --out-dir book/src/playground

test:
	SIM_SEED=$(SIM_SEED) PROPTEST_CASES=$(PROPTEST_CASES) cargo test --workspace --all-features --locked --no-fail-fast

doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked

bench:
	cargo bench --workspace --locked -- --test

deny:
	cargo deny check

python-test:
	cargo build --locked -p verirun-cli --bin verirun
	python3 -m unittest discover -s python/tests -v

examples:
	cargo run --locked -p verirun-core --example canonical_and_digests
	cargo run --locked -p verirun-store --example store_roundtrip
	cargo build --locked -p verirun-cli --bin verirun
	python3 examples/reproducible_eval_pipeline.py
	python3 examples/model_regression_gate.py
	python3 examples/ml_eval_provenance.py
	sh examples/run_and_verify.sh
	sh examples/repeat_digest.sh

book: site-proof
	wasm-pack build playground --target web --out-dir pkg --no-opt --locked
	bash book/sync-docs.sh
	mdbook build book
	rm -rf book/src/docs

clean:
	cargo clean
	rm -rf book/build book/src/docs book/src/playground/pkg book/src/playground/site-proof.vrb book/src/playground/site-proof.dsse.json book/src/playground/site-proof.meta.json playground/pkg
