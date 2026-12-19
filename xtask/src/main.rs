//! Project gates that cargo does not provide.

mod files;
mod style;
mod trace;

use std::path::Path;
use std::process::ExitCode;

/// Outcome of a gate.
#[derive(Debug, Default)]
struct Report
{
    /// Text for the reader, in Markdown.
    summary: String,
    /// Defects. The gate passes when the list is empty.
    problems: Vec<String>,
}

fn main() -> ExitCode
{
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let result = match std::env::args().nth(1).as_deref()
    {
        Some("style") => style::run(&root),
        Some("trace") => trace::run(&root),
        _ =>
        {
            eprintln!("usage: cargo xtask <style|trace>");
            return ExitCode::FAILURE;
        }
    };
    match result
    {
        Ok(report) =>
        {
            print!("{}", report.summary);
            report.problems.iter().for_each(|problem| eprintln!("error: {problem}"));
            if report.problems.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        Err(error) =>
        {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
