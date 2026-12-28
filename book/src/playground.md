# Interactive Live Proof & WASM Workbench

Drive `verirun-core` directly in your browser via WebAssembly compiled from Rust (zero upload, `#![forbid(unsafe_code)]`):

1. **Live Page Proof (`site-proof.vrb`)**: automatically fetches and cryptographically verifies this site's own `.vrb` proof bundle (generated from two independent cold `verirun` CLI runs at `jobs=1` and `jobs=4`). Inspect its verified evaluation numbers, Merkle tree, canonical RFC 8785 manifest, and SLSA Provenance v1.0 DSSE envelope, then flip *any* single byte to watch the status banner and Merkle conviction path turn red (`exit 2`).
2. **DAG, `by-exec` Cache & `diff`**: run a 3-task evaluation DAG across host profiles (proving `--jobs`, cwd, and `TMPDIR` invariance), hit cached task records, diff runs with `--ignore-cache-status`, and inspect upfront exit-`3` spec refusals.
3. **Offline `.vrb` File Verifier**: drag-and-drop any `.vrb` exported by `verirun export` for zero-upload client-side verification, artifact preview, and one-click tamper testing.
4. **Strict RFC 8785 (JCS) Verifier**: compare side-by-side canonical outputs, Pattern S SHA-256 digests, and strict JSON rejections.

<p>
  <a href="./playground/index.html" target="_blank" rel="noopener">Open full-screen live proof &amp; verifier</a>
</p>

<iframe
  src="./playground/index.html"
  title="verirun Live Proof and Interactive Rust/WASM Verifier"
  style="width: 100%; height: 980px; border: 1px solid #263145; border-radius: 10px; background: #080c12;">
</iframe>

## Building Locally

```sh
make site-proof
wasm-pack build playground --target web --out-dir pkg --no-opt --locked
bash book/sync-docs.sh
mdbook build book
```
