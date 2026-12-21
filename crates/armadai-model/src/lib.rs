//! Canonical ArmadAI project model. Pure: depends on no other workspace crate.

pub mod agent_templates;
pub mod check;
pub mod delegation;
pub mod diag;
pub mod docs;
pub mod dot;
pub mod graph;
pub mod load;
pub mod mermaid;
pub mod pack;
pub mod pack_vars;
pub mod schema;
pub mod slots;
pub mod templates;
pub mod types;
pub mod write;
pub mod yaml;
pub use check::{
    DOCS_DIR_RULE, JOURNAL_DIR_RULE, MAX_LOT, check, docs_exclude_problem, entry_steps, has_errors,
    is_valid_docs_dir, is_valid_id, is_valid_journal_dir, is_valid_lot, load_checked, validate,
};
pub use delegation::{TeamAgent, TeamEdge, TeamGraph, allowed_targets, team_graph};
pub use diag::{Diagnostic, Severity, locate, locate_key};
pub use docs::{DOC_STATES, DOC_TYPES, check_doc};
pub use dot::{flow_graph_to_dot, flow_to_dot, team_to_dot};
pub use graph::{EdgeKind, FlowGraph, GraphEdge, GraphNode, flow_graph};
pub use load::*;
pub use mermaid::{flow_graph_to_mermaid, flow_to_mermaid, team_to_mermaid};
pub use schema::schemas;
pub use slots::{agent_skills, filled_by, slot_fills};
pub use templates::{FLOW_TEMPLATES, FlowTemplate, TemplateError, flow_from_template};
pub use types::*;
pub use write::*;

/// The only accepted `schema_version`.
pub const SCHEMA_VERSION: u32 = 1;
/// Supported link targets (single list; checked against `LinkTarget` in the binary).
pub const TARGETS: [&str; 4] = ["claude", "codex", "copilot", "opencode"];
