//! The `graph` command: validates a run file and renders its deterministic
//! dependency DAG as Mermaid (`flowchart LR`) or Graphviz DOT (`digraph`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::str::FromStr;

use crate::CliError;

/// Output graph notation for [`render_graph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphFormat {
    /// Mermaid flowchart (`flowchart LR`).
    Mermaid,
    /// Graphviz DOT (`digraph verirun`).
    Dot,
}

impl GraphFormat {
    /// Canonical lowercase format name (`"mermaid"` or `"dot"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mermaid => "mermaid",
            Self::Dot => "dot",
        }
    }
}

impl FromStr for GraphFormat {
    type Err = CliError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        if raw.eq_ignore_ascii_case("mermaid") {
            Ok(Self::Mermaid)
        } else if raw.eq_ignore_ascii_case("dot") {
            Ok(Self::Dot)
        } else {
            Err(CliError::Argument {
                detail: format!("unsupported graph format {raw:?} (expected mermaid or dot)"),
            })
        }
    }
}

/// One directed dependency edge between two tasks in the validated DAG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphEdge {
    /// Upstream dependency task id.
    pub from: String,
    /// Downstream dependent task id.
    pub to: String,
    /// Shared normalized artifact paths produced by `from` and consumed by `to`.
    pub artifacts: Vec<String>,
}

/// Result returned by [`render_graph`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphOutcome {
    /// Target format (`Mermaid` or `Dot`).
    pub format: GraphFormat,
    /// Deterministic topological task order.
    pub order: Vec<String>,
    /// Sorted directed dependency edges.
    pub edges: Vec<GraphEdge>,
    /// Rendered Mermaid or DOT source text.
    pub graph: String,
}

/// Parses and validates `spec_path` without opening any CAS store and renders
/// its dependency DAG in `format`.
///
/// # Errors
///
/// Returns [`CliError::SpecIo`], [`CliError::Parse`], or [`CliError::Dag`] when
/// `spec_path` cannot be read, parsed, or validated (exit `3`).
///
/// # Panics
///
/// Never panics in the implementation.
pub fn render_graph(spec_path: &Path, format: GraphFormat) -> Result<GraphOutcome, CliError> {
    let dag = crate::spec_io::load_run_spec(spec_path)?;
    let order = dag.order.clone();
    let mut node_index: BTreeMap<&str, usize> = BTreeMap::new();
    for (idx, task_id) in order.iter().enumerate() {
        node_index.insert(task_id.as_str(), idx);
    }

    let mut edges: Vec<GraphEdge> = Vec::new();
    for to in &order {
        let to_inputs = &dag.inputs[to];
        let mut sorted_deps = dag.dependencies[to].clone();
        sorted_deps.sort();
        for from in sorted_deps {
            let artifacts: Vec<String> = dag.outputs[&from]
                .iter()
                .filter(|out| to_inputs.contains(out))
                .map(ToString::to_string)
                .collect();
            edges.push(GraphEdge {
                from,
                to: to.clone(),
                artifacts,
            });
        }
    }

    let mut graph = String::new();
    match format {
        GraphFormat::Mermaid => {
            graph.push_str("flowchart LR\n");
            for (idx, task_id) in order.iter().enumerate() {
                let escaped = escape_label(task_id);
                let _ = writeln!(graph, "    t{idx}[\"{escaped}\"]");
            }
            for edge in &edges {
                let from_idx = node_index[edge.from.as_str()];
                let to_idx = node_index[edge.to.as_str()];
                if edge.artifacts.is_empty() {
                    let _ = writeln!(graph, "    t{from_idx} --> t{to_idx}");
                } else {
                    let label = escape_label(&edge.artifacts.join(", "));
                    let _ = writeln!(graph, "    t{from_idx} -->|\"{label}\"| t{to_idx}");
                }
            }
        }
        GraphFormat::Dot => {
            graph.push_str("digraph verirun {\n");
            graph.push_str("  rankdir=LR;\n");
            for task_id in &order {
                let escaped = escape_label(task_id);
                let _ = writeln!(graph, "  \"{escaped}\" [shape=box];");
            }
            for edge in &edges {
                let from = escape_label(&edge.from);
                let to = escape_label(&edge.to);
                if edge.artifacts.is_empty() {
                    let _ = writeln!(graph, "  \"{from}\" -> \"{to}\";");
                } else {
                    let label = escape_label(&edge.artifacts.join(", "));
                    let _ = writeln!(graph, "  \"{from}\" -> \"{to}\" [label=\"{label}\"];");
                }
            }
            graph.push_str("}\n");
        }
    }

    Ok(GraphOutcome {
        format,
        order,
        edges,
        graph,
    })
}

fn escape_label(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}
