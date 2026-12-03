#!/bin/sh
# Two cold runs of the same two-task graph in separate stores.
# Prints both manifest digests, confirms they match, then verifies
# each store and diffs the two manifests.

set -eu

SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
REPO_ROOT=$(CDPATH='' cd -- "$SCRIPT_DIR/.." && pwd)

resolve_verirun() {
  if [ -n "${VERIRUN_BIN:-}" ]; then
    [ -x "$VERIRUN_BIN" ] || {
      printf 'error: VERIRUN_BIN is not executable: %s\n' "$VERIRUN_BIN" >&2
      exit 1
    }
    printf '%s\n' "$VERIRUN_BIN"
    return 0
  fi
  if [ -x "$REPO_ROOT/target/release/verirun" ] && [ -x "$REPO_ROOT/target/debug/verirun" ]; then
    if [ "$REPO_ROOT/target/release/verirun" -nt "$REPO_ROOT/target/debug/verirun" ]; then
      printf '%s\n' "$REPO_ROOT/target/release/verirun"
    else
      printf '%s\n' "$REPO_ROOT/target/debug/verirun"
    fi
    return 0
  fi
  if [ -x "$REPO_ROOT/target/release/verirun" ]; then
    printf '%s\n' "$REPO_ROOT/target/release/verirun"
    return 0
  fi
  if [ -x "$REPO_ROOT/target/debug/verirun" ]; then
    printf '%s\n' "$REPO_ROOT/target/debug/verirun"
    return 0
  fi
  if command -v verirun >/dev/null 2>&1; then
    command -v verirun
    return 0
  fi
  printf 'error: verirun binary not found; run "cargo build --locked -p verirun-cli --bin verirun" first\n' >&2
  exit 1
}

VERIRUN=$(resolve_verirun)

TMP_ROOT=""
cleanup() {
  if [ -n "$TMP_ROOT" ] && [ -d "$TMP_ROOT" ]; then
    rm -rf "$TMP_ROOT"
  fi
}
trap cleanup EXIT INT TERM HUP
TMP_ROOT=$(mktemp -d "${TMPDIR:-/tmp}/verirun-repeat-digest.XXXXXX")

INPUT_FILE="$TMP_ROOT/records.txt"
SPEC_FILE="$TMP_ROOT/pipeline.json"

cat <<'ENDINPUT' >"$INPUT_FILE"
alpha
beta
gamma
ENDINPUT

cat <<'JSON' >"$SPEC_FILE"
{
  "tasks": [
    {
      "task_id": "normalize",
      "executable": "sh",
      "args": ["-c", "tr a-z A-Z < inputs/records.txt > outputs/upper.txt"],
      "env": {},
      "inputs": ["records.txt"],
      "outputs": ["upper.txt"],
      "depends_on": []
    },
    {
      "task_id": "line_count",
      "executable": "sh",
      "args": ["-c", "awk 'END { print NR }' inputs/upper.txt > outputs/lines.txt"],
      "env": {},
      "inputs": ["upper.txt"],
      "outputs": ["lines.txt"],
      "depends_on": ["normalize"]
    }
  ]
}
JSON

parse_manifest() {
  _json=$1
  _m=$(printf '%s\n' "$_json" | sed -n 's/.*"manifest":"\([0-9a-f]\{64\}\)".*/\1/p')
  [ "${#_m}" -eq 64 ] || {
    printf 'error: failed to parse 64-hex manifest digest from run JSON\n' >&2
    exit 1
  }
  printf '%s\n' "$_m"
}

# Run A, then an identical run B in a second store.
# stderr (the seed line) is kept out of the captured lines.
RUN_A=$("$VERIRUN" run "$SPEC_FILE" \
  --cas "$TMP_ROOT/cas-a" \
  --work "$TMP_ROOT/work-a" \
  --input "records.txt=$INPUT_FILE" \
  --json 2>/dev/null)
MANIFEST_A=$(parse_manifest "$RUN_A")
printf '[1/4] run A manifest:      %s\n' "$MANIFEST_A"

RUN_B=$("$VERIRUN" run "$SPEC_FILE" \
  --cas "$TMP_ROOT/cas-b" \
  --work "$TMP_ROOT/work-b" \
  --input "records.txt=$INPUT_FILE" \
  --json 2>/dev/null)
MANIFEST_B=$(parse_manifest "$RUN_B")
printf '[2/4] run B manifest:      %s\n' "$MANIFEST_B"

if [ "$MANIFEST_A" = "$MANIFEST_B" ]; then
  printf '[3/4] manifests match:     yes\n'
else
  printf '[3/4] manifests match:     no\n' >&2
  exit 1
fi

VERIFY_A=$("$VERIRUN" verify "$MANIFEST_A" --cas "$TMP_ROOT/cas-a" --json 2>/dev/null)
VERIFY_B=$("$VERIRUN" verify "$MANIFEST_B" --cas "$TMP_ROOT/cas-b" --json 2>/dev/null)
case "$VERIFY_A$VERIFY_B" in
  *'"verified":true'*'"verified":true'*)
    printf '[4/4] verify A and B:      verified=true, verified=true\n'
    ;;
  *)
    printf 'error: expected verified=true from both stores\n' >&2
    exit 1
    ;;
esac

# The two stores hold the same manifest bytes. diff should be silent at exit 0.
# Use store A, which already contains that manifest.
DIFF_JSON=$("$VERIRUN" diff "$MANIFEST_A" "$MANIFEST_B" --cas "$TMP_ROOT/cas-a" --json 2>/dev/null) || {
  printf 'error: diff exited nonzero: %s\n' "$DIFF_JSON" >&2
  exit 1
}
printf '      diff A vs B:         %s\n' "$DIFF_JSON"
