# Interactive WASM Canonicalization & Merkle Playground

Run `verirun-core`'s strict RFC 8785 (JCS) canonicalizer, Pattern S SHA-256 domain framing, Merkle commitment builder, and `"VRB1"` single-byte tamper conviction directly inside your browser via WebAssembly compiled from Rust.

<p>
  <a href="./playground/index.html" target="_blank" rel="noopener">Open full-screen playground</a>
</p>

<iframe
  src="./playground/index.html"
  title="verirun WASM Canonicalization and Merkle Playground"
  style="width: 100%; height: 780px; border: 1px solid #30363d; border-radius: 8px; background: #0d1117;">
</iframe>

## Building Locally

```sh
wasm-pack build playground --target web --out-dir pkg --no-opt
bash book/sync-docs.sh
mdbook serve book
```
