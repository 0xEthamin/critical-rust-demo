//! Access to the files of the repository.

use std::path::Path;
use std::{fs, io};

/// Directories that tools generate.
const GENERATED: [&str; 7] =
    [".git", "artifacts", "corpus", "coverage", "mutants.out", "mutants.out.old", "target"];

/// A text file.
#[derive(Debug)]
pub(crate) struct Source
{
    /// Path relative to the root, with `/` separators.
    pub(crate) path: String,
    /// Content.
    pub(crate) text: String,
}

/// Appends to `out` the files under `root` that have one of `extensions`, sorted by path.
///
/// # Errors
///
/// Returns the first I/O error, including a file that is not UTF-8.
pub(crate) fn read_into(root: &Path, extensions: &[&str], out: &mut Vec<Source>) -> io::Result<()>
{
    walk(root, "", extensions, out)?;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(())
}

/// Visits `dir`, whose path relative to the root is `prefix`.
fn walk(dir: &Path, prefix: &str, extensions: &[&str], out: &mut Vec<Source>) -> io::Result<()>
{
    for entry in fs::read_dir(dir)?
    {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{prefix}{name}");
        if entry.file_type()?.is_dir()
        {
            if !GENERATED.contains(&name.as_str())
            {
                walk(&entry.path(), &format!("{path}/"), extensions, out)?;
            }
        }
        else if name.rsplit_once('.').is_some_and(|(_, ext)| extensions.contains(&ext))
        {
            out.push(Source { path, text: fs::read_to_string(entry.path())? });
        }
    }
    Ok(())
}
