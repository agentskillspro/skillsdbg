//! The skillsdbg engine: what an agent sees when an Agent Skill runs.
//!
//! ```
//! use skillsdbg_core::{parse, render::{render, Invocation}};
//! use std::path::PathBuf;
//!
//! let skill = parse("---\nname: greet\ndescription: Greet someone. Use when asked to say hi.\n---\nSay hi to $0.\n");
//! let out = render(&skill, &Invocation::new("Ada", PathBuf::from("/skills/greet"), PathBuf::from("/work")));
//! assert_eq!(out.output, "Say hi to Ada.\n");
//! assert_eq!(out.listing.text, "- greet: Greet someone. Use when asked to say hi.");
//! ```

pub mod check;
pub mod exec;
pub mod parse;
pub mod permission;
pub mod render;
pub mod spec;
pub mod trace;

pub use check::{check, Diagnostic, Severity};
pub use parse::{parse, Skill, Span};
pub use render::{render, Exec, Invocation, Rendered};
pub use trace::Trace;
