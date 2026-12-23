use super::{build_path_aliases, shorten_path, SnapshotPayload};
use std::collections::BTreeMap;

pub fn render(p: &SnapshotPayload) -> String {
    let prefix = choose_safe_prefix(p);
    let (aliases, alias_map) = if p.abbreviate_paths {
        build_path_aliases(&p.files)
    } else {
        (Vec::new(), BTreeMap::new())
    };
    let mut out = String::with_capacity(p.estimated_raw_bytes() + 1024);

    let has_skel = p.files.iter().any(|f| f.is_skeleton);
    let has_dup = p.files.iter().any(|f| f.is_duplicate_of.is_some());
    let has_lic = !p.license_headers.is_empty();
    let has_blk = !p.repeated_blocks.is_empty();
    let has_alias = !aliases.is_empty();

    if has_skel || has_dup || has_lic || has_blk || has_alias {
        out.push_str(&prefix);
        out.push_str("legend");
        if has_skel { out.push_str(" *=skel"); }
        if has_dup { out.push_str(" d=dup"); }
        if has_lic { out.push_str(" lN=hdr"); }
        if has_blk { out.push_str(" bN=blk"); }
        if has_alias { out.push_str(" $x=dir"); }
        out.push('\n');
    }

    for (alias, dir) in &aliases {
        out.push_str(&prefix);
        out.push_str(&format!("p {alias}={dir}\n"));
    }

    for (name, content) in &p.instruction_docs {
        out.push_str(&prefix);
        out.push_str(&format!("i {name}\n"));
        out.push_str(content.trim_end());
        out.push('\n');
    }

    for (idx, hdr) in p.license_headers.iter().enumerate() {
        out.push_str(&prefix);
        out.push_str(&format!("l{}\n{}\n", idx + 1, hdr.trim_end()));
    }

    for (idx, blk) in p.repeated_blocks.iter().enumerate() {
        out.push_str(&prefix);
        out.push_str(&format!("b{}\n{}\n", idx + 1, blk.trim_end()));
    }

    if !p.tree_structure.is_empty() {
        out.push_str(&prefix);
        out.push_str("tree\n");
        out.push_str(p.tree_structure.trim_end());
        out.push('\n');
    }

    for file in &p.files {
        let sp = shorten_path(&file.relative_path, &alias_map);
        if let Some(ref orig) = file.is_duplicate_of {
            let so = shorten_path(orig, &alias_map);
            out.push_str(&format!("{prefix}d {sp}={so}\n"));
            continue;
        }
        out.push_str(&format!("{prefix}f {sp}"));
        if file.is_skeleton { out.push('*'); }
        if let Some(hid) = file.stripped_header_id { out.push_str(&format!(" [l{hid}]")); }
        out.push('\n');
        if !file.content.is_empty() {
            out.push_str(&file.content);
            if !file.content.ends_with('\n') { out.push('\n'); }
        }
    }

    if p.include_omitted && !p.omitted_files.is_empty() {
        out.push_str(&format!("{prefix}omit\n"));
        for (path, reason) in &p.omitted_files {
            out.push_str(&format!("{path}:{reason}\n"));
        }
    }

    out
}

fn choose_safe_prefix(p: &SnapshotPayload) -> String {
    let mut prefix = "@".to_string();
    for _ in 0..8 {
        if !has_collision(p, &prefix) { return prefix; }
        prefix.push('@');
    }
    prefix
}

fn has_collision(p: &SnapshotPayload, prefix: &str) -> bool {
    let hits = |text: &str| {
        text.lines().any(|l| {
            l.strip_prefix(prefix).is_some_and(|r| {
                r.starts_with("f ") || r.starts_with("d ") || r.starts_with("i ")
                    || r.starts_with("p ") || r == "tree" || r.starts_with("legend")
                    || r == "omit"
                    || (r.starts_with(['l', 'b']) && r[1..].bytes().next().is_some_and(|b| b.is_ascii_digit()))
            })
        })
    };
    p.files.iter().any(|f| hits(&f.content))
        || p.instruction_docs.iter().any(|(_, c)| hits(c))
        || p.license_headers.iter().any(|c| hits(c))
        || p.repeated_blocks.iter().any(|c| hits(c))
}