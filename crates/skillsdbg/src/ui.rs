//! Terminal output: colours (stripped when not a terminal), numbers, and the
//! "Next" hints every command ends with.

use std::io::IsTerminal;

pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[2m";
pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const BLUE: &str = "\x1b[34m";
pub const CYAN: &str = "\x1b[36m";
/// Background for text the agent filled in.
pub const FILLED: &str = "\x1b[1;36m";
/// Background for command output (or where it would go).
pub const COMMAND: &str = "\x1b[33m";

/// Whether stdout is an interactive terminal.
pub fn stdout_tty() -> bool {
    std::io::stdout().is_terminal()
}

/// Whether we can ask the user questions.
pub fn interactive() -> bool {
    std::io::stdin().is_terminal() && std::io::stderr().is_terminal()
}

/// `1234` → `1.2k`.
pub fn tokens(n: usize) -> String {
    if n >= 10_000 {
        format!("{}k", n / 1000)
    } else if n >= 1000 {
        format!("{:.1}k", n as f64 / 1000.0)
    } else {
        n.to_string()
    }
}

/// `n thing` / `n things`.
pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Visible width of a string (ignoring ANSI escapes).
pub fn width(s: &str) -> usize {
    let mut w = 0;
    let mut esc = false;
    for c in s.chars() {
        match (esc, c) {
            (false, '\x1b') => esc = true,
            (true, 'm') => esc = false,
            (true, _) => {}
            (false, _) => w += 1,
        }
    }
    w
}

/// Pad to `n` visible columns.
pub fn pad(s: &str, n: usize) -> String {
    let w = width(s);
    if w >= n {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(n - w))
    }
}

/// Right-align to `n` visible columns.
pub fn rpad(s: &str, n: usize) -> String {
    let w = width(s);
    if w >= n {
        s.to_string()
    } else {
        format!("{}{s}", " ".repeat(n - w))
    }
}

/// Cut to `n` characters with an ellipsis.
pub fn clip(s: &str, n: usize) -> String {
    let s = s.replace(['\n', '\r'], " ");
    if s.chars().count() <= n {
        s
    } else {
        format!(
            "{}…",
            s.chars().take(n.saturating_sub(1)).collect::<String>()
        )
    }
}

/// Terminal width (`COLUMNS` wins), or 100 when not a terminal.
pub fn columns() -> usize {
    std::env::var("COLUMNS")
        .ok()
        .and_then(|c| c.parse().ok())
        .or_else(|| terminal_size::terminal_size().map(|(w, _)| w.0 as usize))
        .filter(|&c: &usize| c >= 40)
        .unwrap_or(100)
}

/// Word-wrap `text` (which may contain ANSI colours) to the terminal width
/// (max 100). Lines after the first start with `indent` spaces; the first
/// line is assumed to already be `first` columns in.
pub fn wrap(text: &str, first: usize, indent: usize) -> String {
    let max = columns().min(100);
    // Keep the text's own leading indent.
    let lead = text.len() - text.trim_start_matches(' ').len();
    let mut out = " ".repeat(lead);
    let mut col = first + lead;
    let mut words_on_line = 0;
    for word in text[lead..].split(' ') {
        let w = width(word);
        if words_on_line > 0 && col + 1 + w > max {
            out.push('\n');
            out.push_str(&" ".repeat(indent));
            col = indent;
            words_on_line = 0;
        } else if words_on_line > 0 {
            out.push(' ');
            col += 1;
        }
        out.push_str(word);
        col += w;
        words_on_line += 1;
    }
    out
}

/// The `Next` block: up to three commands worth running.
pub fn next(steps: &[(String, String)]) {
    if steps.is_empty() {
        return;
    }
    anstream::println!("\n{BOLD}Next{RESET}");
    let w = steps
        .iter()
        .map(|(what, _)| what.chars().count())
        .max()
        .unwrap_or(0);
    for (what, cmd) in steps.iter().take(3) {
        anstream::println!("  {CYAN}→{RESET} {}  {BOLD}{cmd}{RESET}", pad(what, w));
    }
}

/// A horizontal rule as wide as the terminal (capped).
pub fn rule() -> String {
    format!("{DIM}{}{RESET}", "─".repeat(columns().min(100)))
}

/// Quote an argument for display the way a shell would need it.
pub fn shell_quote(s: &str) -> String {
    if !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:=@%+,".contains(c))
    {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

/// Ask a yes/no question on stderr. Defaults to `default` on Enter.
pub fn confirm(question: &str, default: bool) -> bool {
    use std::io::Write;
    let hint = if default { "Y/n" } else { "y/N" };
    eprint!("{question} [{hint}] ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    if std::io::stdin().read_line(&mut line).is_err() {
        return default;
    }
    match line.trim().to_lowercase().as_str() {
        "" => default,
        "y" | "yes" => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_keeps_lines_within_the_width_and_indents() {
        std::env::set_var("COLUMNS", "40");
        let text =
            format!("{DIM}one two three four five six seven eight nine ten eleven twelve{RESET}");
        let out = wrap(&text, 11, 11);
        for (i, line) in out.lines().enumerate() {
            let w = width(line) + if i == 0 { 11 } else { 0 };
            assert!(w <= 40, "{line:?} is {w} wide");
            if i > 0 {
                assert!(line.starts_with(&" ".repeat(11)));
            }
        }
        assert!(out.lines().count() > 1);
    }
}
