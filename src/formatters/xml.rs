use super::{build_path_aliases, shorten_path, SnapshotPayload};
use std::collections::BTreeMap;

pub fn render(p: &SnapshotPayload) -> String {
    let (aliases, alias_map) = if p.abbreviate_paths {
        build_path_aliases(&p.files)
    } else {
        (Vec::new(), BTreeMap::new())
    };
    let mut out = String::with_capacity(p.estimated_raw_bytes() + 1024);
    out.push_str("<ctx>\n");

    for (a, d) in &aliases {
        out.push_str("<p a=\""); push_attr(&mut out, a); out.push_str("\" d=\""); push_attr(&mut out, d); out.push_str("\"/>\n");
    }
    for (n, c) in &p.instruction_docs {
        out.push_str("<i n=\""); push_attr(&mut out, n); out.push_str("\">"); push_body(&mut out, c); out.push_str("</i>\n");
    }
    for (i, h) in p.license_headers.iter().enumerate() {
        out.push_str(&format!("<l id=\"{}\">", i + 1)); push_body(&mut out, h); out.push_str("</l>\n");
    }
    for (i, b) in p.repeated_blocks.iter().enumerate() {
        out.push_str(&format!("<b id=\"{}\">", i + 1)); push_body(&mut out, b); out.push_str("</b>\n");
    }
    if !p.tree_structure.is_empty() {
        out.push_str("<t>\n"); push_text(&mut out, p.tree_structure.trim_end()); out.push_str("\n</t>\n");
    }
    for f in &p.files {
        let sp = shorten_path(&f.relative_path, &alias_map);
        if let Some(ref orig) = f.is_duplicate_of {
            let so = shorten_path(orig, &alias_map);
            out.push_str("<d p=\""); push_attr(&mut out, &sp); out.push_str("\" r=\""); push_attr(&mut out, &so); out.push_str("\"/>\n");
            continue;
        }
        out.push_str("<f p=\""); push_attr(&mut out, &sp); out.push('"');
        if f.is_skeleton { out.push_str(" s=\"1\""); }
        if let Some(hid) = f.stripped_header_id { out.push_str(&format!(" l=\"{hid}\"")); }
        out.push_str(">\n");
        push_body(&mut out, &f.content);
        if !f.content.ends_with('\n') && !f.content.is_empty() { out.push('\n'); }
        out.push_str("</f>\n");
    }
    if p.include_omitted && !p.omitted_files.is_empty() {
        out.push_str("<omit>\n");
        for (path, r) in &p.omitted_files {
            out.push_str("<o p=\""); push_attr(&mut out, path); out.push_str("\" r=\""); push_attr(&mut out, r); out.push_str("\"/>\n");
        }
        out.push_str("</omit>\n");
    }
    out.push_str("</ctx>");
    out
}

fn push_body(out: &mut String, text: &str) {
    if text.bytes().any(|b| b == b'<' || b == b'&') || text.contains("]]>") {
        out.push_str("<![CDATA[");
        if text.contains("]]>") { out.push_str(&text.replace("]]>", "]]]]><![CDATA[>")); }
        else { out.push_str(text); }
        out.push_str("]]>");
    } else { out.push_str(text); }
}
fn push_attr(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch { '&' => out.push_str("&amp;"), '"' => out.push_str("&quot;"), '<' => out.push_str("&lt;"), '>' => out.push_str("&gt;"), _ => out.push(ch) }
    }
}
fn push_text(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch { '&' => out.push_str("&amp;"), '<' => out.push_str("&lt;"), '>' => out.push_str("&gt;"), _ => out.push(ch) }
    }
}