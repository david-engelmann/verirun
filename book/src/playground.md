# Interactive Rust/WASM Workbench

Drive `verirun-core` directly in your browser via WebAssembly compiled from Rust:

1. **DAG, `by-exec` Cache & `diff`**: run a 3-task evaluation DAG across host profiles (proving `--jobs`, cwd, and `TMPDIR` invariance), hit cached task records, diff runs with `--ignore-cache-status`, and inspect upfront exit-`3` spec refusals.
2. **`"VRB1"` Wire Lab & Offline `.vrb` Drop Verifier**: inspect the 56-byte binary header, download a real `.vrb` bundle, trigger 5 tamper classes convicted at exit `2`, or drag-and-drop any `.vrb` exported by `verirun export` for zero-upload client-side verification.
3. **Strict RFC 8785 (JCS) Verifier**: compare side-by-side canonical outputs, Pattern S SHA-256 digests, and strict JSON rejections.

<p>
  <a href="./playground/index.html" target="_blank" rel="noopener">Open full-screen playground</a>
</p>

<iframe
  src="./playground/index.html"
  title="verirun Interactive Rust/WASM Workbench"
  style="width: 100%; height: 920px; border: 1px solid #30363d; border-radius: 8px; background: #0d1117;">
</iframe>

## Building Locally

```sh
wasm-pack build playground --target web --out-dir pkg --no-opt --locked
bash book/sync-docs.sh
mdbook serve book
```
