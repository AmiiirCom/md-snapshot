use crate::config::{BodyMode, SkeletonOptions, VisibilityFilter};
use crate::optimizer::{
    find_tag_start, scan_block_comment, scan_quoted_string, strip_comments, strip_tests_lang,
    try_scan_string, Language,
};
use std::collections::HashSet;

pub fn extract_skeleton(
    content: &str,
    lang: Language,
    rel_path: &str,
    opts: &SkeletonOptions,
) -> String {
    let raw_skel = match lang {
        Language::Rust | Language::Go | Language::C | Language::Cpp | Language::CSharp
        | Language::JavaScript | Language::TypeScript | Language::Php | Language::Java
        | Language::Kotlin | Language::Swift | Language::Dart | Language::Zig | Language::Scala => {
            let pre = if opts.keep_tests {
                content.to_string()
            } else {
                strip_tests_lang(content, lang)
            };
            let cleaned = strip_comments(&pre, lang, opts.keep_doc_comments);
            extract_brace_skeleton(&cleaned, lang, opts)
        }
        Language::Python => {
            let pre = if opts.keep_tests {
                content.to_string()
            } else {
                strip_tests_lang(content, Language::Python)
            };
            let cleaned = strip_comments(&pre, Language::Python, opts.keep_doc_comments);
            extract_python_skeleton(&cleaned, opts)
        }
        Language::Markdown => extract_markdown_headings(content),
        Language::Json => extract_json_schema(content),
        Language::Sql => extract_sql_ddl(&strip_comments(content, Language::Sql, false), opts),
        Language::Toml | Language::Ini => extract_toml_outline(&strip_comments(content, lang, false)),
        Language::Yaml => extract_yaml_outline(&strip_comments(content, Language::Yaml, false)),
        Language::Css => extract_css_selectors(&strip_comments(content, Language::Css, false)),
        Language::Sfc => extract_sfc_skeleton(content, opts),
        Language::Markup => extract_markup_outline(content),
        Language::Shell | Language::Lua | Language::Ruby | Language::Plain => {
            extract_head_summary(content, rel_path, 25)
        }
    };

    let trimmed = raw_skel.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.len() >= content.trim().len() {
        content.to_string()
    } else {
        trimmed.to_string()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CtxKind {
    Namespace,
    ClassLike,
    ImplOrExt,
    Enum,
    FnSkipped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MemberAccess {
    Public,
    Protected,
    Private,
}

struct Frame {
    kind: CtxKind,
    header: String,
    access: MemberAccess,
    emitted_items: Vec<String>,
    is_trait_or_interface: bool,
}

fn extract_brace_skeleton(content: &str, lang: Language, opts: &SkeletonOptions) -> String {
    let bytes = content.as_bytes();
    let is_rust = lang == Language::Rust;
    let is_cpp = matches!(lang, Language::Cpp | Language::C);
    let mut i = 0usize;
    let mut stmt_start = 0usize;
    let mut pending_docs = String::new();
    let mut pending_attrs: Vec<String> = Vec::new();
    let mut frames: Vec<Frame> = Vec::new();
    let mut root_items: Vec<String> = Vec::new();
    let mut skip_depth: usize = 0;
    let mut skip_body_start = 0usize;
    let mut skip_sig_text = String::new();
    let mut skip_in_trait = false;
    let mut skip_visible = true;

    let push_to_parent = |frames: &mut Vec<Frame>, root: &mut Vec<String>, line: String| {
        if line.is_empty() { return; }
        if let Some(f) = frames.last_mut() { f.emitted_items.push(line); }
        else { root.push(line); }
    };

    while i < bytes.len() {
        if skip_depth == 0 && is_cpp && bytes[i] == b'#' && (i == 0 || bytes[i - 1] == b'\n') {
            let start = i;
            while i < bytes.len() {
                if bytes[i] == b'\n' {
                    let prev_bs = i > start && bytes[i - 1] == b'\\';
                    i += 1;
                    if !prev_bs { break; }
                } else { i += 1; }
            }
            let dir = content[start..i].trim();
            if (dir.starts_with("#include") && opts.keep_imports)
                || ((dir.starts_with("#define") || dir.starts_with("#pragma")) && opts.keep_constants)
            {
                push_to_parent(&mut frames, &mut root_items, dir.to_string());
            }
            stmt_start = i;
            continue;
        }

        if let Some(end) = try_scan_string(content, i, lang) { i = end; continue; }
        let b = bytes[i];

        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            let s = i;
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            if skip_depth == 0 && opts.keep_doc_comments {
                let c = content[s..i].trim();
                if c.starts_with("///") || c.starts_with("//!") {
                    if !pending_docs.is_empty() { pending_docs.push('\n'); }
                    pending_docs.push_str(c);
                }
            }
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let end = scan_block_comment(bytes, i, is_rust);
            if skip_depth == 0 && opts.keep_doc_comments {
                let c = content[i..end].trim();
                if c.starts_with("/**") || c.starts_with("/*!") {
                    if !pending_docs.is_empty() { pending_docs.push('\n'); }
                    pending_docs.push_str(c);
                }
            }
            i = end;
            continue;
        }

        if skip_depth == 0 && b == b'#' && bytes.get(i + 1) == Some(&b'[') && matches!(lang, Language::Rust | Language::Php) {
            let s = i;
            let mut d = 0usize;
            while i < bytes.len() {
                if bytes[i] == b'[' { d += 1; }
                else if bytes[i] == b']' { d -= 1; i += 1; if d == 0 { break; } continue; }
                i += 1;
            }
            if opts.keep_macros_attrs { pending_attrs.push(collapse_ws(&content[s..i])); }
            stmt_start = i;
            continue;
        }

        if skip_depth == 0 && lang == Language::CSharp && b == b'[' {
            if content[stmt_start..i].trim().is_empty() {
                let s = i;
                let mut d = 0usize;
                while i < bytes.len() {
                    if let Some(end) = try_scan_string(content, i, lang) { i = end; continue; }
                    if bytes[i] == b'[' { d += 1; }
                    else if bytes[i] == b']' { d -= 1; i += 1; if d == 0 { break; } continue; }
                    i += 1;
                }
                if opts.keep_macros_attrs { pending_attrs.push(collapse_ws(&content[s..i])); }
                stmt_start = i;
                continue;
            }
        }

        if skip_depth > 0 {
            if b == b'{' { skip_depth += 1; }
            else if b == b'}' {
                skip_depth -= 1;
                if skip_depth == 0 {
                    let body = &content[skip_body_start..i];
                    if skip_visible && opts.keep_functions {
                        let rendered = format_fn_with_body(&skip_sig_text, body, lang, opts, skip_in_trait);
                        push_to_parent(&mut frames, &mut root_items, rendered);
                    }
                    stmt_start = i + 1;
                }
            }
            i += 1;
            continue;
        }

        if is_cpp && b == b':' && frames.last().is_some_and(|f| f.kind == CtxKind::ClassLike) {
            let tok = content[stmt_start..i].trim();
            if matches!(tok, "public" | "protected" | "private") && bytes.get(i + 1) != Some(&b':') {
                if let Some(f) = frames.last_mut() {
                    f.access = match tok {
                        "public" => MemberAccess::Public,
                        "protected" => MemberAccess::Protected,
                        _ => MemberAccess::Private,
                    };
                }
                stmt_start = i + 1;
                i += 1;
                continue;
            }
        }

        if b == b'{' {
            let mut header = collapse_ws(content[stmt_start..i].trim());
            if lang == Language::Php {
                header = header.trim_start_matches("<?php").trim_start_matches("<?").trim().to_string();
            }
            let parent_access = frames.last().map(|f| f.access);
            let parent_is_trait = frames.last().is_some_and(|f| f.is_trait_or_interface);
            let kind = classify_brace_header(&header, lang);

            match kind {
                CtxKind::Namespace => {
                    frames.push(Frame {
                        kind: CtxKind::Namespace,
                        header: clean_header_modifiers(&header, lang, opts),
                        access: MemberAccess::Public,
                        emitted_items: Vec::new(),
                        is_trait_or_interface: false,
                    });
                }
                CtxKind::ClassLike | CtxKind::Enum | CtxKind::ImplOrExt => {
                    let is_trait = contains_word(&header, "trait") || contains_word(&header, "interface")
                        || contains_word(&header, "protocol");
                    let default_access = if is_cpp && contains_word(&header, "class") {
                        MemberAccess::Private
                    } else { MemberAccess::Public };
                    let mut h = clean_header_modifiers(&header, lang, opts);
                    if !opts.keep_generics_where { h = strip_generics_and_where(&h, lang); }
                    if !pending_attrs.is_empty() && opts.keep_macros_attrs {
                        h = format!("{}\n{h}", pending_attrs.join(" "));
                    }
                    if !pending_docs.is_empty() && opts.keep_doc_comments {
                        h = format!("{pending_docs}\n{h}");
                    }
                    frames.push(Frame {
                        kind,
                        header: h,
                        access: default_access,
                        emitted_items: Vec::new(),
                        is_trait_or_interface: is_trait,
                    });
                }
                CtxKind::FnSkipped => {
                    if lang == Language::CSharp && is_csharp_property_header(&header) {
                        let end = find_matching_brace_simple(content, i);
                        let prop_body = collapse_ws(&content[i + 1..end.saturating_sub(1)]);
                        if opts.keep_fields && is_visible(&header, lang, parent_access, parent_is_trait, opts.visibility) {
                            let mut sig = clean_header_modifiers(&header, lang, opts);
                            if !opts.keep_default_values { sig = strip_default_eq(&sig); }
                            push_to_parent(&mut frames, &mut root_items, format!("{sig}{{{prop_body}}}"));
                        }
                        i = end;
                        stmt_start = i;
                        pending_attrs.clear();
                        pending_docs.clear();
                        continue;
                    }

                    let vis = is_visible(&header, lang, parent_access, parent_is_trait, opts.visibility);
                    let mut sig = format_signature(&header, lang, opts);
                    if vis && opts.keep_functions {
                        if !pending_attrs.is_empty() && opts.keep_macros_attrs {
                            sig = format!("{} {sig}", pending_attrs.join(" "));
                        }
                        if !pending_docs.is_empty() && opts.keep_doc_comments {
                            sig = format!("{pending_docs}\n{sig}");
                        }
                    }
                    skip_depth = 1;
                    skip_body_start = i + 1;
                    skip_sig_text = sig;
                    skip_in_trait = parent_is_trait;
                    skip_visible = vis;
                }
            }
            pending_attrs.clear();
            pending_docs.clear();
            stmt_start = i + 1;
            i += 1;
            continue;
        }

        if b == b'}' {
            let tail = content[stmt_start..i].trim();
            if !tail.is_empty() {
                if let Some(f) = frames.last_mut() {
                    if let Some(line) = format_statement(tail, lang, f, opts) {
                        f.emitted_items.push(line);
                    }
                }
            }
            if let Some(frame) = frames.pop() {
                if let Some(line) = finalize_frame(frame, lang, opts) {
                    push_to_parent(&mut frames, &mut root_items, line);
                }
            }
            pending_attrs.clear();
            pending_docs.clear();
            stmt_start = i + 1;
            i += 1;
            continue;
        }

        if b == b';' {
            let stmt = content[stmt_start..i].trim();
            if !stmt.is_empty() {
                let mut emitted = if let Some(f) = frames.last() {
                    format_statement(stmt, lang, f, opts)
                } else {
                    format_top_statement(stmt, lang, opts)
                };
                if let Some(ref mut line) = emitted {
                    if !pending_attrs.is_empty() && opts.keep_macros_attrs {
                        *line = format!("{} {line}", pending_attrs.join(" "));
                    }
                    if !pending_docs.is_empty() && opts.keep_doc_comments {
                        *line = format!("{pending_docs}\n{line}");
                    }
                    push_to_parent(&mut frames, &mut root_items, line.clone());
                }
            }
            pending_attrs.clear();
            pending_docs.clear();
            stmt_start = i + 1;
            i += 1;
            continue;
        }

        if b == b'\n' && matches!(lang, Language::Go | Language::TypeScript | Language::JavaScript)
            && frames.last().is_some_and(|f| matches!(f.kind, CtxKind::ClassLike | CtxKind::Enum | CtxKind::Namespace))
        {
            let maybe = content[stmt_start..i].trim();
            if !maybe.is_empty() && !maybe.ends_with([',', '(', '<', ':']) && !maybe.ends_with("=>") && maybe.len() < 180 {
                let next_nw = bytes[i + 1..].iter().find(|&&c| !matches!(c, b' ' | b'\t' | b'\r' | b'\n'));
                if next_nw != Some(&b'{') {
                    if let Some(line) = frames.last().and_then(|f| format_statement(maybe, lang, f, opts)) {
                        push_to_parent(&mut frames, &mut root_items, line);
                        pending_attrs.clear();
                        pending_docs.clear();
                        stmt_start = i + 1;
                    }
                }
            }
        }

        if b == b'\n' && lang == Language::Go && frames.is_empty() {
            let maybe = content[stmt_start..i].trim();
            if !maybe.is_empty() && !maybe.ends_with('(') {
                let next_nw = bytes[i + 1..].iter().find(|&&c| !matches!(c, b' ' | b'\t' | b'\r' | b'\n'));
                if next_nw != Some(&b'{') {
                    if let Some(line) = format_top_statement(maybe, lang, opts) {
                        root_items.push(line);
                        pending_docs.clear();
                        stmt_start = i + 1;
                    }
                }
            }
        }

        i += 1;
    }

    let trailing = content[stmt_start..].trim();
    if !trailing.is_empty() {
        if let Some(line) = format_top_statement(trailing, lang, opts) {
            root_items.push(line);
        }
    }

    root_items.join("\n")
}

fn find_matching_brace_simple(content: &str, open_idx: usize) -> usize {
    let bytes = content.as_bytes();
    let (mut i, mut d) = (open_idx, 0usize);
    while i < bytes.len() {
        if bytes[i] == b'{' { d += 1; }
        else if bytes[i] == b'}' { d -= 1; if d == 0 { return i + 1; } }
        i += 1;
    }
    bytes.len()
}

fn classify_brace_header(h: &str, lang: Language) -> CtxKind {
    let core = strip_leading_attrs(h);
    match lang {
        Language::Rust => {
            if contains_word(core, "fn") { CtxKind::FnSkipped }
            else if contains_word(core, "mod") { CtxKind::Namespace }
            else if contains_word(core, "impl") { CtxKind::ImplOrExt }
            else if contains_word(core, "enum") { CtxKind::Enum }
            else if contains_word(core, "struct") || contains_word(core, "trait") || contains_word(core, "union") {
                CtxKind::ClassLike
            } else if contains_word(core, "extern") { CtxKind::Namespace }
            else { CtxKind::FnSkipped }
        }
        Language::Go => {
            if core.starts_with("func ") || core.starts_with("func(") { CtxKind::FnSkipped }
            else if core.contains(" struct") || core.contains(" interface") { CtxKind::ClassLike }
            else { CtxKind::FnSkipped }
        }
        Language::TypeScript | Language::JavaScript => {
            if contains_word(core, "function") || core.contains("=>") { CtxKind::FnSkipped }
            else if contains_word(core, "namespace") { CtxKind::Namespace }
            else if contains_word(core, "enum") { CtxKind::Enum }
            else if contains_word(core, "class") || contains_word(core, "interface") { CtxKind::ClassLike }
            else { CtxKind::FnSkipped }
        }
        Language::Php => {
            if contains_word(core, "function") { CtxKind::FnSkipped }
            else if contains_word(core, "namespace") { CtxKind::Namespace }
            else if contains_word(core, "enum") { CtxKind::Enum }
            else if contains_word(core, "class") || contains_word(core, "interface") || contains_word(core, "trait") {
                CtxKind::ClassLike
            } else { CtxKind::FnSkipped }
        }
        _ => {
            if contains_word(core, "namespace") || contains_word(core, "extern \"C\"") { CtxKind::Namespace }
            else if contains_word(core, "enum") { CtxKind::Enum }
            else if contains_word(core, "extension") { CtxKind::ImplOrExt }
            else if (contains_word(core, "class") || contains_word(core, "struct")
                || contains_word(core, "interface") || contains_word(core, "union")
                || contains_word(core, "record") || contains_word(core, "protocol")
                || contains_word(core, "trait")) && !core.contains('(')
            {
                CtxKind::ClassLike
            } else { CtxKind::FnSkipped }
        }
    }
}

fn is_csharp_property_header(h: &str) -> bool {
    !h.contains('(') && !h.contains("class ") && !h.contains("struct ")
        && !h.contains("enum ") && !h.contains("interface ") && !h.contains("namespace ")
        && h.split_whitespace().count() >= 2
}

fn finalize_frame(frame: Frame, lang: Language, opts: &SkeletonOptions) -> Option<String> {
    if frame.kind == CtxKind::Namespace && !opts.keep_namespaces {
        return (!frame.emitted_items.is_empty()).then(|| frame.emitted_items.join("\n"));
    }
    let want_container = match frame.kind {
        CtxKind::Namespace => opts.keep_namespaces,
        CtxKind::ImplOrExt => opts.keep_impl_blocks,
        CtxKind::ClassLike | CtxKind::Enum => opts.keep_types,
        CtxKind::FnSkipped => return None,
    };
    if !want_container { return None; }

    if matches!(frame.kind, CtxKind::ClassLike | CtxKind::Enum)
        && opts.visibility == VisibilityFilter::PublicOnly
        && !is_type_visible(&frame.header, lang)
    {
        return None;
    }

    if frame.emitted_items.is_empty() && opts.strip_empty_containers && matches!(frame.kind, CtxKind::ImplOrExt | CtxKind::Namespace) {
        return None;
    }

    let inline_ok = (frame.kind == CtxKind::ClassLike && opts.compact_struct_inline)
        || (frame.kind == CtxKind::Enum && opts.compact_enum_inline);

    if frame.emitted_items.is_empty() {
        return if opts.keep_fields { Some(format!("{}{{}}", frame.header)) } else { Some(frame.header) };
    }

    if inline_ok && frame.emitted_items.iter().all(|s| !s.contains('\n')) {
        let joined = frame.emitted_items.join(",");
        if joined.len() <= 240 {
            return Some(format!("{}{{{joined}}}", frame.header));
        }
    }

    let mut out = format!("{}{{\n", frame.header);
    for item in frame.emitted_items {
        for sub in item.lines() {
            out.push('\t');
            out.push_str(sub);
            out.push('\n');
        }
    }
    out.push('}');
    Some(out)
}

fn format_top_statement(stmt: &str, lang: Language, opts: &SkeletonOptions) -> Option<String> {
    let mut s = if opts.collapse_signatures_1line { collapse_ws(stmt) } else { stmt.trim().to_string() };
    if lang == Language::Php {
        s = s.trim_start_matches("<?php").trim_start_matches("<?").trim().to_string();
    }
    if s.is_empty() || s.len() > 260 { return None; }
    let core = strip_leading_attrs(&s);

    if matches!(lang, Language::Rust) && (core.starts_with("use ") || core.starts_with("pub use ")) {
        return opts.keep_imports.then_some(s);
    }
    if matches!(lang, Language::TypeScript | Language::JavaScript) && core.starts_with("import ") {
        return opts.keep_imports.then_some(s);
    }
    if matches!(lang, Language::Go) && core.starts_with("import ") {
        return opts.keep_imports.then_some(s);
    }
    if matches!(lang, Language::CSharp) && core.starts_with("using ") {
        return opts.keep_imports.then_some(s);
    }
    if matches!(lang, Language::Php) && core.starts_with("use ") && !core.contains("function") {
        return opts.keep_imports.then_some(s);
    }
    if matches!(lang, Language::Java | Language::Kotlin | Language::Scala | Language::Dart | Language::Swift)
        && core.starts_with("import ")
    {
        return opts.keep_imports.then_some(s);
    }
    if (core.starts_with("package ") || core.starts_with("namespace ")) && !core.contains('{') {
        return opts.keep_namespaces.then_some(s);
    }

    if core.starts_with("const ") || core.starts_with("pub const ") || core.starts_with("static ")
        || core.starts_with("pub static ") || core.starts_with("var ") || core.starts_with("export const ")
        || core.starts_with("constexpr ")
    {
        if core.contains("=>") && opts.keep_functions {
            if !is_visible(&s, lang, None, false, opts.visibility) { return None; }
            return Some(format_signature(&s, lang, opts));
        }
        if !opts.keep_constants || !is_visible(&s, lang, None, false, opts.visibility) { return None; }
        let mut c = clean_header_modifiers(&s, lang, opts);
        if !opts.keep_default_values { c = strip_default_eq(&c); }
        return Some(c);
    }

    if core.starts_with("type ") || core.starts_with("pub type ") || core.starts_with("export type ")
        || core.starts_with("typedef ") || core.starts_with("using ") || core.starts_with("declare ")
    {
        if !opts.keep_types || !is_visible(&s, lang, None, false, opts.visibility) { return None; }
        let mut t = clean_header_modifiers(&s, lang, opts);
        if !opts.keep_generics_where { t = strip_generics_and_where(&t, lang); }
        return Some(t);
    }

    if matches!(lang, Language::C | Language::Cpp) && core.contains('(') && !core.starts_with("return ") {
        return opts.keep_functions.then(|| format_signature(&s, lang, opts));
    }

    if lang == Language::Rust && (core.starts_with("mod ") || core.starts_with("pub mod ")) {
        if !opts.keep_namespaces || !is_visible(&s, lang, None, false, opts.visibility) { return None; }
        return Some(s);
    }

    if matches!(lang, Language::TypeScript | Language::JavaScript) && core.starts_with("export ") {
        if !opts.keep_types && !opts.keep_constants { return None; }
        return Some(s);
    }

    None
}

fn format_statement(stmt: &str, lang: Language, frame: &Frame, opts: &SkeletonOptions) -> Option<String> {
    if frame.kind == CtxKind::Namespace {
        return format_top_statement(stmt, lang, opts);
    }
    if frame.kind == CtxKind::Enum {
        if !opts.keep_fields { return None; }
        let cleaned = collapse_ws(stmt);
        return (!cleaned.is_empty()).then_some(if opts.keep_default_values { cleaned } else { strip_default_eq(&cleaned) });
    }
    let s = if opts.collapse_signatures_1line { collapse_ws(stmt) } else { stmt.trim().to_string() };
    if s.is_empty() || s.len() > 240 { return None; }

    let is_method = (s.contains('(') && !s.starts_with("type ") && !s.starts_with("const "))
        || contains_word(&s, "fn") || contains_word(&s, "function");

    if is_method && !frame.is_trait_or_interface && !matches!(lang, Language::Go | Language::C | Language::Cpp | Language::CSharp | Language::Php | Language::TypeScript) {
        return None;
    }

    if !is_visible(&s, lang, Some(frame.access), frame.is_trait_or_interface, opts.visibility) {
        return None;
    }

    if is_method {
        return opts.keep_functions.then(|| format_signature(&s, lang, opts));
    }

    if !opts.keep_fields { return None; }
    let mut f = clean_header_modifiers(&s, lang, opts);
    if !opts.keep_default_values { f = strip_default_eq(&f); }
    Some(f)
}

fn format_fn_with_body(sig: &str, body: &str, lang: Language, opts: &SkeletonOptions, _in_trait: bool) -> String {
    let mut out = sig.to_string();
    match opts.body_mode {
        BodyMode::Drop => out.push(';'),
        BodyMode::SignatureOnly => {}
        BodyMode::Preview => {
            let preview: Vec<&str> = body.lines().map(str::trim).filter(|l| !l.is_empty())
                .take(opts.body_preview_lines.max(1)).collect();
            if !preview.is_empty() {
                out.push('{');
                out.push_str(&preview.join(" "));
                out.push_str(" ...}");
            } else {
                out.push_str("{}");
            }
        }
    }
    if opts.keep_control_hints {
        let hint = extract_control_hints(body, lang);
        if !hint.is_empty() { out.push_str(&format!(" // {hint}")); }
    }
    out
}

fn extract_control_hints(body: &str, _lang: Language) -> String {
    let mut calls: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let skip_words: HashSet<&str> = [
        "if", "for", "while", "switch", "match", "catch", "return", "sizeof", "typeof",
        "Some", "None", "Ok", "Err", "new", "fn", "func", "function", "def", "class",
        "String", "Vec", "len", "append", "make", "print", "println",
    ].into_iter().collect();

    let has_err = body.contains("throw ") || body.contains("panic!") || body.contains("panic(")
        || body.contains("Err(") || body.contains("raise ") || body.contains("return err");
    let has_async = body.contains("await ") || body.contains(".await");

    let bytes = body.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && calls.len() < 5 {
        if bytes[i] == b'(' && i > 0 {
            let mut s = i;
            while s > 0 && (bytes[s - 1].is_ascii_alphanumeric() || matches!(bytes[s - 1], b'_' | b'.' | b':')) {
                s -= 1;
            }
            if s < i {
                let ident = body[s..i].trim_matches(|c| c == '.' || c == ':');
                let short = ident.rsplit("::").next().unwrap_or(ident);
                if short.len() >= 2 && short.len() <= 24 && !skip_words.contains(short)
                    && short.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
                    && seen.insert(short.to_string())
                {
                    calls.push(short.to_string());
                }
            }
        }
        i += 1;
    }

    let mut parts = Vec::new();
    if !calls.is_empty() { parts.push(format!("->{}", calls.join(","))); }
    if has_err { parts.push("err".to_string()); }
    if has_async { parts.push("await".to_string()); }
    parts.join("|")
}

fn is_type_visible(header: &str, lang: Language) -> bool {
    is_visible(header, lang, None, false, VisibilityFilter::PublicOnly)
}

fn is_visible(
    header: &str,
    lang: Language,
    parent_access: Option<MemberAccess>,
    in_trait: bool,
    filter: VisibilityFilter,
) -> bool {
    if filter == VisibilityFilter::All || in_trait {
        return true;
    }
    let core = strip_leading_attrs(header);
    match lang {
        Language::Rust => core.starts_with("pub ") || core.starts_with("pub("),
        Language::Go => go_decl_ident(core).chars().next().is_some_and(|c| c.is_ascii_uppercase()),
        Language::TypeScript | Language::JavaScript => {
            if core.starts_with("private ") || core.starts_with('#') { return false; }
            if parent_access.is_some() {
                return !first_ident_after_mods(core).starts_with('_');
            }
            core.starts_with("export ") || core.starts_with("export\n")
        }
        Language::Cpp => {
            if parent_access.is_some() { return parent_access == Some(MemberAccess::Public); }
            !core.starts_with("static ")
        }
        Language::C => !core.starts_with("static "),
        Language::Php => {
            if core.contains("private ") { return false; }
            if parent_access.is_none() { return true; }
            !core.contains("protected ") || core.contains("public ")
        }
        Language::CSharp | Language::Java | Language::Kotlin | Language::Swift | Language::Dart => {
            if core.contains("private ") { return false; }
            core.contains("public ") || core.contains("protected ")
        }
        Language::Zig => core.starts_with("pub "),
        _ => true,
    }
}

fn go_decl_ident(core: &str) -> &str {
    if let Some(rest) = core.strip_prefix("func ") {
        let r = if rest.starts_with('(') {
            rest.find(')').map_or(rest, |p| rest[p + 1..].trim_start())
        } else { rest };
        return r.split(['(', '[', ' ']).next().unwrap_or("");
    }
    for kw in ["type ", "const ", "var "] {
        if let Some(rest) = core.strip_prefix(kw) {
            return rest.split([' ', '=', '(']).next().unwrap_or("");
        }
    }
    core.split([' ', '(']).next().unwrap_or("")
}

fn first_ident_after_mods(s: &str) -> &str {
    let mut rest = s;
    for m in ["public ", "protected ", "static ", "async ", "readonly ", "get ", "set ", "override ", "abstract "] {
        if let Some(r) = rest.strip_prefix(m) { rest = r.trim_start(); }
    }
    rest.split(['(', ':', '=', ' ']).next().unwrap_or("")
}

fn clean_header_modifiers(s: &str, lang: Language, opts: &SkeletonOptions) -> String {
    let mut out = if opts.collapse_signatures_1line { collapse_ws(s) } else { s.trim().to_string() };
    if !opts.keep_modifiers {
        for m in [
            "async ", "unsafe ", "virtual ", "override ", "sealed ", "final ", "partial ",
            "readonly ", "inline ", "constexpr ", "consteval ", "explicit ", "extern \"C\" ",
            "extern ", "abstract ", "static ", "internal ",
        ] {
            out = out.replace(m, "");
        }
        out = out.replace(" noexcept", "");
        if lang == Language::Rust {
            out = out.replace("pub(crate) ", "pub ").replace("pub(super) ", "pub ");
        }
        out = collapse_ws(&out);
    }
    out
}

fn format_signature(raw: &str, lang: Language, opts: &SkeletonOptions) -> String {
    let mut s = clean_header_modifiers(raw, lang, opts);
    if !opts.keep_generics_where { s = strip_generics_and_where(&s, lang); }
    if !opts.keep_return_types { s = strip_return_type(&s, lang); }
    if !opts.keep_param_names || !opts.keep_param_types || !opts.keep_default_values {
        s = rewrite_param_list(&s, lang, opts);
    }
    collapse_ws(&s)
}

fn strip_generics_and_where(s: &str, lang: Language) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    let is_go = lang == Language::Go;
    let (open_g, close_g) = if is_go { ('[', ']') } else { ('<', '>') };

    for c in s.chars() {
        if c == open_g && (!is_go || !out.ends_with("[]")) {
            if out.ends_with('-') { out.push(c); continue; }
            depth += 1;
            continue;
        }
        if c == close_g && depth > 0 { depth -= 1; continue; }
        if depth == 0 { out.push(c); }
    }
    if let Some(pos) = out.find(" where ") { out.truncate(pos); }
    out
}

fn strip_return_type(s: &str, lang: Language) -> String {
    let Some(close_p) = find_last_sig_paren(s) else { return s.to_string(); };
    let after = &s[close_p + 1..];
    match lang {
        Language::Rust | Language::Cpp | Language::C | Language::Python | Language::Swift | Language::Php => {
            if after.contains("->") || (lang == Language::Php && after.contains(':')) {
                return s[..=close_p].to_string();
            }
        }
        Language::TypeScript | Language::JavaScript | Language::Kotlin | Language::Dart => {
            if after.trim_start().starts_with(':') { return s[..=close_p].to_string(); }
        }
        Language::Go => {
            let t = after.trim();
            if !t.is_empty() && !t.starts_with('{') { return s[..=close_p].to_string(); }
        }
        _ => {}
    }
    s.to_string()
}

fn find_last_sig_paren(s: &str) -> Option<usize> {
    let (mut depth, mut last_close) = (0usize, None);
    for (i, ch) in s.char_indices() {
        if ch == '(' { depth += 1; }
        else if ch == ')' && depth > 0 {
            depth -= 1;
            if depth == 0 { last_close = Some(i); }
        }
    }
    last_close
}

fn rewrite_param_list(s: &str, lang: Language, opts: &SkeletonOptions) -> String {
    let Some(open) = s.find('(') else { return s.to_string(); };
    let target_open = if lang == Language::Go && s.starts_with("func (") {
        s[open + 1..].find('(').map_or(open, |rel| open + 1 + rel)
    } else { open };

    let (mut depth, mut close_opt) = (0usize, None);
    for (rel, ch) in s[target_open..].char_indices() {
        if ch == '(' { depth += 1; }
        else if ch == ')' {
            depth -= 1;
            if depth == 0 { close_opt = Some(target_open + rel); break; }
        }
    }
    let Some(close) = close_opt else { return s.to_string(); };
    let inner = s[target_open + 1..close].trim();
    if inner.is_empty() { return s.to_string(); }

    let parts = split_top_level_commas(inner);
    let mut rebuilt = Vec::with_capacity(parts.len());

    for raw_p in parts {
        let mut p = raw_p.trim().to_string();
        if !opts.keep_default_values { p = strip_default_eq(&p); }
        if matches!(p.as_str(), "self" | "&self" | "&mut self" | "mut self") {
            rebuilt.push(p);
            continue;
        }
        if !opts.keep_param_names && !opts.keep_param_types {
            rebuilt.push("_".to_string());
            continue;
        }
        match lang {
            Language::Rust | Language::TypeScript | Language::Python | Language::Kotlin | Language::Swift | Language::Zig => {
                if let Some((name, ty)) = split_colon_param(&p) {
                    if opts.keep_param_names && opts.keep_param_types { rebuilt.push(format!("{}:{}", name.trim(), ty.trim())); }
                    else if opts.keep_param_types { rebuilt.push(ty.trim().to_string()); }
                    else { rebuilt.push(name.trim().to_string()); }
                } else { rebuilt.push(p); }
            }
            Language::Go => {
                let mut toks = p.split_whitespace();
                if let (Some(n), Some(t)) = (toks.next(), toks.next()) {
                    let rest_t = p[p.find(t).unwrap_or(0)..].trim();
                    if opts.keep_param_names && opts.keep_param_types { rebuilt.push(p); }
                    else if opts.keep_param_types { rebuilt.push(rest_t.to_string()); }
                    else { rebuilt.push(n.to_string()); }
                } else { rebuilt.push(p); }
            }
            Language::C | Language::Cpp | Language::CSharp | Language::Java | Language::Dart | Language::Php => {
                if let Some(sp) = p.rfind(' ') {
                    let (ty, nm) = (p[..sp].trim(), p[sp + 1..].trim());
                    if opts.keep_param_names && opts.keep_param_types { rebuilt.push(p); }
                    else if opts.keep_param_types { rebuilt.push(ty.to_string()); }
                    else { rebuilt.push(nm.to_string()); }
                } else { rebuilt.push(p); }
            }
            _ => rebuilt.push(p),
        }
    }

    format!("{}({}){}", &s[..target_open], rebuilt.join(","), &s[close + 1..])
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let (mut parts, mut start, mut d) = (Vec::new(), 0usize, 0usize);
    for (i, ch) in s.char_indices() {
        match ch {
            '<' | '(' | '[' | '{' => d += 1,
            '>' | ')' | ']' | '}' => d = d.saturating_sub(1),
            ',' if d == 0 => { parts.push(&s[start..i]); start = i + 1; }
            _ => {}
        }
    }
    if start < s.len() { parts.push(&s[start..]); }
    parts
}

fn split_colon_param(s: &str) -> Option<(&str, &str)> {
    let mut d = 0usize;
    for (i, ch) in s.char_indices() {
        match ch {
            '<' | '(' | '[' | '{' => d += 1,
            '>' | ')' | ']' | '}' => d = d.saturating_sub(1),
            ':' if d == 0 && s.as_bytes().get(i + 1) != Some(&b':') => return Some((&s[..i], &s[i + 1..])),
            _ => {}
        }
    }
    None
}

fn strip_default_eq(s: &str) -> String {
    let mut d = 0usize;
    for (i, ch) in s.char_indices() {
        match ch {
            '<' | '(' | '[' | '{' => d += 1,
            '>' | ')' | ']' | '}' => d = d.saturating_sub(1),
            '=' if d == 0
                && s.as_bytes().get(i + 1) != Some(&b'=')
                && s.as_bytes().get(i + 1) != Some(&b'>')
                && (i == 0 || !matches!(s.as_bytes()[i - 1], b'!' | b'<' | b'>' | b'=')) =>
            {
                return s[..i].trim_end().to_string();
            }
            _ => {}
        }
    }
    s.to_string()
}

fn strip_leading_attrs(s: &str) -> &str {
    let mut r = s.trim();
    loop {
        if r.starts_with("#[") { if let Some(end) = r.find(']') { r = r[end + 1..].trim_start(); continue; } }
        if r.starts_with('@') { if let Some(sp) = r.find(' ') { r = r[sp + 1..].trim_start(); continue; } }
        break;
    }
    r
}

fn contains_word(h: &str, w: &str) -> bool {
    let (hb, wb) = (h.as_bytes(), w.as_bytes());
    if wb.len() > hb.len() { return false; }
    (0..=(hb.len() - wb.len())).any(|i| {
        &hb[i..i + wb.len()] == wb
            && (i == 0 || !(hb[i - 1].is_ascii_alphanumeric() || hb[i - 1] == b'_'))
            && (i + wb.len() == hb.len() || !(hb[i + wb.len()].is_ascii_alphanumeric() || hb[i + wb.len()] == b'_'))
    })
}

fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = false;
    for ch in s.trim().chars() {
        if ch.is_whitespace() { if !prev_ws { out.push(' '); prev_ws = true; } }
        else { out.push(ch); prev_ws = false; }
    }
    out
}

fn extract_python_skeleton(content: &str, opts: &SkeletonOptions) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut out = Vec::new();
    let (mut i, mut skip_indent_gt) = (0usize, None::<usize>);
    let mut class_indents: Vec<usize> = Vec::new();
    let mut pending_decorators: Vec<String> = Vec::new();

    while i < lines.len() {
        let raw = lines[i];
        let trimmed = raw.trim();
        if trimmed.is_empty() { i += 1; continue; }
        let indent = raw.bytes().take_while(|&b| b == b' ' || b == b'\t').count();

        if let Some(si) = skip_indent_gt {
            if indent > si { i += 1; continue; }
            skip_indent_gt = None;
        }
        while class_indents.last().is_some_and(|&ci| indent <= ci) { class_indents.pop(); }
        let in_class = class_indents.last().is_some_and(|&ci| indent > ci);
        let is_top = indent == 0;

        if trimmed.starts_with('@') {
            if opts.keep_macros_attrs { pending_decorators.push(raw.trim_end().to_string()); }
            i += 1; continue;
        }
        if trimmed.starts_with("import ") || trimmed.starts_with("from ") {
            if opts.keep_imports { out.push(raw.trim_end().to_string()); }
            pending_decorators.clear(); i += 1; continue;
        }
        if trimmed.starts_with("class ") {
            if !opts.keep_types { skip_indent_gt = Some(indent); pending_decorators.clear(); i += 1; continue; }
            let name = trimmed[6..].split(['(', ':', '[']).next().unwrap_or("");
            if opts.visibility == VisibilityFilter::PublicOnly && name.starts_with('_') && !name.starts_with("__") {
                skip_indent_gt = Some(indent); pending_decorators.clear(); i += 1; continue;
            }
            for d in pending_decorators.drain(..) { out.push(d); }
            out.push(raw.trim_end().to_string());
            class_indents.push(indent); i += 1; continue;
        }
        if trimmed.starts_with("def ") || trimmed.starts_with("async def ") {
            let def_pos = trimmed.find("def ").unwrap_or(0) + 4;
            let name = trimmed[def_pos..].split(['(', '[']).next().unwrap_or("");
            let is_dunder = name.starts_with("__") && name.ends_with("__");
            let vis_ok = opts.visibility == VisibilityFilter::All || !name.starts_with('_') || is_dunder;

            let mut sig = raw.trim_end().to_string();
            let mut pd: i32 = sig.chars().map(|c| match c { '(' => 1, ')' => -1, _ => 0 }).sum();
            while (pd > 0 || !sig.trim_end().ends_with(':')) && i + 1 < lines.len() {
                i += 1;
                let nx = lines[i].trim();
                pd += nx.chars().map(|c| match c { '(' => 1, ')' => -1, _ => 0 }).sum::<i32>();
                sig.push(' '); sig.push_str(nx);
            }
            let body_start = i + 1;
            if opts.keep_functions && vis_ok {
                for d in pending_decorators.drain(..) { out.push(d); }
                let lead = &raw[..raw.len() - raw.trim_start().len()];
                let core = format_signature(sig.trim().trim_end_matches(':'), Language::Python, opts);
                let suffix = match opts.body_mode { BodyMode::SignatureOnly => "", _ => ": ..." };
                let mut line = format!("{lead}{core}{suffix}");
                if opts.body_mode == BodyMode::Preview {
                    let (mut prev, mut j) = (Vec::new(), body_start);
                    while j < lines.len() && prev.len() < opts.body_preview_lines.max(1) {
                        let lt = lines[j].trim();
                        if !lt.is_empty() {
                            if lines[j].bytes().take_while(|&b| b == b' ' || b == b'\t').count() <= indent { break; }
                            prev.push(lt);
                        }
                        j += 1;
                    }
                    if !prev.is_empty() { line = format!("{lead}{core}: {}", prev.join("; ")); }
                }
                if opts.keep_control_hints {
                    let (mut body_text, mut j) = (String::new(), body_start);
                    while j < lines.len() {
                        let lt = lines[j].trim();
                        if !lt.is_empty() && lines[j].bytes().take_while(|&b| b == b' ' || b == b'\t').count() <= indent { break; }
                        body_text.push_str(lt); body_text.push('\n'); j += 1;
                    }
                    let hint = extract_control_hints(&body_text, Language::Python);
                    if !hint.is_empty() { line.push_str(&format!(" # {hint}")); }
                }
                out.push(line);
            } else { pending_decorators.clear(); }
            skip_indent_gt = Some(indent); i += 1; continue;
        }
        pending_decorators.clear();
        if in_class && opts.keep_fields && trimmed.contains(':') && !trimmed.starts_with(['#', '"', '\'']) && trimmed.len() <= 140 {
            let mut f = raw.trim_end().to_string();
            if !opts.keep_default_values { f = strip_default_eq(&f); }
            out.push(f);
        } else if is_top && opts.keep_constants && trimmed.contains('=') && trimmed.len() <= 120 {
            let mut c = raw.trim_end().to_string();
            if !opts.keep_default_values { c = strip_default_eq(&c); }
            out.push(c);
        }
        i += 1;
    }
    out.join("\n")
}

fn extract_markdown_headings(content: &str) -> String {
    let (mut out, mut in_fence, mut fence_len) = (String::new(), false, 0usize);
    for line in content.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            let ticks = t.bytes().take_while(|&b| b == b'`').count();
            if !in_fence { in_fence = true; fence_len = ticks; }
            else if ticks >= fence_len { in_fence = false; }
            continue;
        }
        if !in_fence && t.starts_with('#') { out.push_str(line.trim_end()); out.push('\n'); }
    }
    out
}

fn extract_json_schema(content: &str) -> String {
    let (mut pos, mut out) = (0usize, String::new());
    emit_json_value(content.as_bytes(), &mut pos, &mut out, 0);
    out
}
fn skip_ws(b: &[u8], pos: &mut usize) { while *pos < b.len() && matches!(b[*pos], b' ' | b'\t' | b'\r' | b'\n') { *pos += 1; } }
fn read_json_str(b: &[u8], pos: &mut usize) -> String {
    let s = *pos; if b.get(s) != Some(&b'"') { return String::new(); }
    let e = scan_quoted_string(b, s, b'"', true); *pos = e;
    String::from_utf8_lossy(&b[s..e]).into_owned()
}
fn emit_json_value(b: &[u8], pos: &mut usize, out: &mut String, depth: usize) {
    skip_ws(b, pos); if depth > 16 || *pos >= b.len() { out.push_str("..."); return; }
    match b[*pos] {
        b'{' => {
            *pos += 1; out.push('{'); let (mut first, mut count) = (true, 0usize);
            loop {
                skip_ws(b, pos);
                if *pos >= b.len() || b[*pos] == b'}' { if *pos < b.len() { *pos += 1; } break; }
                if !first { out.push(','); } first = false;
                if count >= 40 { out.push_str("..."); skip_balanced(b, pos, b'{', b'}'); break; }
                count += 1; if b[*pos] != b'"' { break; }
                out.push_str(&read_json_str(b, pos)); skip_ws(b, pos);
                if b.get(*pos) == Some(&b':') { *pos += 1; out.push(':'); emit_json_value(b, pos, out, depth + 1); }
                skip_ws(b, pos); if b.get(*pos) == Some(&b',') { *pos += 1; }
            }
            out.push('}');
        }
        b'[' => {
            *pos += 1; skip_ws(b, pos);
            if *pos >= b.len() || b[*pos] == b']' { if *pos < b.len() { *pos += 1; } out.push_str("[]"); return; }
            out.push('['); emit_json_value(b, pos, out, depth + 1);
            let mut extra = 0usize;
            loop {
                skip_ws(b, pos);
                if *pos >= b.len() || b[*pos] == b']' { if *pos < b.len() { *pos += 1; } break; }
                if b[*pos] == b',' { *pos += 1; skip_json_val(b, pos); extra += 1; } else { break; }
            }
            if extra > 0 { out.push_str(&format!(",..+{extra}]")); } else { out.push(']'); }
        }
        b'"' => { let _ = read_json_str(b, pos); out.push('s'); }
        b't' | b'f' => { skip_atom(b, pos); out.push('b'); }
        b'n' => { skip_atom(b, pos); out.push_str("null"); }
        _ => { skip_atom(b, pos); out.push('n'); }
    }
}
fn skip_json_val(b: &[u8], pos: &mut usize) {
    skip_ws(b, pos); if *pos >= b.len() { return; }
    match b[*pos] {
        b'"' => *pos = scan_quoted_string(b, *pos, b'"', true),
        b'{' => { *pos += 1; skip_balanced(b, pos, b'{', b'}'); }
        b'[' => { *pos += 1; skip_balanced(b, pos, b'[', b']'); }
        _ => skip_atom(b, pos),
    }
}
fn skip_balanced(b: &[u8], pos: &mut usize, o: u8, c: u8) {
    let mut d = 1usize;
    while *pos < b.len() && d > 0 {
        if b[*pos] == b'"' { *pos = scan_quoted_string(b, *pos, b'"', true); continue; }
        if b[*pos] == o { d += 1; } else if b[*pos] == c { d -= 1; }
        *pos += 1;
    }
}
fn skip_atom(b: &[u8], pos: &mut usize) {
    while *pos < b.len() && !matches!(b[*pos], b',' | b']' | b'}' | b' ' | b'\t' | b'\r' | b'\n') { *pos += 1; }
}

fn extract_sql_ddl(content: &str, opts: &SkeletonOptions) -> String {
    let mut out = String::new();
    for stmt in content.split(';') {
        let t = stmt.trim();
        let up: String = t.chars().take(12).collect::<String>().to_ascii_uppercase();
        if up.starts_with("CREATE ") || up.starts_with("ALTER ") || up.starts_with("DROP ") || up.starts_with("INDEX ") {
            out.push_str(&if opts.collapse_signatures_1line { collapse_ws(t) } else { t.to_string() });
            out.push_str(";\n");
        }
    }
    out
}

fn extract_toml_outline(content: &str) -> String {
    let (mut out, mut ml) = (String::new(), false);
    for line in content.lines() {
        let t = line.trim(); if t.is_empty() { continue; }
        if ml { if t.contains(']') || t.contains("\"\"\"") { ml = false; } continue; }
        if t.starts_with('[') && t.ends_with(']') { out.push_str(t); out.push('\n'); }
        else if let Some((k, v)) = t.split_once('=') {
            let vt = v.trim();
            if vt.starts_with('[') && !vt.contains(']') { out.push_str(&format!("{}=[...]\n", k.trim())); ml = true; }
            else if vt.starts_with("\"\"\"") && !vt[3..].contains("\"\"\"") { out.push_str(&format!("{}=\"...\"\n", k.trim())); ml = true; }
            else { out.push_str(&format!("{}\n", if t.len() <= 80 { t.to_string() } else { format!("{}=...", k.trim()) })); }
        }
    }
    out
}

fn extract_yaml_outline(content: &str) -> String {
    let (mut out, mut skip_ind) = (String::new(), None::<usize>);
    for line in content.lines() {
        let t = line.trim(); if t.is_empty() { continue; }
        let ind = line.bytes().take_while(|&b| b == b' ').count();
        if let Some(si) = skip_ind { if ind > si { continue; } skip_ind = None; }
        if t.starts_with('-') { continue; }
        if let Some((k, v)) = t.split_once(':') {
            let vt = v.trim();
            let pad = " ".repeat(ind / 2);
            if matches!(vt, "|" | ">" | "|-" | ">-") { out.push_str(&format!("{pad}{}: ...\n", k.trim())); skip_ind = Some(ind); }
            else if vt.is_empty() { out.push_str(&format!("{pad}{}:\n", k.trim())); }
            else { out.push_str(&format!("{pad}{}: <v>\n", k.trim())); }
        }
    }
    out
}

fn extract_css_selectors(content: &str) -> String {
    let (mut out, mut buf, mut depth) = (String::new(), String::new(), 0usize);
    for ch in content.chars() {
        match ch {
            '{' => {
                let sel = collapse_ws(&buf); buf.clear();
                if !sel.is_empty() { out.push_str(&"\t".repeat(depth)); out.push_str(&sel); out.push('\n'); }
                depth += 1;
            }
            '}' => { buf.clear(); depth = depth.saturating_sub(1); }
            ';' => {
                let d = buf.trim();
                if d.starts_with("--") { out.push_str(&"\t".repeat(depth)); out.push_str(d); out.push_str(";\n"); }
                buf.clear();
            }
            _ => buf.push(ch),
        }
    }
    out
}

fn extract_sfc_skeleton(content: &str, opts: &SkeletonOptions) -> String {
    let (mut out, mut rest) = (String::new(), content);
    while !rest.is_empty() {
        let ns = find_tag_start(rest, "<script");
        let st = find_tag_start(rest, "<style");
        let chosen = match (ns, st) {
            (Some(a), Some(b)) => Some(if a <= b { (a, true) } else { (b, false) }),
            (Some(a), None) => Some((a, true)),
            (None, Some(b)) => Some((b, false)),
            (None, None) => None,
        };
        let Some((pos, is_sc)) = chosen else { out.push_str(&extract_markup_outline(rest)); break; };
        out.push_str(&extract_markup_outline(&rest[..pos]));
        let after = &rest[pos..];
        let Some(oe) = after.find('>') else { break; };
        let open_tag = &after[..=oe];
        let body_s = &after[oe + 1..];
        let close = if is_sc { "</script>" } else { "</style>" };
        let cp = find_tag_start(body_s, close).unwrap_or(body_s.len());
        out.push_str(open_tag); out.push('\n');
        if is_sc { out.push_str(&extract_skeleton(&body_s[..cp], Language::TypeScript, "s.ts", opts)); }
        else { out.push_str(&extract_css_selectors(&body_s[..cp])); }
        out.push('\n'); out.push_str(close); out.push('\n');
        rest = &body_s[(cp + close.len()).min(body_s.len())..];
    }
    out
}

fn extract_markup_outline(content: &str) -> String {
    let (mut out, mut rest, mut count) = (String::new(), content, 0usize);
    while let Some(lt) = rest.find('<') {
        let a = &rest[lt + 1..];
        if a.starts_with("!--") { rest = &a[a.find("-->").map_or(a.len(), |p| p + 3)..]; continue; }
        if a.starts_with(['/', '!', '?']) { rest = &a[a.find('>').map_or(a.len(), |p| p + 1)..]; continue; }
        let Some(gt) = a.find('>') else { break; };
        if let Some(tn) = a[..gt].trim().split_whitespace().next() {
            let ct = tn.trim_end_matches('/');
            if !ct.is_empty() && count < 60 && ct.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':' | b'.')) {
                out.push('<'); out.push_str(ct); out.push_str(">\n"); count += 1;
            }
        }
        rest = &a[gt + 1..];
    }
    if count >= 60 { out.push_str("...\n"); }
    out
}

fn extract_head_summary(content: &str, _rel_path: &str, max: usize) -> String {
    let (mut out, mut shown, mut total) = (String::new(), 0usize, 0usize);
    for l in content.lines() {
        if l.trim().is_empty() { continue; }
        total += 1;
        if shown < max { out.push_str(l.trim_end()); out.push('\n'); shown += 1; }
    }
    if total > shown { out.push_str(&format!("...(+{}L)\n", total - shown)); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_ultra_map_drops_param_names_and_generics() {
        let src = "pub fn fetch<'a, T: Clone>(user_id: u64, filter: &'a T) -> Result<Vec<T>, Error> { let a = 1; Ok(vec![]) }";
        let skel = extract_skeleton(src, Language::Rust, "lib.rs", &SkeletonOptions::ultra_map());
        assert!(!skel.contains("user_id"));
        assert!(!skel.contains("Clone"));
        assert!(skel.contains("pub fn fetch(u64,&'a T)"));
        assert!(!skel.contains("let a"));
    }

    #[test]
    fn go_public_only_filters_unexported() {
        let src = "package api\nfunc helper(x int) int { return x }\nfunc Handle(w int, r int) error { return nil }\n";
        let skel = extract_skeleton(src, Language::Go, "api.go", &SkeletonOptions::api_only());
        assert!(skel.contains("Handle"));
        assert!(!skel.contains("helper"));
    }

    #[test]
    fn cpp_class_respects_public_private_sections() {
        let src = "class Box {\nprivate:\n  int secret;\n  void hide() {}\npublic:\n  int size;\n  int getSize() { return size; }\n};\n";
        let skel = extract_skeleton(src, Language::Cpp, "box.hpp", &SkeletonOptions::api_only());
        assert!(skel.contains("getSize"));
        assert!(!skel.contains("hide"));
        assert!(!skel.contains("secret"));
    }

    #[test]
    fn php_public_only_keeps_public_and_drops_private() {
        let src = "<?php\nclass Svc {\n  private function internal(): void { echo 1; }\n  public function run(string $id): bool { return true; }\n}\n";
        let skel = extract_skeleton(src, Language::Php, "Svc.php", &SkeletonOptions::api_only());
        assert!(skel.contains("function run"));
        assert!(!skel.contains("internal"));
        assert!(!skel.contains("<?php"));
    }
}