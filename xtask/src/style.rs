//! Style gate: ASCII text, strict Allman braces and plain prose in comments.
//!
//! The gate works line by line. It catches the mechanical rules and leaves
//! passive voice and redundancy to the reviewer.

use std::io;
use std::path::Path;

use crate::Report;
use crate::files::{self, Source};

/// Longest accepted Rust line, in bytes.
const MAX_WIDTH: usize = 100;

/// Words and openings that add nothing to a comment.
const FILLERS: [&str; 16] =
[
    "actually", "basically", "clean", "elegant", "freshly", "genuinely", "here is",
    "it is worth noting", "note that", "powerful", "roadmap", "robust", "simple", "simply",
    "sprint", "later increment",
];

/// Checks the text files under `root`.
///
/// # Errors
///
/// Returns the first I/O error.
pub(crate) fn run(root: &Path) -> io::Result<Report>
{
    let mut sources = Vec::new();
    files::read_into(root, &["md", "rs", "toml", "x", "yml"], &mut sources)?;
    let mut report = Report::default();
    for source in &sources
    {
        check(source, &mut report.problems);
    }
    report.summary = format!("style: {} files checked\n", sources.len());
    Ok(report)
}

/// Appends the defects of one file to `problems`.
fn check(source: &Source, problems: &mut Vec<String>)
{
    let is_rust = Path::new(&source.path).extension().is_some_and(|ext| ext == "rs");
    for (number, line) in (1..).zip(source.text.lines())
    {
        let place = format!("{}:{number}", source.path);
        let mut report = |defect: &str| problems.push(format!("{place}: {defect}"));
        if !line.is_ascii()
        {
            report("non-ASCII character");
        }
        if line.ends_with([' ', '\t'])
        {
            report("trailing whitespace");
        }
        if is_rust
        {
            check_rust(line, &mut report);
        }
    }
}

/// Reports the defects of one line of Rust.
fn check_rust(line: &str, report: &mut impl FnMut(&str))
{
    if line.len() > MAX_WIDTH
    {
        report("line too long");
    }
    let line = line.trim();
    if let Some(comment) = line.strip_prefix("//")
    {
        check_prose(comment, report);
        return;
    }
    if line.ends_with('{') && line != "{"
    {
        report("opening brace not alone on its line");
    }
    if line.starts_with("} else")
    {
        report("else on the line of a closing brace");
    }
    if line.ends_with('(') && line.split_whitespace().any(|word| word == "fn")
    {
        report("opening parenthesis of a long signature not alone on its line");
    }
}

/// Reports the defects of one comment line. Text between backticks is code.
fn check_prose(comment: &str, report: &mut impl FnMut(&str))
{
    let prose = comment.split('`').step_by(2).collect::<Vec<_>>().join("`").to_lowercase();
    if prose.contains(';')
    {
        report("semicolon in prose");
    }
    if prose.contains(" - ")
    {
        report("hyphen used as a dash");
    }
    let words = prose.replace(|c: char| !c.is_alphanumeric(), " ");
    let words = format!(" {} ", words.split_whitespace().collect::<Vec<_>>().join(" "));
    for filler in FILLERS
    {
        if words.contains(&format!(" {filler} "))
        {
            report(&format!("filler: {filler}"));
        }
    }
}

#[cfg(test)]
mod tests
{
    use super::*;

    /// Returns the defects of a one-line Rust file.
    fn defects(line: &str) -> Vec<String>
    {
        let mut problems = Vec::new();
        check(&Source { path: "a.rs".to_owned(), text: line.to_owned() }, &mut problems);
        problems
    }

    #[test]
    fn accepts_the_house_style()
    {
        let lines =
        [
            "    {",
            "fn f(a: u8) -> u8",
            "fn long",
            "let point = Point { x: 1 };",
            "    call(",
            "/// Returns a `[u8; 32]`, or an error.",
            "// The simplest case. Cleanup follows.",
        ];
        for line in lines
        {
            assert_eq!(defects(line), [""; 0], "{line}");
        }
    }

    #[test]
    fn names_each_defect()
    {
        let long = format!("let a = {};", "1".repeat(MAX_WIDTH));
        let cases =
        [
            ("let a = '\u{e9}';", "non-ASCII character"),
            ("let a = 1; ", "trailing whitespace"),
            (&long, "line too long"),
            ("if a {", "opening brace not alone on its line"),
            ("} else", "else on the line of a closing brace"),
            ("pub fn f(", "opening parenthesis of a long signature not alone on its line"),
            ("// Opens the valve; closes it.", "semicolon in prose"),
            ("/// Opens the valve - fast.", "hyphen used as a dash"),
            ("// Note that it opens.", "filler: note that"),
        ];
        for (line, defect) in cases
        {
            assert_eq!(defects(line), [format!("a.rs:1: {defect}")]);
        }
    }

    #[test]
    fn this_repository_follows_the_style()
    {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        assert_eq!(run(&root).unwrap().problems, [""; 0]);
    }

    #[test]
    fn braces_are_free_outside_rust()
    {
        let mut problems = Vec::new();
        check(&Source { path: "a.x".to_owned(), text: "MEMORY {".to_owned() }, &mut problems);
        assert_eq!(problems, [""; 0]);
    }
}
