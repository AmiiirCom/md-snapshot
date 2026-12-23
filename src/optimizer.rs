use crate::config::{BlankLineMode, IndentMode};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    Python,
    Go,
    C,
    Cpp,
    CSharp,
    JavaScript,
    TypeScript,
    Php,
    Java,
    Kotlin,
    Swift,
    Dart,
    Zig,
    Scala,
    Shell,
    Sql,
    Lua,
    Ruby,
    Markup,
    Sfc,
    Css,
    Markdown,
    Json,
    Toml,
    Yaml,
    Ini,
    Plain,
}

impl Language {
    pub fn from_path(rel_path: &str) -> Self {
        let name = rel_path.rsplit('/').next().unwrap_or(rel_path).to_ascii_lowercase();
        if name == "dockerfile"
            || name.starts_with("dockerfile.")
            || name == "makefile"
            || name == "gnumakefile"
            || name.starts_with(".env")
            || name == ".gitignore"
            || name == ".dockerignore"
        {
            return Language::Shell;
        }
        if name == ".editorconfig" { return Language::Ini; }
        let Some((_, ext)) = name.rsplit_once('.') else { return Language::Plain; };
        match ext {
            "rs" => Language::Rust,
            "py" | "pyi" | "pyw" => Language::Python,
            "go" => Language::Go,
            "c" | "h" => Language::C,
            "cpp" | "cc" | "cxx" | "hpp" | "hxx" | "hh" | "ipp" | "tpp" => Language::Cpp,
            "cs" => Language::CSharp,
            "js" | "jsx" | "mjs" | "cjs" => Language::JavaScript,
            "ts" | "tsx" | "mts" | "cts" => Language::TypeScript,
            "php" | "phtml" => Language::Php,
            "java" => Language::Java,
            "kt" | "kts" => Language::Kotlin,
            "swift" => Language::Swift,
            "dart" => Language::Dart,
            "zig" => Language::Zig,
            "scala" | "sc" => Language::Scala,
            "sh" | "bash" | "zsh" | "fish" | "ps1" | "mk" => Language::Shell,
            "sql" => Language::Sql,
            "lua" => Language::Lua,
            "rb" | "rake" => Language::Ruby,
            "html" | "htm" | "xml" | "svg" | "xhtml" | "plist" | "csproj" => Language::Markup,
            "vue" | "svelte" | "astro" => Language::Sfc,
            "css" | "scss" | "sass" | "less" => Language::Css,
            "md" | "mdx" | "markdown" => Language::Markdown,
            "json" | "jsonc" => Language::Json,
            "toml" => Language::Toml,
            "yaml" | "yml" => Language::Yaml,
            "ini" | "cfg" | "conf" => Language::Ini,
            _ => Language::Plain,
        }
    }

    pub fn md_fence_lang(self, rel_path: &str) -> &'static str {
        let ext = rel_path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
        match ext.as_str() {
            "rs" => "rust", "ts" | "mts" | "cts" => "ts", "tsx" => "tsx",
            "js" | "mjs" | "cjs" => "js", "jsx" => "jsx", "py" | "pyi" => "py",
            "go" => "go", "c" | "h" => "c", "cpp" | "cc" | "cxx" | "hpp" | "hxx" => "cpp",
            "cs" => "csharp", "php" => "php", "java" => "java", "kt" | "kts" => "kotlin",
            "swift" => "swift", "dart" => "dart", "zig" => "zig", "scala" => "scala",
            "rb" => "ruby", "lua" => "lua", "sh" | "bash" | "zsh" | "fish" => "sh",
            "ps1" => "ps1", "sql" => "sql", "toml" => "toml", "json" | "jsonc" => "json",
            "yaml" | "yml" => "yaml", "html" | "htm" => "html", "xml" | "svg" => "xml",
            "vue" => "vue", "svelte" => "svelte", "css" => "css", "scss" => "scss",
            "less" => "less", "md" | "mdx" => "md", _ => "",
        }
    }

    pub fn is_indent_sensitive(self, rel_path: &str) -> bool {
        let lower = rel_path.rsplit('/').next().unwrap_or(rel_path).to_ascii_lowercase();
        matches!(self, Language::Python | Language::Yaml)
            || lower == "makefile" || lower == "gnumakefile" || lower.ends_with(".mk")
            || lower.ends_with(".sass") || lower.ends_with(".pug") || lower.ends_with(".jade")
            || lower.ends_with(".haml") || lower.ends_with(".nim") || lower.ends_with(".coffee")
    }

    pub fn is_brace_lang(self) -> bool {
        matches!(
            self,
            Language::Rust | Language::Go | Language::C | Language::Cpp | Language::CSharp
                | Language::JavaScript | Language::TypeScript | Language::Php | Language::Java
                | Language::Kotlin | Language::Swift | Language::Dart | Language::Zig
                | Language::Scala | Language::Css | Language::Json
        )
    }

    /// Languages safe for aggressive newline joining (excludes Go ASI, Python, YAML, Shell, Markdown).
    pub fn supports_newline_collapse(self) -> bool {
        matches!(
            self,
            Language::Rust | Language::C | Language::Cpp | Language::CSharp
                | Language::JavaScript | Language::TypeScript | Language::Php
                | Language::Java | Language::Kotlin | Language::Dart | Language::Zig
                | Language::Css | Language::Json
        )
    }

    pub fn supports_punct_minify(self) -> bool {
        matches!(
            self,
            Language::Rust | Language::Go | Language::C | Language::Cpp | Language::CSharp
                | Language::JavaScript | Language::TypeScript | Language::Php
                | Language::Java | Language::Kotlin | Language::Swift | Language::Dart
                | Language::Zig | Language::Scala | Language::Css
        )
    }
}

pub fn truncate_chars(s: &str, max_chars: usize) -> (&str, bool) {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => (&s[..idx], true),
        None => (s, false),
    }
}

pub fn estimate_tokens(text: &str) -> usize {
    let bytes = text.as_bytes();
    let (mut i, len, mut tenths, mut at_line_start) = (0usize, bytes.len(), 0usize, true);
    while i < len {
        let b = bytes[i];
        if b == b'\n' { tenths += 6; at_line_start = true; i += 1; }
        else if b == b'\r' { i += 1; }
        else if at_line_start && (b == b' ' || b == b'\t') {
            if b == b' ' {
                let s = i; while i < len && bytes[i] == b' ' { i += 1; }
                let n = i - s;
                tenths += if n <= 4 { 10 } else { 10 + (n - 4) * 2 };
            } else {
                let s = i; while i < len && bytes[i] == b'\t' { i += 1; }
                let n = i - s;
                tenths += if n <= 2 { 8 + (n - 1) * 3 } else { 11 + (n - 2) * 3 };
            }
        } else {
            at_line_start = false;
            if b == b' ' || b == b'\t' {
                let s = i; while i < len && (bytes[i] == b' ' || bytes[i] == b'\t') { i += 1; }
                let n = i - s;
                tenths += if n == 1 { 1 } else { 1 + n * 2 };
            } else if b.is_ascii_alphanumeric() || b == b'_' {
                let s = i; while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
                tenths += ((i - s) * 26).div_ceil(10).max(5);
            } else if b < 0x80 { tenths += 5; i += 1; }
            else if b >= 0xC0 { tenths += 10; i += 1; }
            else { i += 1; }
        }
    }
    tenths.div_ceil(10)
}

// ---------- Language-aware string / literal / comment scanners ----------

pub(crate) fn scan_rust_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    if bytes.get(i) == Some(&b'b') { i += 1; }
    if bytes.get(i) != Some(&b'r') { return None; }
    i += 1;
    let mut hashes = 0usize;
    while bytes.get(i) == Some(&b'#') { hashes += 1; i += 1; }
    if bytes.get(i) != Some(&b'"') { return None; }
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut m = 0usize;
            while m < hashes && bytes.get(i + 1 + m) == Some(&b'#') { m += 1; }
            if m == hashes { return Some(i + 1 + hashes); }
        }
        i += 1;
    }
    Some(bytes.len())
}

pub(crate) fn scan_cpp_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.get(start) != Some(&b'R') || bytes.get(start + 1) != Some(&b'"') {
        return None;
    }
    let mut i = start + 2;
    let delim_start = i;
    while i < bytes.len() && bytes[i] != b'(' {
        if i - delim_start > 16 || matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | b')' | b'\\') {
            return None;
        }
        i += 1;
    }
    if i >= bytes.len() { return None; }
    let delim = &bytes[delim_start..i];
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b')'
            && i + 1 + delim.len() < bytes.len()
            && &bytes[i + 1..i + 1 + delim.len()] == delim
            && bytes[i + 1 + delim.len()] == b'"'
        {
            return Some(i + 2 + delim.len());
        }
        i += 1;
    }
    Some(bytes.len())
}

pub(crate) fn scan_csharp_raw_or_verbatim(bytes: &[u8], start: usize) -> Option<usize> {
    // Verbatim @"..." (escaped with "")
    if bytes.get(start) == Some(&b'@') && bytes.get(start + 1) == Some(&b'"') {
        let mut i = start + 2;
        while i < bytes.len() {
            if bytes[i] == b'"' {
                if bytes.get(i + 1) == Some(&b'"') { i += 2; continue; }
                return Some(i + 1);
            }
            i += 1;
        }
        return Some(bytes.len());
    }
    // Raw string """...""" (3+ quotes)
    if bytes.get(start) == Some(&b'"') && bytes.get(start + 1) == Some(&b'"') && bytes.get(start + 2) == Some(&b'"') {
        let mut q = 0usize;
        while bytes.get(start + q) == Some(&b'"') { q += 1; }
        let mut i = start + q;
        while i < bytes.len() {
            if bytes[i] == b'"' {
                let mut m = 0usize;
                while bytes.get(i + m) == Some(&b'"') { m += 1; }
                if m >= q { return Some(i + q); }
                i += m;
                continue;
            }
            i += 1;
        }
        return Some(bytes.len());
    }
    None
}

pub(crate) fn scan_rust_char_literal(s: &str, start: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    if bytes.get(start) != Some(&b'\'') { return None; }
    let mut chars = s[start + 1..].char_indices();
    let (_, ch) = chars.next()?;
    if ch == '\\' {
        for (off, c) in chars {
            if c == '\'' { return Some(start + 1 + off + 1); }
            if off > 12 || c == '\n' { return None; }
        }
        None
    } else if let Some((off, next_ch)) = chars.next() {
        if next_ch == '\'' { Some(start + 1 + off + 1) } else { None }
    } else {
        None
    }
}

pub(crate) fn scan_quoted_string(bytes: &[u8], start: usize, quote: u8, allow_escape: bool) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        let b = bytes[i];
        if allow_escape && b == b'\\' { i = (i + 2).min(bytes.len()); continue; }
        if b == quote { return i + 1; }
        i += 1;
    }
    bytes.len()
}

/// Scans JS/TS template literal handling nested `${ ... }`.
pub(crate) fn scan_js_template_string(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' { i = (i + 2).min(bytes.len()); continue; }
        if b == b'`' { return i + 1; }
        if b == b'$' && bytes.get(i + 1) == Some(&b'{') {
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                let c = bytes[i];
                if c == b'"' || c == b'\'' { i = scan_quoted_string(bytes, i, c, true); continue; }
                if c == b'`' { i = scan_js_template_string(bytes, i); continue; }
                if c == b'/' && bytes.get(i + 1) == Some(&b'/') {
                    while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
                    continue;
                }
                if c == b'/' && bytes.get(i + 1) == Some(&b'*') { i = scan_block_comment(bytes, i, false); continue; }
                if c == b'{' { depth += 1; }
                else if c == b'}' { depth -= 1; }
                i += 1;
            }
            continue;
        }
        i += 1;
    }
    bytes.len()
}

pub(crate) fn scan_php_heredoc(bytes: &[u8], start: usize) -> Option<usize> {
    if !bytes[start..].starts_with(b"<<<") { return None; }
    let mut i = start + 3;
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') { i += 1; }
    let quote = if matches!(bytes.get(i), Some(b'\'') | Some(b'"')) {
        let q = bytes[i]; i += 1; Some(q)
    } else { None };
    let label_start = i;
    while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') { i += 1; }
    if i == label_start { return None; }
    let label = &bytes[label_start..i];
    if let Some(q) = quote {
        if bytes.get(i) != Some(&q) { return None; }
        i += 1;
    }
    while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
    if i < bytes.len() { i += 1; }
    while i < bytes.len() {
        let line_start = i;
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') { i += 1; }
        if bytes[i..].starts_with(label) {
            let after = i + label.len();
            if bytes.get(after).is_none_or(|&c| matches!(c, b';' | b',' | b'\r' | b'\n' | b')' | b' ')) {
                return Some(after);
            }
        }
        i = line_start;
        while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
        if i < bytes.len() { i += 1; }
    }
    Some(bytes.len())
}

pub(crate) fn scan_block_comment(bytes: &[u8], start: usize, nested: bool) -> usize {
    let mut i = start + 2;
    let mut depth = 1usize;
    while i < bytes.len() {
        if nested && bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            depth += 1; i += 2; continue;
        }
        if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
            depth -= 1; i += 2;
            if depth == 0 { return i; }
            continue;
        }
        i += 1;
    }
    bytes.len()
}

/// Scans any string literal for `lang` starting at `bytes[i]`, returning `Some(end)` if matched.
pub(crate) fn try_scan_string(content: &str, i: usize, lang: Language) -> Option<usize> {
    let bytes = content.as_bytes();
    let b = *bytes.get(i)?;
    let prev_word = i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');

    match lang {
        Language::Rust => {
            if !prev_word && (b == b'r' || b == b'b') {
                if let Some(end) = scan_rust_raw_string(bytes, i) { return Some(end); }
            }
            if b == b'"' { return Some(scan_quoted_string(bytes, i, b'"', true)); }
            if b == b'\'' { return scan_rust_char_literal(content, i); }
        }
        Language::Cpp => {
            if !prev_word && b == b'R' {
                if let Some(end) = scan_cpp_raw_string(bytes, i) { return Some(end); }
            }
            if b == b'"' || b == b'\'' { return Some(scan_quoted_string(bytes, i, b, true)); }
        }
        Language::CSharp => {
            if b == b'@' || (b == b'"' && bytes.get(i + 1) == Some(&b'"') && bytes.get(i + 2) == Some(&b'"')) {
                if let Some(end) = scan_csharp_raw_or_verbatim(bytes, i) { return Some(end); }
            }
            if b == b'"' || b == b'\'' { return Some(scan_quoted_string(bytes, i, b, true)); }
        }
        Language::JavaScript | Language::TypeScript => {
            if b == b'`' { return Some(scan_js_template_string(bytes, i)); }
            if b == b'"' || b == b'\'' { return Some(scan_quoted_string(bytes, i, b, true)); }
        }
        Language::Go => {
            if b == b'`' { return Some(scan_quoted_string(bytes, i, b'`', false)); }
            if b == b'"' || b == b'\'' { return Some(scan_quoted_string(bytes, i, b, true)); }
        }
        Language::Php => {
            if b == b'<' { if let Some(end) = scan_php_heredoc(bytes, i) { return Some(end); } }
            if b == b'"' || b == b'\'' { return Some(scan_quoted_string(bytes, i, b, true)); }
        }
        Language::Python => {
            if (b == b'"' || b == b'\'') && bytes.get(i + 1) == Some(&b) && bytes.get(i + 2) == Some(&b) {
                let mut j = i + 3;
                while j < bytes.len() {
                    if bytes[j] == b'\\' { j = (j + 2).min(bytes.len()); continue; }
                    if bytes[j] == b && bytes.get(j + 1) == Some(&b) && bytes.get(j + 2) == Some(&b) {
                        return Some(j + 3);
                    }
                    j += 1;
                }
                return Some(bytes.len());
            }
            if b == b'"' || b == b'\'' { return Some(scan_quoted_string(bytes, i, b, true)); }
        }
        _ => {
            if b == b'"' || b == b'\'' { return Some(scan_quoted_string(bytes, i, b, true)); }
        }
    }
    None
}

pub(crate) fn find_matching_brace(content: &str, open_idx: usize, lang: Language) -> usize {
    let bytes = content.as_bytes();
    let mut i = open_idx;
    let mut depth = 0usize;
    let is_rust = lang == Language::Rust;

    while i < bytes.len() {
        if let Some(end) = try_scan_string(content, i, lang) { i = end; continue; }
        let b = bytes[i];
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i = scan_block_comment(bytes, i, is_rust);
            continue;
        }
        if lang == Language::Php && b == b'#' && bytes.get(i + 1) != Some(&b'[') {
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            continue;
        }
        if b == b'{' { depth += 1; }
        else if b == b'}' {
            depth = depth.saturating_sub(1);
            if depth == 0 { return i + 1; }
        }
        i += 1;
    }
    bytes.len()
}

pub(crate) fn find_tag_start(haystack: &str, needle: &str) -> Option<usize> {
    let (h, n) = (haystack.as_bytes(), needle.as_bytes());
    if n.len() > h.len() { return None; }
    (0..=(h.len() - n.len())).find(|&i| h[i..i + n.len()].eq_ignore_ascii_case(n))
}

// ---------- Comment stripping ----------

pub fn strip_comments(content: &str, lang: Language, keep_docs: bool) -> String {
    match lang {
        Language::Rust | Language::Go | Language::C | Language::Cpp | Language::CSharp
        | Language::JavaScript | Language::TypeScript | Language::Php | Language::Java
        | Language::Kotlin | Language::Swift | Language::Dart | Language::Zig | Language::Scala
        | Language::Css => strip_slash_comments(content, lang, keep_docs),
        Language::Python => strip_python_comments(content, keep_docs),
        Language::Shell | Language::Ruby | Language::Toml | Language::Yaml => strip_hash_comments(content, false),
        Language::Ini => strip_hash_comments(content, true),
        Language::Sql => strip_sql_comments(content),
        Language::Lua => strip_lua_comments(content),
        Language::Markup | Language::Markdown => strip_html_comments(content),
        Language::Sfc => strip_sfc_comments(content, keep_docs),
        Language::Json | Language::Plain => content.to_string(),
    }
}

fn strip_slash_comments(content: &str, lang: Language, keep_docs: bool) -> String {
    let bytes = content.as_bytes();
    let is_rust = lang == Language::Rust;
    let is_php = lang == Language::Php;
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;

    while i < bytes.len() {
        if let Some(end) = try_scan_string(content, i, lang) {
            out.extend_from_slice(&bytes[i..end]);
            i = end;
            continue;
        }
        let b = bytes[i];
        // PHP `#` line comment — NEVER strip PHP 8 `#[Attribute]`!
        if is_php && b == b'#' && bytes.get(i + 1) != Some(&b'[') {
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            let is_doc = matches!(bytes.get(i + 2), Some(b'/') | Some(b'!'))
                && bytes.get(i + 3) != Some(&b'/');
            if keep_docs && is_doc {
                let s = i;
                while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
                out.extend_from_slice(&bytes[s..i]);
            } else {
                while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            }
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let is_doc = matches!(bytes.get(i + 2), Some(b'*') | Some(b'!'))
                && bytes.get(i + 3) != Some(&b'/');
            let end = scan_block_comment(bytes, i, is_rust);
            if keep_docs && is_doc {
                out.extend_from_slice(&bytes[i..end]);
            } else {
                let prev_nl = out.last().is_none_or(|&c| c == b'\n');
                let next_nl = bytes.get(end).is_none_or(|&c| c == b'\n' || c == b'\r');
                if !prev_nl && !next_nl { out.push(b' '); }
            }
            i = end;
            continue;
        }
        out.push(b);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| content.to_string())
}

fn strip_python_comments(content: &str, keep_docs: bool) -> String {
    let bytes = content.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    let mut at_stmt_start = true;

    while i < bytes.len() {
        let b = bytes[i];
        if (b == b'"' || b == b'\'') && bytes.get(i + 1) == Some(&b) && bytes.get(i + 2) == Some(&b) {
            let end = try_scan_string(content, i, Language::Python).unwrap_or(bytes.len());
            // Optionally drop standalone docstrings (statement-level triple-quoted strings)
            let after_ws = bytes[end..].iter().copied().find(|&c| c != b' ' && c != b'\t' && c != b'\r');
            let is_standalone = at_stmt_start && matches!(after_ws, None | Some(b'\n') | Some(b'#'));
            if !keep_docs && is_standalone {
                // Trim indent already pushed on current line
                while out.last().is_some_and(|&c| c == b' ' || c == b'\t') { out.pop(); }
                i = end;
                if bytes.get(i) == Some(&b'\r') { i += 1; }
                if bytes.get(i) == Some(&b'\n') { i += 1; }
                at_stmt_start = true;
                continue;
            }
            out.extend_from_slice(&bytes[i..end]);
            i = end;
            at_stmt_start = false;
            continue;
        }
        if b == b'"' || b == b'\'' {
            let end = scan_quoted_string(bytes, i, b, true);
            out.extend_from_slice(&bytes[i..end]);
            i = end;
            at_stmt_start = false;
            continue;
        }
        if b == b'#' {
            if i == 0 && bytes.get(1) == Some(&b'!') {
                while i < bytes.len() && bytes[i] != b'\n' { out.push(bytes[i]); i += 1; }
                continue;
            }
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            continue;
        }
        if b == b'\n' { at_stmt_start = true; }
        else if b != b' ' && b != b'\t' && b != b'\r' { at_stmt_start = false; }
        out.push(b);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| content.to_string())
}

fn strip_hash_comments(content: &str, also_semicolon: bool) -> String {
    let bytes = content.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' || b == b'\'' {
            let end = scan_quoted_string(bytes, i, b, b == b'"');
            out.extend_from_slice(&bytes[i..end]);
            i = end;
            continue;
        }
        if b == b'#' || (also_semicolon && b == b';') {
            if i == 0 && b == b'#' && bytes.get(1) == Some(&b'!') {
                while i < bytes.len() && bytes[i] != b'\n' { out.push(bytes[i]); i += 1; }
                continue;
            }
            if i == 0 || matches!(bytes[i - 1], b'\n' | b'\r' | b' ' | b'\t') {
                while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
                continue;
            }
        }
        out.push(b);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| content.to_string())
}

fn strip_sql_comments(content: &str) -> String {
    let bytes = content.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\'' || b == b'"' {
            let end = scan_quoted_string(bytes, i, b, true);
            out.extend_from_slice(&bytes[i..end]);
            i = end;
            continue;
        }
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i = scan_block_comment(bytes, i, false);
            continue;
        }
        out.push(b);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| content.to_string())
}

fn strip_lua_comments(content: &str) -> String {
    let bytes = content.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' || b == b'\'' {
            let end = scan_quoted_string(bytes, i, b, true);
            out.extend_from_slice(&bytes[i..end]);
            i = end;
            continue;
        }
        if b == b'-' && bytes.get(i + 1) == Some(&b'-') {
            if bytes.get(i + 2) == Some(&b'[') && bytes.get(i + 3) == Some(&b'[') {
                i += 4;
                while i < bytes.len() {
                    if bytes[i] == b']' && bytes.get(i + 1) == Some(&b']') { i += 2; break; }
                    i += 1;
                }
            } else {
                while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
            }
            continue;
        }
        out.push(b);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| content.to_string())
}

fn strip_html_comments(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 4..];
        if let Some(end) = after.find("-->") { rest = &after[end + 3..]; }
        else { return out; }
    }
    out.push_str(rest);
    out
}

fn strip_sfc_comments(content: &str, keep_docs: bool) -> String {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while !rest.is_empty() {
        let ns = find_tag_start(rest, "<script");
        let st = find_tag_start(rest, "<style");
        let chosen = match (ns, st) {
            (Some(a), Some(b)) => Some(if a <= b { (a, true) } else { (b, false) }),
            (Some(a), None) => Some((a, true)),
            (None, Some(b)) => Some((b, false)),
            (None, None) => None,
        };
        let Some((pos, is_script)) = chosen else {
            out.push_str(&strip_html_comments(rest));
            break;
        };
        out.push_str(&strip_html_comments(&rest[..pos]));
        let after = &rest[pos..];
        let Some(open_end) = after.find('>') else { out.push_str(after); break; };
        out.push_str(&after[..=open_end]);
        let body_start = &after[open_end + 1..];
        let close_tag = if is_script { "</script>" } else { "</style>" };
        let lang = if is_script { Language::TypeScript } else { Language::Css };
        let Some(close_pos) = find_tag_start(body_start, close_tag) else {
            out.push_str(&strip_comments(body_start, lang, keep_docs));
            break;
        };
        out.push_str(&strip_comments(&body_start[..close_pos], lang, keep_docs));
        out.push_str(&body_start[close_pos..close_pos + close_tag.len()]);
        rest = &body_start[close_pos + close_tag.len()..];
    }
    out
}

// ---------- Language-aware test stripping ----------

pub fn strip_tests_lang(content: &str, lang: Language) -> String {
    match lang {
        Language::Rust => strip_rust_test_blocks(content),
        Language::Go => strip_brace_prefixed_blocks(content, lang, |t| {
            t.starts_with("func Test") || t.starts_with("func Benchmark")
                || t.starts_with("func Fuzz") || t.starts_with("func Example")
        }),
        Language::Cpp | Language::C => strip_brace_prefixed_blocks(content, lang, |t| {
            t.starts_with("TEST(") || t.starts_with("TEST_F(")
                || t.starts_with("TEST_P(") || t.starts_with("TEST_CASE(")
        }),
        Language::CSharp => strip_csharp_tests(content),
        Language::Php => strip_brace_prefixed_blocks(content, lang, |t| {
            (t.contains("function test") && t.contains('('))
                || t.starts_with("#[Test")
        }),
        Language::JavaScript | Language::TypeScript => strip_js_tests(content),
        Language::Python => strip_python_tests(content),
        _ => content.to_string(),
    }
}

pub fn strip_rust_test_blocks(content: &str) -> String {
    let bytes = content.as_bytes();
    let mut out = String::with_capacity(content.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let ls = i;
        while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
        let le = i;
        if i < bytes.len() { i += 1; }
        let line = &content[ls..le];
        let trimmed = line.trim();
        let is_cfg_test = (trimmed.starts_with("#[cfg(") && trimmed.contains("test")
            && !trimmed.contains("not(test") && !trimmed.contains("not( test"))
            || trimmed == "#[test]"
            || trimmed.starts_with("#[tokio::test")
            || trimmed.starts_with("#[async_std::test");

        if is_cfg_test {
            let mut j = i;
            let mut skipped_to = None;
            while j < bytes.len() {
                if let Some(end) = try_scan_string(content, j, Language::Rust) { j = end; continue; }
                let b = bytes[j];
                if matches!(b, b' ' | b'\t' | b'\n' | b'\r') { j += 1; continue; }
                if b == b'#' { while j < bytes.len() && bytes[j] != b'\n' { j += 1; } continue; }
                if b == b'/' && bytes.get(j + 1) == Some(&b'/') {
                    while j < bytes.len() && bytes[j] != b'\n' { j += 1; } continue;
                }
                if b == b'/' && bytes.get(j + 1) == Some(&b'*') { j = scan_block_comment(bytes, j, true); continue; }
                if b == b';' { skipped_to = Some(j + 1); break; }
                if b == b'{' { skipped_to = Some(find_matching_brace(content, j, Language::Rust)); break; }
                j += 1;
            }
            if let Some(end) = skipped_to { i = end; continue; }
        }
        out.push_str(line);
        if le < bytes.len() { out.push('\n'); }
    }
    out
}

fn strip_brace_prefixed_blocks<F: Fn(&str) -> bool>(content: &str, lang: Language, pred: F) -> String {
    let bytes = content.as_bytes();
    let mut out = String::with_capacity(content.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let ls = i;
        while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
        let le = i;
        if i < bytes.len() { i += 1; }
        let line = &content[ls..le];
        if pred(line.trim()) {
            if let Some(brace_off) = line.find('{') {
                i = find_matching_brace(content, ls + brace_off, lang);
                continue;
            }
            // Brace may appear on next line
            let mut j = i;
            let mut skip = None;
            while j < bytes.len() {
                let b = bytes[j];
                if matches!(b, b' ' | b'\t' | b'\r' | b'\n') { j += 1; continue; }
                if b == b'{' { skip = Some(find_matching_brace(content, j, lang)); break; }
                if b == b';' { skip = Some(j + 1); break; }
                if b == b'#' { while j < bytes.len() && bytes[j] != b'\n' { j += 1; } continue; }
                j += 1;
            }
            if let Some(end) = skip { i = end; continue; }
        }
        out.push_str(line);
        if le < bytes.len() { out.push('\n'); }
    }
    out
}

fn strip_csharp_tests(content: &str) -> String {
    strip_brace_prefixed_blocks(content, Language::CSharp, |t| {
        t.starts_with("[Test") || t.starts_with("[Fact") || t.starts_with("[Theory")
    })
}

fn strip_js_tests(content: &str) -> String {
    let bytes = content.as_bytes();
    let mut out = String::with_capacity(content.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let ls = i;
        while i < bytes.len() && bytes[i] != b'\n' { i += 1; }
        let le = i;
        if i < bytes.len() { i += 1; }
        let line = &content[ls..le];
        let t = line.trim();
        let is_test = t.starts_with("describe(") || t.starts_with("describe.")
            || t.starts_with("it(") || t.starts_with("it.")
            || t.starts_with("test(") || t.starts_with("test.");
        if is_test {
            if let Some(paren_off) = line.find('(') {
                let mut j = ls + paren_off;
                let mut depth = 0usize;
                while j < bytes.len() {
                    if let Some(end) = try_scan_string(content, j, Language::TypeScript) { j = end; continue; }
                    let b = bytes[j];
                    if b == b'(' { depth += 1; }
                    else if b == b')' {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            j += 1;
                            if bytes.get(j) == Some(&b';') { j += 1; }
                            break;
                        }
                    }
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        out.push_str(line);
        if le < bytes.len() { out.push('\n'); }
    }
    out
}

fn strip_python_tests(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut skip_indent_gt: Option<usize> = None;
    for line in content.lines() {
        let t = line.trim();
        let indent = line.bytes().take_while(|&b| b == b' ' || b == b'\t').count();
        if let Some(si) = skip_indent_gt {
            if t.is_empty() || indent > si { continue; }
            skip_indent_gt = None;
        }
        if t.starts_with("def test_") || t.starts_with("async def test_") || t.starts_with("class Test") {
            skip_indent_gt = Some(indent);
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

// ---------- Imports & debug logs ----------

pub fn strip_imports(content: &str, lang: Language) -> String {
    let mut out = String::with_capacity(content.len());
    let mut skipping_semi = false;
    let mut skipping_paren = false;
    let mut paren_depth: i32 = 0;

    for line in content.lines() {
        let t = line.trim();
        if skipping_semi {
            if t.contains(';') { skipping_semi = false; }
            continue;
        }
        if skipping_paren {
            paren_depth += t.chars().map(|c| match c { '(' => 1, ')' => -1, _ => 0 }).sum::<i32>();
            if paren_depth <= 0 { skipping_paren = false; paren_depth = 0; }
            continue;
        }
        let drop = match lang {
            Language::Rust => {
                if t.starts_with("use ") || t.starts_with("extern crate ") {
                    if !t.contains(';') { skipping_semi = true; }
                    true
                } else { false }
            }
            Language::TypeScript | Language::JavaScript => {
                if t.starts_with("import ") && !t.starts_with("import(") && !t.starts_with("import.") {
                    if !t.ends_with(';') && !t.contains(" from ") && !t.ends_with(['\'', '"']) {
                        skipping_semi = true;
                    }
                    true
                } else { false }
            }
            Language::Python => {
                if t.starts_with("import ") || t.starts_with("from ") {
                    let d: i32 = t.chars().map(|c| match c { '(' => 1, ')' => -1, _ => 0 }).sum();
                    if d > 0 { skipping_paren = true; paren_depth = d; }
                    true
                } else { false }
            }
            Language::Go => {
                if t == "import (" { skipping_paren = true; paren_depth = 1; true }
                else { t.starts_with("import \"") || t.starts_with("import ") }
            }
            Language::C | Language::Cpp => t.starts_with("#include "),
            Language::CSharp => t.starts_with("using ") && !t.contains('('),
            Language::Php => t.starts_with("use ") && !t.contains("function"),
            Language::Java | Language::Kotlin | Language::Scala | Language::Dart | Language::Swift => {
                t.starts_with("import ")
            }
            _ => false,
        };
        if !drop { out.push_str(line); out.push('\n'); }
    }
    out
}

pub fn strip_debug_logs(content: &str, lang: Language) -> String {
    let mut out = String::with_capacity(content.len());
    for line in content.lines() {
        let t = line.trim();
        let is_dbg = match lang {
            Language::JavaScript | Language::TypeScript => {
                t.starts_with("console.log(") || t.starts_with("console.debug(") || t.starts_with("console.trace(")
            }
            Language::Rust => {
                t.starts_with("dbg!(") || t.starts_with("log::trace!(") || t.starts_with("log::debug!(")
                    || t.starts_with("tracing::trace!(") || t.starts_with("tracing::debug!(")
            }
            Language::Python => {
                t.starts_with("logging.debug(") || t.starts_with("logger.debug(")
            }
            Language::Go => {
                t.starts_with("log.Printf(") || t.starts_with("log.Println(")
            }
            Language::Php => {
                t.starts_with("var_dump(") || t.starts_with("error_log(")
            }
            Language::CSharp => {
                t.starts_with("Debug.WriteLine(") || t.starts_with("Trace.WriteLine(")
            }
            _ => false,
        };
        if !is_dbg { out.push_str(line); out.push('\n'); }
    }
    out
}

// ---------- Literal folding & array collapsing ----------

pub fn fold_long_literals(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let bytes = content.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'd' && content[i..].starts_with("data:") {
            if let Some(rel) = content[i..].find(";base64,") {
                if rel < 64 {
                    let pe = i + rel + 8;
                    let mut j = pe;
                    while j < bytes.len()
                        && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'+' | b'/' | b'=' | b'-' | b'_'))
                    { j += 1; }
                    if j - pe > 64 {
                        out.push_str(&content[i..pe]);
                        out.push_str(&format!("[...{}c]", j - pe));
                        i = j;
                        continue;
                    }
                }
            }
        }
        let b = bytes[i];
        if b == b'"' || b == b'\'' {
            let is_svg_d = i >= 2 && bytes[i - 1] == b'=' && matches!(bytes[i - 2], b'd' | b'D');
            let end = scan_quoted_string(bytes, i, b, true);
            if end > i + 2 {
                let inner = &content[i + 1..end - 1];
                let n = inner.len();
                let single_blob = n > 180 && !inner.contains([' ', '\n', '/']);
                let svg_path = is_svg_d && n > 100
                    && inner.bytes().all(|c| c.is_ascii_digit() || b"MmLlHhVvCcSsQqTtAaZz., -+\n\reE".contains(&c));
                if single_blob || svg_path {
                    out.push(b as char);
                    out.push_str(&format!("[...{n}c]"));
                    out.push(b as char);
                    i = end;
                    continue;
                }
            }
            out.push_str(&content[i..end]);
            i = end;
            continue;
        }
        let ch = content[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Folds long pure-literal arrays like `[0, 1, 2, ..., 255]` -> `[0,1,2,...+252]`.
pub fn collapse_arrays(content: &str, lang: Language) -> String {
    let bytes = content.as_bytes();
    let mut out = String::with_capacity(content.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if let Some(end) = try_scan_string(content, i, lang) {
            out.push_str(&content[i..end]);
            i = end;
            continue;
        }
        let b = bytes[i];
        if b == b'[' {
            // Find matching ']' with no nested `{}` or statements
            let mut j = i + 1;
            let mut depth = 1usize;
            let mut simple = true;
            while j < bytes.len() && depth > 0 {
                if let Some(end) = try_scan_string(content, j, lang) {
                    if end - j > 48 { simple = false; break; }
                    j = end; continue;
                }
                match bytes[j] {
                    b'[' => depth += 1,
                    b']' => depth -= 1,
                    b'{' | b'}' | b';' => { simple = false; break; }
                    _ => {}
                }
                j += 1;
            }
            if simple && depth == 0 && j - i > 140 {
                let inner = &content[i + 1..j - 1];
                let items: Vec<&str> = inner.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
                let all_literals = items.len() >= 16 && items.iter().all(|it| {
                    it.len() <= 32
                        && (it.bytes().next().is_some_and(|c| c.is_ascii_digit() || c == b'-' || c == b'"' || c == b'\'')
                            || matches!(*it, "true" | "false" | "null" | "None"))
                });
                if all_literals {
                    out.push('[');
                    out.push_str(&items[..3].join(","));
                    out.push_str(&format!(",...+{}]", items.len() - 3));
                    i = j;
                    continue;
                }
            }
        }
        let ch = content[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

// ---------- Heavy compression passes ----------

pub fn minify_json(content: &str) -> String {
    let bytes = content.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            let end = scan_quoted_string(bytes, i, b'"', true);
            out.push_str(&content[i..end]);
            i = end;
            continue;
        }
        if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
            i += 1;
            continue;
        }
        let ch = content[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn minify_markup_css(content: &str, lang: Language) -> String {
    if lang == Language::Css {
        let mut out = String::with_capacity(content.len());
        let bytes = content.as_bytes();
        let mut i = 0usize;
        let mut in_calc = 0usize;
        while i < bytes.len() {
            if let Some(end) = try_scan_string(content, i, Language::Css) {
                out.push_str(&content[i..end]);
                i = end;
                continue;
            }
            if content[i..].starts_with("calc(") {
                in_calc += 1;
                out.push_str("calc(");
                i += 5;
                continue;
            }
            let b = bytes[i];
            if b == b'(' && in_calc > 0 { in_calc += 1; }
            else if b == b')' && in_calc > 0 { in_calc -= 1; }

            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\r' | b'\n') { i += 1; }
                let prev = out.bytes().last();
                let next = bytes.get(i).copied();
                let drop = in_calc == 0 && (
                    prev.is_some_and(|p| matches!(p, b'{' | b'}' | b';' | b':' | b',' | b'>' | b'('))
                    || next.is_some_and(|n| matches!(n, b'{' | b'}' | b';' | b':' | b',' | b'>' | b')'))
                );
                if !drop && !out.is_empty() && next.is_some() { out.push(' '); }
                continue;
            }
            let ch = content[i..].chars().next().unwrap_or('\0');
            out.push(ch);
            i += ch.len_utf8();
        }
        return out;
    }

    // HTML / XML / SVG: collapse inter-tag whitespace (preserve <pre>/<textarea>/<script>)
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    while !rest.is_empty() {
        let next_pre = find_tag_start(rest, "<pre");
        let next_ta = find_tag_start(rest, "<textarea");
        let next_sc = find_tag_start(rest, "<script");
        let earliest = [
            next_pre.map(|p| (p, "</pre>")),
            next_ta.map(|p| (p, "</textarea>")),
            next_sc.map(|p| (p, "</script>")),
        ]
        .into_iter()
        .flatten()
        .min_by_key(|x| x.0);

        let chunk = earliest.map_or(rest, |(p, _)| &rest[..p]);
        collapse_markup_chunk(chunk, &mut out);

        let Some((pos, close)) = earliest else { break; };
        let after = &rest[pos..];
        let end_rel = find_tag_start(after, close)
            .map_or(after.len(), |c| c + close.len());
        out.push_str(&after[..end_rel]);
        rest = &after[end_rel..];
    }
    out
}

fn collapse_markup_chunk(chunk: &str, out: &mut String) {
    let mut prev_ws = false;
    let mut last_gt = out.ends_with('>');
    for ch in chunk.chars() {
        if ch.is_whitespace() {
            prev_ws = true;
            continue;
        }
        if prev_ws && !(last_gt && ch == '<') && !out.is_empty() {
            out.push(' ');
        }
        prev_ws = false;
        last_gt = ch == '>';
        out.push(ch);
    }
}

/// Safely removes redundant spaces around punctuation & operators outside strings/comments/preprocessor.
pub fn minify_punctuation(content: &str, lang: Language) -> String {
    if !lang.supports_punct_minify() {
        return content.to_string();
    }
    if lang == Language::Css {
        return minify_markup_css(content, Language::Css);
    }
    let is_c_like = matches!(lang, Language::C | Language::Cpp);
    let is_rust = lang == Language::Rust;
    let is_php = lang == Language::Php;
    let mut out = String::with_capacity(content.len());

    for raw_line in content.lines() {
        let trimmed = raw_line.trim_start();
        // Preserve C/C++ preprocessor lines verbatim (`#define F (x)` vs `#define F(x)`)!
        if is_c_like && trimmed.starts_with('#') {
            out.push_str(raw_line);
            out.push('\n');
            continue;
        }
        // Preserve leading indentation (handled by IndentMode pass separately)
        let indent_len = raw_line.len() - trimmed.len();
        out.push_str(&raw_line[..indent_len]);

        let bytes = trimmed.as_bytes();
        let mut i = 0usize;
        let mut pending_space = false;

        while i < bytes.len() {
            if let Some(end) = try_scan_string(trimmed, i, lang) {
                if pending_space {
                    let next_b = bytes[i];
                    if needs_space(out.bytes().last(), Some(next_b), is_php) {
                        out.push(' ');
                    }
                    pending_space = false;
                }
                out.push_str(&trimmed[i..end]);
                i = end;
                continue;
            }
            let b = bytes[i];
            if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
                if pending_space { out.push(' '); }
                out.push_str(&trimmed[i..]);
                break;
            }
            if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
                let end = scan_block_comment(bytes, i, is_rust);
                if pending_space { out.push(' '); pending_space = false; }
                out.push_str(&trimmed[i..end]);
                i = end;
                continue;
            }
            if is_php && b == b'#' && bytes.get(i + 1) != Some(&b'[') {
                if pending_space { out.push(' '); }
                out.push_str(&trimmed[i..]);
                break;
            }
            if b == b' ' || b == b'\t' {
                pending_space = true;
                i += 1;
                continue;
            }
            if pending_space {
                if needs_space(out.bytes().last(), Some(b), is_php) {
                    out.push(' ');
                }
                pending_space = false;
            }
            let ch = trimmed[i..].chars().next().unwrap_or('\0');
            out.push(ch);
            i += ch.len_utf8();
        }
        out.push('\n');
    }
    while out.ends_with('\n') { out.pop(); }
    out
}

fn needs_space(prev: Option<u8>, next: Option<u8>, is_php: bool) -> bool {
    let (Some(p), Some(n)) = (prev, next) else { return false; };
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    if is_word(p) && is_word(n) { return true; }
    // Prevent token merging hazards (`a + +b`, `a - -b`, `a / *b`, `a < -b`, PHP `1 . 2`)
    if (p == b'+' && n == b'+') || (p == b'-' && n == b'-')
        || (p == b'/' && matches!(n, b'*' | b'/'))
        || (p == b'<' && n == b'-')
        || (p == b'-' && n == b'>')
        || (p == b'=' && n == b'>')
        || (p == b'<' && n == b'<')
        || (is_php && ((p == b'.' && n.is_ascii_digit()) || (p.is_ascii_digit() && n == b'.')))
    {
        return true;
    }
    // Keep spaces before opening quotes/words only when syntax benefits? No, dropping around punct is fine.
    let punct_tight = |c: u8| matches!(
        c, b'(' | b')' | b'{' | b'}' | b'[' | b']' | b',' | b';' | b':' | b'=' | b'?'
            | b'+' | b'-' | b'*' | b'/' | b'%' | b'&' | b'|' | b'^' | b'!' | b'<' | b'>' | b'~'
    );
    !(punct_tight(p) || punct_tight(n))
}

/// Joins consecutive lines for safe brace languages up to soft width 220 chars.
pub fn collapse_newlines(content: &str, lang: Language) -> String {
    if !lang.supports_newline_collapse() {
        return content.to_string();
    }
    let is_c_like = matches!(lang, Language::C | Language::Cpp);
    let mut out = String::with_capacity(content.len());
    let mut cur_len = 0usize;
    let mut prev_ended_with_comment = false;
    let mut prev_was_preproc = false;

    for raw in content.lines() {
        let t = raw.trim();
        if t.is_empty() { continue; }
        let is_preproc = is_c_like && t.starts_with('#');
        let has_line_comment = has_unquoted_line_comment(t, lang);

        let must_break = out.is_empty()
            || is_preproc
            || prev_was_preproc
            || prev_ended_with_comment
            || cur_len + t.len() > 220;

        if must_break {
            if !out.is_empty() { out.push('\n'); }
            out.push_str(t);
            cur_len = t.len();
        } else {
            let last_b = out.bytes().last();
            let first_b = t.bytes().next();
            let need_sp = !matches!(last_b, Some(b';' | b'{' | b'}' | b',' | b'(' | b'['))
                && !matches!(first_b, Some(b'}' | b')' | b']' | b';' | b','));
            if need_sp {
                out.push(' ');
                cur_len += 1;
            }
            out.push_str(t);
            cur_len += t.len();
        }

        prev_ended_with_comment = has_line_comment;
        prev_was_preproc = is_preproc;
    }
    out
}

fn has_unquoted_line_comment(line: &str, lang: Language) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if let Some(end) = try_scan_string(line, i, lang) { i = end; continue; }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') { return true; }
        if lang == Language::Php && bytes[i] == b'#' && bytes.get(i + 1) != Some(&b'[') { return true; }
        i += 1;
    }
    false
}

pub fn extract_leading_header_hash(content: &str, lang: Language) -> Option<(usize, String)> {
    let bytes = content.as_bytes();
    let mut i = 0usize;
    if content.starts_with("#!") {
        if let Some(nl) = content.find('\n') { i = nl + 1; } else { return None; }
    }
    let start = i;
    let mut comment_lines = 0usize;
    let mut found_block = false;
    while i < bytes.len() {
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\r') { i += 1; }
        if i >= bytes.len() { break; }
        if bytes[i] == b'\n' { i += 1; continue; }
        let rest = &content[i..];
        let matched = match lang {
            Language::Rust | Language::Go | Language::C | Language::Cpp | Language::CSharp
            | Language::JavaScript | Language::TypeScript | Language::Php | Language::Java
            | Language::Kotlin | Language::Swift | Language::Dart | Language::Zig | Language::Scala
            | Language::Css => {
                if rest.starts_with("//") && !rest.starts_with("///") && !rest.starts_with("//!") {
                    i = rest.find('\n').map_or(bytes.len(), |n| i + n + 1);
                    comment_lines += 1; true
                } else if rest.starts_with("/*") && !rest.starts_with("/**") && !rest.starts_with("/*!") {
                    let end = scan_block_comment(bytes, i, lang == Language::Rust);
                    found_block = true;
                    comment_lines += content[i..end].lines().count();
                    i = end; true
                } else { false }
            }
            Language::Python | Language::Shell | Language::Ruby | Language::Toml | Language::Yaml => {
                if rest.starts_with('#') {
                    i = rest.find('\n').map_or(bytes.len(), |n| i + n + 1);
                    comment_lines += 1; true
                } else { false }
            }
            _ => false,
        };
        if !matched { break; }
    }
    let header = content[start..i].trim();
    let lower = header.to_ascii_lowercase();
    if (comment_lines >= 3 || (found_block && header.len() >= 100))
        && header.len() >= 80
        && (lower.contains("copyright") || lower.contains("license") || lower.contains("spdx-")
            || lower.contains("all rights reserved") || lower.contains("mit ") || lower.contains("apache "))
    {
        let mut h = Sha256::new();
        h.update(header.as_bytes());
        Some((i, format!("{:x}", h.finalize())))
    } else { None }
}

pub fn normalize_whitespace(
    content: &str,
    blank_mode: BlankLineMode,
    indent_mode: IndentMode,
    lang: Language,
    rel_path: &str,
) -> String {
    let indent_sensitive = lang.is_indent_sensitive(rel_path);
    let can_strip_indent = lang.is_brace_lang() && !indent_sensitive;
    let indent_unit = if matches!(indent_mode, IndentMode::Tab | IndentMode::TwoSpaces) && !indent_sensitive {
        detect_space_indent_unit(content)
    } else { 4 };

    let mut out = String::with_capacity(content.len());
    let mut blank_streak = 0usize;
    let mut wrote_any = false;
    for raw_line in content.lines() {
        let line = raw_line.trim_end_matches([' ', '\t', '\r']);
        if line.is_empty() {
            blank_streak += 1;
            match blank_mode {
                BlankLineMode::Keep => if wrote_any { out.push('\n'); },
                BlankLineMode::MaxOne => if wrote_any && blank_streak == 1 { out.push('\n'); },
                BlankLineMode::RemoveAll => {}
            }
            continue;
        }
        blank_streak = 0;
        wrote_any = true;
        match indent_mode {
            IndentMode::Keep => out.push_str(line),
            IndentMode::TwoSpaces if !indent_sensitive => {
                let sp = line.bytes().take_while(|&b| b == b' ').count();
                if sp >= 4 && indent_unit >= 4 {
                    out.extend(std::iter::repeat_n(' ', (sp / 4) * 2 + (sp % 4)));
                    out.push_str(&line[sp..]);
                } else { out.push_str(line); }
            }
            IndentMode::Tab if !indent_sensitive => {
                let sp = line.bytes().take_while(|&b| b == b' ').count();
                if sp >= indent_unit {
                    out.extend(std::iter::repeat_n('\t', sp / indent_unit));
                    out.extend(std::iter::repeat_n(' ', sp % indent_unit));
                    out.push_str(&line[sp..]);
                } else { out.push_str(line); }
            }
            IndentMode::StripBraceLangs if can_strip_indent => {
                out.push_str(line.trim_start_matches([' ', '\t']));
            }
            _ => out.push_str(line),
        }
        out.push('\n');
    }
    while out.ends_with('\n') { out.pop(); }
    out
}

fn detect_space_indent_unit(content: &str) -> usize {
    let (mut c2, mut c4) = (0usize, 0usize);
    for line in content.lines().take(200) {
        match line.bytes().take_while(|&b| b == b' ').count() {
            2 => c2 += 1,
            4 => c4 += 1,
            _ => {}
        }
    }
    if c2 > c4 * 2 && c2 >= 3 { 2 } else { 4 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn php_preserves_attributes_strips_hash_comments() {
        let src = "<?php\n#[Route('/api')]\n# comment\npublic function hi() {}\n";
        let out = strip_comments(src, Language::Php, false);
        assert!(out.contains("#[Route('/api')]"));
        assert!(!out.contains("comment"));
    }

    #[test]
    fn cpp_raw_string_and_preproc_safe() {
        let src = "#define MAX (10)\nconst char* s = R\"tag(a // b)tag\"; // drop\nint x = 1 + 2;\n";
        let c = strip_comments(src, Language::Cpp, false);
        assert!(c.contains("a // b"));
        assert!(!c.contains("drop"));
        let m = minify_punctuation(&c, Language::Cpp);
        assert!(m.contains("#define MAX (10)"));
        assert!(m.contains("int x=1+2;"));
    }

    #[test]
    fn css_calc_spaces_preserved() {
        let src = ".a { width: calc(100% - 20px); color: red; }";
        let out = minify_markup_css(src, Language::Css);
        assert!(out.contains("calc(100% - 20px)"));
        assert!(out.contains("color:red"));
    }
}