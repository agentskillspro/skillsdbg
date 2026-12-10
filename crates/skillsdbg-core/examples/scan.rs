//! Check every SKILL.md passed on the command line: `cargo run --example scan -- ~/.claude/skills/*/SKILL.md`
fn main() {
    for path in std::env::args().skip(1) {
        let path = std::path::PathBuf::from(path);
        let src = std::fs::read_to_string(&path).unwrap();
        let skill = skillsdbg_core::parse(&src);
        for d in skillsdbg_core::check(&skill, path.parent()) {
            println!(
                "{}:{}: {} [{}] {}",
                path.display(),
                d.span.line + 1,
                d.severity.label(),
                d.code,
                d.message
            );
        }
    }
}
