pub mod compact;
pub mod markdown;
pub mod xml;

use crate::config::OutputFormat;
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct SnapshotFile {
    pub relative_path: String,
    pub content: String,
    pub is_duplicate_of: Option<String>,
    pub is_skeleton: bool,
    pub stripped_header_id: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct SnapshotPayload {
    pub tree_structure: String,
    pub instruction_docs: Vec<(String, String)>,
    pub license_headers: Vec<String>,
    pub repeated_blocks: Vec<String>,
    pub abbreviate_paths: bool,
    pub files: Vec<SnapshotFile>,
    pub omitted_files: Vec<(String, String)>,
    pub include_omitted: bool,
}

impl SnapshotPayload {
    pub fn estimated_raw_bytes(&self) -> usize {
        self.files.iter().map(|f| f.content.len() + f.relative_path.len() + 16).sum::<usize>()
            + self.tree_structure.len()
            + self.repeated_blocks.iter().map(String::len).sum::<usize>()
    }
}

/// Builds net-positive directory alias dictionary (`p0` -> `src/components/features`).
pub fn build_path_aliases(files: &[SnapshotFile]) -> (Vec<(String, String)>, BTreeMap<String, String>) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for f in files {
        if let Some((dir, _)) = f.relative_path.rsplit_once('/') {
            if dir.len() >= 10 {
                *counts.entry(dir).or_insert(0) += 1;
            }
        }
    }
    let mut candidates: Vec<(&str, usize, usize)> = counts
        .into_iter()
        .filter(|&(_, c)| c >= 2)
        .map(|(dir, c)| {
            let alias_len = 2; // e.g. $a
            let saved = (c - 1) * dir.len().saturating_sub(alias_len);
            let cost = dir.len() + alias_len + 5;
            (dir, c, saved.saturating_sub(cost))
        })
        .filter(|&(_, _, net)| net > 0)
        .collect();
    candidates.sort_by(|a, b| b.2.cmp(&a.2));
    candidates.truncate(26);

    let mut defs = Vec::new();
    let mut map = BTreeMap::new();
    for (idx, (dir, _, _)) in candidates.into_iter().enumerate() {
        let alias = format!("${}", (b'a' + idx as u8) as char);
        defs.push((alias.clone(), dir.to_string()));
        map.insert(dir.to_string(), alias);
    }
    (defs, map)
}

pub fn shorten_path(path: &str, aliases: &BTreeMap<String, String>) -> String {
    if let Some((dir, name)) = path.rsplit_once('/') {
        if let Some(a) = aliases.get(dir) {
            return format!("{a}/{name}");
        }
    }
    path.to_string()
}

pub fn format_snapshot(payload: &SnapshotPayload, format: OutputFormat) -> String {
    match format {
        OutputFormat::Compact => compact::render(payload),
        OutputFormat::CompactXml => xml::render(payload),
        OutputFormat::Markdown => markdown::render(payload),
    }
}