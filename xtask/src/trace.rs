//! Traceability gate.
//!
//! Requirements are the table rows of `docs/requirements.md`. Code refers to
//! them with `[impl->ID]`, `[test->ID]` and `[proof->ID]`. A requirement needs
//! the three links, and a link needs an existing requirement.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;
use std::{fs, io};

use crate::Report;
use crate::files::{self, Source};

/// The links a requirement needs.
const KINDS: [&str; 3] = ["impl", "test", "proof"];

/// Files that refer to each `(kind, requirement)` pair.
type Links = BTreeMap<(&'static str, String), BTreeSet<String>>;

/// Checks the links of the repository at `root`.
///
/// # Errors
///
/// Returns the first I/O error.
pub(crate) fn run(root: &Path) -> io::Result<Report>
{
    let requirements = parse(&fs::read_to_string(root.join("docs/requirements.md"))?);
    let mut sources = Vec::new();
    files::read_into(root, &["rs"], &mut sources)?;
    // The tests of this tool contain fake links.
    sources.retain(|source| !source.path.starts_with("xtask/"));
    Ok(analyse(&requirements, &collect(&sources)))
}

/// Returns the requirement identifiers of a Markdown document.
fn parse(markdown: &str) -> Vec<String>
{
    let rows = markdown.lines().filter_map(|line| line.strip_prefix("| SR-")?.split_once(" |"));
    rows.map(|(number, _)| format!("SR-{number}")).collect()
}

/// Returns the links that `sources` contain.
fn collect(sources: &[Source]) -> Links
{
    let mut links = Links::new();
    for source in sources
    {
        for kind in KINDS
        {
            for rest in source.text.split(&format!("[{kind}->")).skip(1)
            {
                let id = rest.split(']').next().unwrap_or_default().to_owned();
                links.entry((kind, id)).or_default().insert(source.path.clone());
            }
        }
    }
    links
}

/// Compares the requirements with the links and draws the matrix.
fn analyse(requirements: &[String], links: &Links) -> Report
{
    let mut report = Report::default();
    report.summary.push_str("| Requirement | impl | test | proof |\n|---|---|---|---|\n");
    if requirements.is_empty()
    {
        report.problems.push("no requirement found".to_owned());
    }
    for id in requirements
    {
        let cells = KINDS.map(|kind|
        {
            let files = links.get(&(kind, id.clone())).cloned().unwrap_or_default();
            if files.is_empty()
            {
                report.problems.push(format!("{id} has no {kind}"));
            }
            files.into_iter().collect::<Vec<_>>().join("<br>")
        });
        // Writing to a `String` has no failure case.
        let _ = writeln!(report.summary, "| {id} | {} |", cells.join(" | "));
    }
    for (kind, id) in links.keys().filter(|(_, id)| !requirements.contains(id))
    {
        report.problems.push(format!("{kind} link to unknown requirement {id}"));
    }
    report
}

#[cfg(test)]
mod tests
{
    use super::*;

    /// Returns the problems of a file checked against the single requirement SR-001.
    fn problems(text: &str) -> Vec<String>
    {
        let source = Source { path: "a.rs".to_owned(), text: text.to_owned() };
        let requirements = parse("| ID | Text |\n|---|---|\n| SR-001 | Trip. |\n");
        analyse(&requirements, &collect(&[source])).problems
    }

    #[test]
    fn accepts_a_complete_chain()
    {
        assert_eq!(problems("[impl->SR-001] [test->SR-001] [proof->SR-001]"), [""; 0]);
    }

    #[test]
    fn reports_a_missing_link()
    {
        assert_eq!(problems("[impl->SR-001] [test->SR-001]"), ["SR-001 has no proof"]);
    }

    #[test]
    fn reports_an_unknown_requirement()
    {
        let found = problems("[impl->SR-001] [test->SR-001] [proof->SR-001] [test->SR-9]");
        assert_eq!(found, ["test link to unknown requirement SR-9"]);
    }

    #[test]
    fn this_repository_is_traced()
    {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        assert_eq!(run(&root).unwrap().problems, [""; 0]);
    }

    #[test]
    fn rejects_an_empty_document()
    {
        assert_eq!(analyse(&[], &Links::new()).problems, ["no requirement found"]);
    }
}
