//! What a SKILL.md may contain: frontmatter fields, built-in tool names and
//! substitution variables, with the one-line docs the CLI and the language
//! server show.
//!
//! Sources: the Agent Skills specification (agentskills.io) and the Claude
//! Code skills documentation (code.claude.com/docs/en/skills).

/// Who defines a frontmatter field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// The open Agent Skills standard: every compatible agent reads it.
    Standard,
    /// A Claude Code extension: other agents ignore it.
    ClaudeCode,
}

/// The YAML shape a field expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    String,
    Bool,
    /// A string of space- or comma-separated items, or a YAML list.
    StringOrList,
    /// A YAML list of strings.
    List,
    /// A mapping of strings to strings.
    Map,
    /// One of a fixed set of strings.
    Enum(&'static [&'static str]),
    /// Anything (validated elsewhere, or not at all).
    Any,
}

/// A documented frontmatter field.
#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub name: &'static str,
    pub kind: FieldKind,
    pub origin: Origin,
    pub required: bool,
    pub doc: &'static str,
}

/// Every frontmatter field skillsdbg knows about.
pub const FIELDS: &[Field] = &[
    Field {
        name: "name",
        kind: FieldKind::String,
        origin: Origin::Standard,
        required: true,
        doc: "The skill's id and /slash-command. Lowercase letters, digits and single hyphens, at most 64 characters, and the same as the skill's folder name.",
    },
    Field {
        name: "description",
        kind: FieldKind::String,
        origin: Origin::Standard,
        required: true,
        doc: "What the skill does and when to use it. The agent reads only this (plus the name) to decide whether to load the skill. At most 1024 characters.",
    },
    Field {
        name: "license",
        kind: FieldKind::String,
        origin: Origin::Standard,
        required: false,
        doc: "License for the skill, e.g. `Apache-2.0` or `Proprietary. See LICENSE.txt`.",
    },
    Field {
        name: "compatibility",
        kind: FieldKind::String,
        origin: Origin::Standard,
        required: false,
        doc: "Environment requirements (product, system packages, network access). At most 500 characters.",
    },
    Field {
        name: "metadata",
        kind: FieldKind::Map,
        origin: Origin::Standard,
        required: false,
        doc: "Free-form string keys and values for your own tooling, e.g. `version` or `author`.",
    },
    Field {
        name: "allowed-tools",
        kind: FieldKind::StringOrList,
        origin: Origin::Standard,
        required: false,
        doc: "Tools the agent may use without asking while the skill is active, e.g. `Read Grep Bash(git status *)`. Also pre-approves the skill's !`commands`.",
    },
    Field {
        name: "disallowed-tools",
        kind: FieldKind::StringOrList,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Tools the agent may not use while the skill is active.",
    },
    Field {
        name: "argument-hint",
        // `[issue]` unquoted is a YAML list; agents accept it.
        kind: FieldKind::StringOrList,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Shown after the /command in autocomplete, e.g. `[issue-number] [branch]`.",
    },
    Field {
        name: "arguments",
        kind: FieldKind::List,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Names for positional arguments. `arguments: [issue, branch]` makes `$issue` and `$branch` available in the body.",
    },
    Field {
        name: "disable-model-invocation",
        kind: FieldKind::Bool,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "`true`: only you can run it with /name; the agent never loads it on its own. The description then stays out of the agent's context.",
    },
    Field {
        name: "user-invocable",
        kind: FieldKind::Bool,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "`false`: hide it from the / menu; only the agent can load it.",
    },
    Field {
        name: "when_to_use",
        kind: FieldKind::String,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Extra trigger guidance appended to the description in the skill listing. Description plus this is cut at 1536 characters.",
    },
    Field {
        name: "model",
        kind: FieldKind::String,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Model to use while the skill runs, overriding the session's.",
    },
    Field {
        name: "effort",
        kind: FieldKind::Enum(&["low", "medium", "high", "xhigh", "max"]),
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Reasoning effort while the skill runs.",
    },
    Field {
        name: "context",
        kind: FieldKind::Enum(&["fork"]),
        origin: Origin::ClaudeCode,
        required: false,
        doc: "`fork`: run the skill in an isolated subagent instead of the main conversation.",
    },
    Field {
        name: "agent",
        kind: FieldKind::String,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Subagent type for `context: fork`, e.g. `Explore` or `general-purpose`. Ignored without `context: fork`.",
    },
    Field {
        name: "background",
        kind: FieldKind::Bool,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "With `context: fork`, run the subagent in the background instead of waiting for it.",
    },
    Field {
        name: "paths",
        kind: FieldKind::StringOrList,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Glob patterns; the skill is only offered while working on matching files, e.g. `src/**`.",
    },
    Field {
        name: "shell",
        kind: FieldKind::Enum(&["bash", "powershell"]),
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Shell for the skill's !`commands`.",
    },
    Field {
        name: "hooks",
        kind: FieldKind::Any,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Hooks that run only while the skill is active.",
    },
    Field {
        name: "version",
        kind: FieldKind::Any,
        origin: Origin::ClaudeCode,
        required: false,
        doc: "Not part of the spec; agents ignore it. Prefer `metadata: { version: ... }`.",
    },
];

/// Look up a frontmatter field.
pub fn field(name: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|f| f.name == name)
}

/// Claude Code's built-in tools, for `allowed-tools` / `disallowed-tools`.
/// MCP tools (`mcp__server__tool`) are accepted separately.
pub const TOOLS: &[&str] = &[
    "Agent",
    "Artifact",
    "AskUserQuestion",
    "Bash",
    "CronCreate",
    "CronDelete",
    "CronList",
    "Edit",
    "EnterPlanMode",
    "EnterWorktree",
    "ExitPlanMode",
    "ExitWorktree",
    "Glob",
    "Grep",
    "ListAgents",
    "ListMcpResourcesTool",
    "LSP",
    "Monitor",
    "MultiEdit",
    "NotebookEdit",
    "NotebookRead",
    "PowerShell",
    "PushNotification",
    "Read",
    "ReadMcpResourceTool",
    "RemoteTrigger",
    "REPL",
    "ReportFindings",
    "ScheduleWakeup",
    "SendMessage",
    "SendUserFile",
    "Skill",
    "SlashCommand",
    "Task",
    "TaskCreate",
    "TaskGet",
    "TaskList",
    "TaskOutput",
    "TaskStop",
    "TaskUpdate",
    "TodoWrite",
    "ToolSearch",
    "WaitForMcpServers",
    "WebFetch",
    "WebSearch",
    "Workflow",
    "Write",
];

/// `${...}` variables the agent fills in, with what they become.
pub const VARIABLES: &[(&str, &str)] = &[
    (
        "CLAUDE_SKILL_DIR",
        "Absolute path of the skill's folder. Use it to run bundled scripts: `${CLAUDE_SKILL_DIR}/scripts/x.py`.",
    ),
    ("CLAUDE_SESSION_ID", "The current session's id."),
    (
        "CLAUDE_PROJECT_DIR",
        "The project's root directory (where the agent was started).",
    ),
    ("CLAUDE_EFFORT", "The current reasoning effort level."),
    (
        "CLAUDE_PLUGIN_ROOT",
        "The installing plugin's folder (plugin skills only).",
    ),
    (
        "CLAUDE_PLUGIN_DATA",
        "The installing plugin's persistent data folder (plugin skills only).",
    ),
];

/// Look up a `${...}` variable's doc.
pub fn variable(name: &str) -> Option<&'static str> {
    VARIABLES.iter().find(|(n, _)| *n == name).map(|(_, d)| *d)
}

/// Max characters in `name`.
pub const NAME_MAX: usize = 64;
/// Max characters in `description`.
pub const DESCRIPTION_MAX: usize = 1024;
/// Max characters in `compatibility`.
pub const COMPATIBILITY_MAX: usize = 500;
/// Description + `when_to_use` beyond this is cut from the skill listing.
pub const LISTING_MAX: usize = 1536;
/// SKILL.md body length the authors recommend staying under.
pub const BODY_LINES_MAX: usize = 500;
/// Body tokens the authors recommend staying under.
pub const BODY_TOKENS_MAX: usize = 5000;

/// Whether `name` is a valid skill name: lowercase letters, digits and
/// single hyphens, not starting or ending with a hyphen.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= NAME_MAX
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
}

/// Rough token count: about four characters per token for English prose and
/// code. Good enough to compare skills and spot outliers.
pub fn tokens(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(valid_name("pdf-tools"));
        assert!(valid_name("a1"));
        assert!(!valid_name("PDF"));
        assert!(!valid_name("-x"));
        assert!(!valid_name("x-"));
        assert!(!valid_name("a--b"));
        assert!(!valid_name("a_b"));
        assert!(!valid_name(&"a".repeat(65)));
    }

    #[test]
    fn every_field_has_docs() {
        for f in FIELDS {
            assert!(!f.doc.is_empty(), "{}", f.name);
        }
        assert!(field("allowed-tools").is_some());
        assert!(field("nope").is_none());
    }
}
