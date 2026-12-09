//! verirun-core: the deterministic core of verirun.
//!
//! This crate is strictly standard-library only (DECISIONS.md Q5). It does
//! no filesystem, process, network, clock, or randomness access. Every
//! behaviour that can influence a digest lives here as pure computation
//! over bytes and values handed to it by adapter crates.
//!
//! Module map (docs/ARCHITECTURE.md section 2.1):
//!
//! - [`value`]: the JSON value model canonicalization operates on.
//! - [`parse`]: the strict JSON parser. Duplicate keys, malformed
//!   numbers, lone surrogates, and nesting past the depth limit are all
//!   rejected with byte offsets.
//! - [`canonical`]: the RFC 8785 (JCS) canonical encoder, including the
//!   ECMAScript number layout over the value-based safe-integer domain.
//! - [`digest`]: digest framing, domain separation, the
//!   [`digest::StreamingHasher`] and [`digest::HasherFactory`] seam, and
//!   the execution tuple encoding.
//! - [`cas`]: content-addressed store contracts. Path derivation and
//!   temporary file naming as pure functions, plus the put phase model.
//! - [`dag`]: task specifications, graph validation in the fixed order
//!   of section 7.1, and Kahn ordering.
//! - [`paths`]: sandbox relative path validation (section 8.4).
//! - [`manifest`]: task records, manifests, and the Merkle construction
//!   of section 9.
//! - [`error`]: all core error types, each carrying diagnostic context.
//!
//! # Example
//!
//! ```
//! use verirun_core::{canonical, dag, parse};
//!
//! // Keys in any order encode to identical RFC 8785 (JCS) canonical bytes.
//! let first = parse::parse(br#"{"b":[true,null],"a":1}"#).unwrap();
//! let second = parse::parse(br#"{"a":1,"b":[true,null]}"#).unwrap();
//! let encoded = canonical::to_vec(&first).unwrap();
//! assert_eq!(encoded, canonical::to_vec(&second).unwrap());
//! assert_eq!(encoded, br#"{"a":1,"b":[true,null]}"#);
//!
//! // Validate a two-stage task DAG upfront before any I/O or subprocess work.
//! let spec = parse::parse(br#"{
//!   "tasks": [
//!     {"task_id": "shout", "executable": "tr", "args": ["a-z", "A-Z"], "env": {}, "inputs": ["raw.txt"], "outputs": ["loud.txt"], "depends_on": ["greet"], "timeout_ms": 5000},
//!     {"task_id": "greet", "executable": "printf", "args": ["hi"], "env": {}, "inputs": [], "outputs": ["raw.txt"], "depends_on": [], "timeout_ms": 5000}
//!   ]
//! }"#).unwrap();
//! let validated = dag::validate_run_spec(&spec).unwrap();
//! assert_eq!(validated.order, vec!["greet", "shout"]);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod bundle;
pub mod canonical;
pub mod cas;
pub mod dag;
pub mod digest;
pub mod error;
pub mod manifest;
pub mod parse;
pub mod paths;
pub mod value;
