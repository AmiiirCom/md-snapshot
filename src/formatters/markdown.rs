use super::SnapshotPayload;
use crate::optimizer::Language;

pub fn render(p: &SnapshotPayload) -> String {
    let mut out = String::with_capacity(p.estimated_raw_bytes() + 1024);
    for (n, c) in &p.instruction_docs {
        out.push_str(&format!("# {n}\n{}\n\n", c.trim_end()));
    }
    for (i, h) in p.license_headers.iter().enumerate() {
        out.push_str(&format!("## [l{}]\n{}\n\n", i + 1, h.trim_end()));
    }
    for (i, b) in p.repeated_blocks.iter().enumerate() {
        out.push_str(&format!("## [b{}]\n```\n{}\n```\n\n", i + 1, b.trim_end()));
    }
    if !p.tree_structure.is_empty() {
        out.push_str(&format!("# Tree\n```text\n{}\n```\n\n", p.tree_structure.trim_end()));
    }
    for f in &p.files {
        if let Some(ref orig) = f.is_duplicate_of {
            out.push_str(&format!("## `{}` (={orig})\n\n", f.relative_path));
            continue;
        }
        out.push_str(&format!("## `{}`", f.relative_path));
        if f.is_skeleton { out.push('*'); }
        if let Some(hid) = f.stripped_header_id { out.push_str(&format!(" [l{hid}]")); }
        out.push('\n');
        let fence = adaptive_fence(&f.content);
        let lang = Language::from_path(&f.relative_path).md_fence_lang(&f.relative_path);
        out.push_str(&format!("{fence}{lang}\n{}", f.content));
        if !f.content.ends_with('\n') && !f.content.is_empty() { out.push('\n'); }
        out.push_str(&format!("{fence}\n\n"));
    }
    if p.include_omitted && !p.omitted_files.is_empty() {
        out.push_str("# Skipped\n");
        for (path, r) in &p.omitted_files { out.push_str(&format!("- `{path}`: {r}\n")); }
    }
    out
}

fn adaptive_fence(content: &str) -> String {
    let (mut max_b, mut cur) = (2usize, 0usize);
    for b in content.bytes() {
        if b == b'`' { cur += 1; if cur > max_b { max_b = cur; } } else { cur = 0; }
    }
    "`".repeat(max_b + 1)
}