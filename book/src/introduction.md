<h1 class="sr-only">verirun</h1>

<p class="hero-lockup">
  <img class="theme-light-only" src="docs/media/verirun-lockup-light.svg" alt="verirun" height="58">
  <img class="theme-dark-only" src="docs/media/verirun-lockup-dark.svg" alt="verirun" height="58">
</p>

<p class="hero-lead">
  Hermetic task-DAG runner, crash-safe SHA-256 content-addressed store, and RFC 8785 (JCS) Merkle manifest verifier written in Rust, paired with a zero-dependency Python 3.10+ SDK (<code>verirun.PipelineBuilder</code>).
</p>

<p class="hero-actions">
  <a class="cta-btn cta-primary" href="./playground/index.html">Launch Full Proof Workbench</a>
  <a class="cta-btn" href="./quickstart.md">30-Second Quickstart</a>
  <a class="cta-btn" href="https://github.com/david-engelmann/verirun" target="_blank" rel="noopener">View on GitHub</a>
</p>

<div id="introProofCard" class="live-proof-card" role="region" aria-label="Live self-verifying proof bundle check">
  <div class="lp-top">
    <div class="lp-status">
      <span class="lp-dot" aria-hidden="true"></span>
      <div>
        <strong id="lpTitle">Checking this site's own proof bundle in WASM...</strong>
        <div id="lpSub" class="lp-sub">Fetching <code>./playground/site-proof.vrb</code> and verifying every SHA-256 hash locally in your browser. Zero upload.</div>
      </div>
    </div>
    <div class="lp-actions">
      <button id="lpFlipBtn" class="lp-btn lp-btn-danger" type="button" disabled>Flip 1 Byte</button>
      <button id="lpRestoreBtn" class="lp-btn lp-btn-ok" type="button" disabled>Restore</button>
      <a class="lp-btn" href="./playground/index.html">Inspect Full Proof -&gt;</a>
    </div>
  </div>
  <div class="lp-digests">
    <span>manifest: <code id="lpManifest">-</code></span>
    <span>merkle_root: <code id="lpRoot">-</code></span>
  </div>
</div>

<script type="module">
  const titleEl = document.getElementById("lpTitle");
  const subEl = document.getElementById("lpSub");
  const manifestEl = document.getElementById("lpManifest");
  const rootEl = document.getElementById("lpRoot");
  const cardEl = document.getElementById("introProofCard");
  const flipBtn = document.getElementById("lpFlipBtn");
  const restoreBtn = document.getElementById("lpRestoreBtn");

  if (cardEl && flipBtn && restoreBtn) {
    try {
      const wasmMod = await import("./playground/pkg/verirun_playground.js");
      await wasmMod.default("./playground/pkg/verirun_playground_bg.wasm");
      const resp = await fetch("./playground/site-proof.vrb", { cache: "no-store" });
      if (!resp.ok) throw new Error(`HTTP ${resp.status} fetching site-proof.vrb`);
      const bytes = new Uint8Array(await resp.arrayBuffer());

      const render = (tamper) => {
        const raw = tamper
          ? wasmMod.tamper_vrb1_bundle(bytes, "flip_artifact", -1)
          : wasmMod.inspect_vrb1_bundle(bytes);
        const r = JSON.parse(raw);
        cardEl.classList.toggle("ok", !!r.verified);
        cardEl.classList.toggle("err", !r.verified);
        if (r.verified) {
          titleEl.textContent = "THIS SITE'S PROOF: VERIFIED IN BROWSER · EXIT 0";
          subEl.textContent = `Real CI/CLI site-proof.vrb (${r.wire_bytes} B, ${r.blob_count} blobs, ${r.tasks.length} tasks). Every SHA-256 hash matches locally.`;
        } else {
          titleEl.textContent = `CONVICTED · EXIT 2 · ${r.kind}`;
          const oldHex = r.original_byte !== null ? "0x" + Number(r.original_byte).toString(16).toUpperCase().padStart(2, "0") : "?";
          const newHex = r.mutated_byte !== null ? "0x" + Number(r.mutated_byte).toString(16).toUpperCase().padStart(2, "0") : "?";
          subEl.textContent = `Flipped 1 byte at offset ${r.mutated_offset} (${oldHex} -> ${newHex}). Rust/WASM verifier failed closed.`;
        }
        manifestEl.textContent = r.manifest ? r.manifest.slice(0, 20) + "..." : "-";
        rootEl.textContent = r.merkle_root ? r.merkle_root.slice(0, 20) + "..." : "(invalid)";
      };

      flipBtn.disabled = false;
      restoreBtn.disabled = false;
      flipBtn.addEventListener("click", () => render(true));
      restoreBtn.addEventListener("click", () => render(false));
      render(false);
    } catch (err) {
      cardEl.classList.add("err");
      titleEl.textContent = "Live proof check unavailable";
      subEl.textContent = String(err);
    }
  }
</script>

<p>
  <img src="docs/media/money-shot.gif" alt="verirun hermetic task execution, verified by-exec cache hit, manifest diff, and exit-2 single-byte tamper conviction" width="860">
</p>

## Execution & Crash-Safe Store Pipeline

<p>
  <img class="theme-light-only" src="docs/media/execution-cas-pipeline-light.svg" alt="How verirun validates JSON task graphs upfront, resolves verified by-exec cache hits, runs hermetic sandboxes on misses, and commits blobs via the 4-step atomic CAS protocol" width="880">
  <img class="theme-dark-only" src="docs/media/execution-cas-pipeline-dark.svg" alt="How verirun validates JSON task graphs upfront, resolves verified by-exec cache hits, runs hermetic sandboxes on misses, and commits blobs via the 4-step atomic CAS protocol" width="880">
</p>

- **Upfront validation before side effects (`exit 3`).** Strict JSON parsing, IEEE-754 safe-integer checks (`<= 2^53 - 1`), Kahn cycle detection, case-folded path collision checks, and reserved `env` key checks complete before touching `--cas` or `--work` (`INV-LAT-4`).
- **Verified `by-exec` cache vs hermetic sandbox.** Cache hits verify every referenced blob and recorded byte length (`status: "cached"`, `INV-RUN-7`); misses execute in a scrubbed environment (`LC_ALL=C`, `TZ=UTC`, `SOURCE_DATE_EPOCH=0`, and a sandbox `TMPDIR`; `INV-RUN-1`, `INV-RUN-2`) inside a Unix `ProcessGroup` or Windows `JobObject` (`INV-RUN-4`) with handle-relative no-follow output collection (`INV-SBX-3`).
- **4-step atomic CAS commit.** Blobs stream in `64 KiB` chunks into `<cas>/tmp/`, `sync_all`, become read-only (`0o444`), atomically rename to `objects/<xx>/<digest>`, and sync the shard directory (`INV-CAS-1..9`).

## Domain-Separated Merkle Tamper Conviction

<p>
  <img class="theme-light-only" src="docs/media/merkle-domain-tree-light.svg" alt="Domain-separated SHA-256 framing tree in verirun-core from raw blob streams up to the canonical RFC 8785 manifest and exit-2 tamper conviction" width="880">
  <img class="theme-dark-only" src="docs/media/merkle-domain-tree-dark.svg" alt="Domain-separated SHA-256 framing tree in verirun-core from raw blob streams up to the canonical RFC 8785 manifest and exit-2 tamper conviction" width="880">
</p>

Every hash prefixes its exact `verirun/v1/{blob,input,env,exec,artifact,task,node,empty}` tag plus `0x00`. `verirun verify` checks the manifest digest, canonical RFC 8785 encoding, Merkle root, and every referenced blob and byte count, convicting single-byte corruption with exit code `2` (`INV-MAN-3..6`).

## Chapters in This Book

- **[Why verirun](docs/WHY.md):** The problem, mechanism, and measured two-store repeat-digest results.
- **[Interactive Live Proof & WASM Workbench](./playground.md):** Verify this site's own `site-proof.vrb` bundle in your browser, flip single bytes in a clickable hex inspector, preview `explain` cache plans on a virtual DAG, inspect `.vrb` files offline, and test strict RFC 8785 canonicalization.
- **[Quickstart](./quickstart.md):** Install `verirun` and run your first Python `PipelineBuilder` or CLI graph.
- **[Step-by-Step Tutorial](docs/TUTORIAL.md):** Cold execution, warm `by-exec` cache rerun, `verify`, `show`, `diff`, `pin`, and `gc`.
- **[CLI and Python SDK](./cli-and-python.md):** Command flags (`explain`, `graph`, `attest`, `run --events`, `.vrb` bundles), `--json` output schemas, four-code exit contract (`0`, `1`, `2`, `3`), and Python API types.
- **[Architecture](docs/ARCHITECTURE.md) & [Invariants](docs/INVARIANTS.md):** Normative byte framing, store state machine, and 1-to-1 invariant test matrix.
- **[Performance Baselines](docs/PERFORMANCE.md):** Throughput benchmarks with runner and commit provenance.
- **[Comparison](docs/COMPARISON.md) & [FAQ](docs/FAQ.md):** Choosing between `verirun`, `make`, `Bazel`/`Nix`, containers, and custom eval scripts.
