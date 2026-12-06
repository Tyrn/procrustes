//! Natural sort of path slices: directories by full path, files by stem.

use regex::Regex;
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Digit-run matcher.
static RE_INT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());

/// Key for natural sorting: unnumbered strings sort before numbered ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StrKey {
    /// No embedded digits: compared lexicographically.
    Plain(String),
    /// Embedded digit runs: compared numerically (lexicographic on the run list).
    Numbered(Vec<u64>),
}

impl Ord for StrKey {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (StrKey::Plain(a), StrKey::Plain(b)) => a.cmp(b),
            (StrKey::Numbered(a), StrKey::Numbered(b)) => a.cmp(b),
            // unnumbered (discriminator 0) sorts before numbered (1)
            (StrKey::Plain(_), StrKey::Numbered(_)) => Ordering::Less,
            (StrKey::Numbered(_), StrKey::Plain(_)) => Ordering::Greater,
        }
    }
}

impl PartialOrd for StrKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Returns the runs of digits in `s`, parsed as `u64`.
///
/// ```
/// use procrustes::sort::str_strip_numbers;
///
/// assert_eq!(str_strip_numbers("ab11cdd02.144"), vec![11, 2, 144]);
/// assert_eq!(str_strip_numbers("foxtrot"), Vec::<u64>::new());
/// assert_eq!(str_strip_numbers("track1"), vec![1]);
/// ```
pub fn str_strip_numbers(s: &str) -> Vec<u64> {
    RE_INT
        .find_iter(s)
        .map(|m| m.as_str().parse().unwrap_or(0))
        .collect()
}

/// Key function for natural sorting.
///
/// ```
/// use procrustes::sort::str_key;
///
/// assert!(str_key("7a3b") < str_key("10a2t"));
/// assert!(str_key("2charlie") < str_key("10alfa"));
/// assert!(str_key("charlie") < str_key("2alfa"));
/// assert!(str_key("charlie") < str_key("zulu"));
/// ```
pub fn str_key(s: &str) -> StrKey {
    let nums = str_strip_numbers(s);
    if nums.is_empty() {
        StrKey::Plain(s.to_string())
    } else {
        StrKey::Numbered(nums)
    }
}

/// Natural key for a directory path: full path string.
fn dir_key(p: &Path) -> StrKey {
    str_key(&p.to_string_lossy())
}

/// Natural key for a file path: file stem.
fn file_key(p: &Path) -> StrKey {
    let stem = p
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    str_key(&stem)
}

/// Sorts a slice of directory paths naturally, by full path string.
///
/// Unnumbered names sort before numbered ones; numbered names compare by
/// their embedded digit runs.
///
/// ```
/// use std::path::PathBuf;
/// use procrustes::sort::sort_dirs_naturally;
///
/// let mut v = vec![PathBuf::from("10alfa"), PathBuf::from("2charlie")];
/// sort_dirs_naturally(&mut v);
/// assert_eq!(v, vec![PathBuf::from("2charlie"), PathBuf::from("10alfa")]);
///
/// let mut v = vec![PathBuf::from("2alfa"), PathBuf::from("charlie")];
/// sort_dirs_naturally(&mut v);
/// assert_eq!(v, vec![PathBuf::from("charlie"), PathBuf::from("2alfa")]);
/// ```
pub fn sort_dirs_naturally(dirs: &mut [PathBuf]) {
    dirs.sort_by_cached_key(|p| dir_key(p));
}

/// Sorts a slice of file paths naturally, by file stem.
///
/// ```
/// use std::path::PathBuf;
/// use procrustes::sort::sort_files_naturally;
///
/// let mut v = vec![PathBuf::from("10alfa.m4b"), PathBuf::from("2charlie.m4b")];
/// sort_files_naturally(&mut v);
/// assert_eq!(v, vec![PathBuf::from("2charlie.m4b"), PathBuf::from("10alfa.m4b")]);
///
/// // The extension is ignored (sorting is by stem).
/// let mut v = vec![PathBuf::from("10alfa.mp3"), PathBuf::from("2charlie.m4b")];
/// sort_files_naturally(&mut v);
/// assert_eq!(v, vec![PathBuf::from("2charlie.m4b"), PathBuf::from("10alfa.mp3")]);
/// ```
pub fn sort_files_naturally(files: &mut [PathBuf]) {
    files.sort_by_cached_key(|p| file_key(p));
}
