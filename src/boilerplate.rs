use crate::optimizer::{find_matching_brace, Language};

/// All language-specific code boilerplate strippers.
/// Every option defaults to `false` (strictly opt-in).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoilerplateOptions {
    pub divider_lines: bool,        // // ====, # ----, /* **** */
    pub cpp_include_guards: bool,   // #ifndef FOO_H / #define FOO_H / #endif
    pub go_err_checks: bool,        // if err != nil { return ..., err } -> if err!=nil{ret err}
    pub rust_trivial_impls: bool,   // impl Default/Debug/Display/From/Into/... -> compact stub
    pub rust_extern_crate: bool,    // extern crate foo;
    pub oop_getters_setters: bool,  // trivial getX()/setX()/isX() single-field methods
    pub oop_trivial_ctors: bool,    // empty or pure field-assign constructor / __construct
    pub php_strict_types: bool,     // declare(strict_types=1);
    pub js_directives_barrel: bool, // 'use strict'/'use client'/'use server' & barrel re-exports
    pub py_main_guard: bool,        // if __name__ == "__main__": ...
    pub py_trivial_init: bool,      // def __init__(self,...): self.x=x -> sig only
}

impl BoilerplateOptions {
    pub fn any_enabled(&self) -> bool {
        self.divider_lines
            || self.cpp_include_guards
            || self.go_err_checks
            || self.rust_trivial_impls
            || self.rust_extern_crate
            || self.oop_getters_setters
            || self.oop_trivial_ctors
            || self.php_strict_types
            || self.js_directives_barrel
            || self.py_main_guard
            || self.py_trivial_init
    }

    pub fn set_all(&mut self, v: bool) {
        *self = Self {
            divider_lines: v,
            cpp_include_guards: v,
            go_err_checks: v,
            rust_trivial_impls: v,
            rust_extern_crate: v,
            oop_getters_setters: v,
            oop_trivial_ctors: v,
            php_strict_types: v,
            js_directives_barrel: v,
            py_main_guard: v,
            py_trivial_init: v,
        };
    }

    pub fn load_key(&mut self, key: &str, val: &str) -> bool {
        let b = match val {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => return key.starts_with("bp."),
        };
        match key {
            "bp.dividers" => self.divider_lines = b,
            "bp.cpp_guards" => self.cpp_include_guards = b,
            "bp.go_err" => self.go_err_checks = b,
            "bp.rust_impls" => self.rust_trivial_impls = b,
            "bp.rust_extern" => self.rust_extern_crate = b,
            "bp.oop_gs" => self.oop_getters_setters = b,
            "bp.oop_ctor" => self.oop_trivial_ctors = b,
            "bp.php_strict" => self.php_strict_types = b,
            "bp.js_barrel" => self.js_directives_barrel = b,
            "bp.py_main" => self.py_main_guard = b,
            "bp.py_init" => self.py_trivial_init = b,
            _ => return false,
        }
        true
    }

    pub fn save_keys(&self, out: &mut String) {
        out.push_str(&format!(
            "bp.dividers={}\nbp.cpp_guards={}\nbp.go_err={}\nbp.rust_impls={}\n\
             bp.rust_extern={}\nbp.oop_gs={}\nbp.oop_ctor={}\nbp.php_strict={}\n\
             bp.js_barrel={}\nbp.py_main={}\nbp.py_init={}\n",
            self.divider_lines,
            self.cpp_include_guards,
            self.go_err_checks,
            self.rust_trivial_impls,
            self.rust_extern_crate,
            self.oop_getters_setters,
            self.oop_trivial_ctors,
            self.php_strict_types,
            self.js_directives_barrel,
            self.py_main_guard,
            self.py_trivial_init,
        ));
    }
}

pub fn strip_boilerplate(content: &str, lang: Language, bp: &BoilerplateOptions) -> String {
    if !bp.any_enabled() {
        return content.to_string();
    }
    let mut s = content.to_string();

    if bp.divider_lines {
        s = strip_divider_lines(&s);
    }

    match lang {
        Language::C | Language::Cpp => {
            if bp.cpp_include_guards {
                s = strip_cpp_include_guards(&s);
            }
            if bp.oop_getters_setters {
                s = strip_oop_getters_setters(&s, lang);
            }
            if bp.oop_trivial_ctors {
                s = strip_oop_trivial_ctors(&s, lang);
            }
        }
        Language::Go => {
            if bp.go_err_checks {
                s = fold_go_err_checks(&s);
            }
        }
        Language::Rust => {
            if bp.rust_extern_crate {
                s = strip_rust_extern_crate(&s);
            }
            if bp.rust_trivial_impls {
                s = fold_rust_trivial_impls(&s);
            }
        }
        Language::Php => {
            if bp.php_strict_types {
                s = strip_php_strict_types(&s);
            }
            if bp.oop_getters_setters {
                s = strip_oop_getters_setters(&s, lang);
            }
            if bp.oop_trivial_ctors {
                s = strip_oop_trivial_ctors(&s, lang);
            }
        }
        Language::JavaScript | Language::TypeScript => {
            if bp.js_directives_barrel {
                s = strip_js_directives_and_barrel(&s);
            }
            if bp.oop_getters_setters {
                s = strip_oop_getters_setters(&s, lang);
            }
            if bp.oop_trivial_ctors {
                s = strip_oop_trivial_ctors(&s, lang);
            }
        }
        Language::Java | Language::CSharp | Language::Kotlin | Language::Dart => {
            if bp.oop_getters_setters {
                s = strip_oop_getters_setters(&s, lang);
            }
            if bp.oop_trivial_ctors {
                s = strip_oop_trivial_ctors(&s, lang);
            }
        }
        Language::Python => {
            if bp.py_main_guard {
                s = fold_python_main_guard(&s);
            }
            if bp.py_trivial_init {
                s = fold_python_trivial_init(&s);
            }
        }
        _ => {}
    }

    s
}

/// Drops pure visual divider comment lines like `// ======`, `# ------`, `/* ****** */`.
fn strip_divider_lines(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    for line in content.lines() {
        let t = line.trim();
        let inner = if let Some(r) = t.strip_prefix("//") {
            if r.starts_with('/') || r.starts_with('!') { None } else { Some(r) }
        } else if let Some(r) = t.strip_prefix("/*").and_then(|x| x.strip_suffix("*/")) {
            Some(r)
        } else if let Some(r) = t.strip_prefix("--") {
            Some(r)
        } else if let Some(r) = t.strip_prefix('#') {
            if r.starts_with(['!', '[']) { None } else { Some(r) }
        } else {
            None
        };

        let is_divider = inner.is_some_and(|body| {
            let b = body.trim();
            b.len() >= 4
                && b.bytes()
                    .all(|c| matches!(c, b'=' | b'-' | b'*' | b'_' | b'~' | b' ' | b'\t' | b'#'))
                && b.bytes()
                    .filter(|c| matches!(c, b'=' | b'-' | b'*' | b'_' | b'~'))
                    .count()
                    >= 4
        });
        if !is_divider {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Removes matching `#ifndef GUARD / #define GUARD / ... / #endif` header guards safely.
fn strip_cpp_include_guards(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let is_ignorable = |l: &str| {
        let t = l.trim();
        t.is_empty() || t.starts_with("//") || (t.starts_with("/*") && t.ends_with("*/"))
    };

    let Some(first_idx) = lines.iter().position(|l| !is_ignorable(l)) else {
        return content.to_string();
    };
    let guard_name = {
        let t = lines[first_idx].trim();
        if let Some(rest) = t.strip_prefix("#ifndef ") {
            rest.split_whitespace().next()
        } else if let Some(rest) = t.strip_prefix("#if !defined(") {
            rest.split(')').next().map(str::trim)
        } else if let Some(rest) = t.strip_prefix("#if !defined ") {
            rest.split_whitespace().next()
        } else {
            None
        }
    };
    let Some(guard) = guard_name.filter(|g| !g.is_empty() && g.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')) else {
        return content.to_string();
    };

    let Some(def_rel) = lines[first_idx + 1..].iter().position(|l| !is_ignorable(l)) else {
        return content.to_string();
    };
    let def_idx = first_idx + 1 + def_rel;
    let def_tokens: Vec<&str> = lines[def_idx].trim().split_whitespace().collect();
    if def_tokens.len() < 2 || def_tokens[0] != "#define" || def_tokens[1] != guard {
        return content.to_string();
    }

    // Track #if/#ifdef/#ifndef nesting to verify the matching #endif is at EOF.
    let mut depth = 1usize;
    let mut endif_idx = None;
    for (i, l) in lines.iter().enumerate().skip(def_idx + 1) {
        let t = l.trim();
        if t.starts_with("#if ") || t.starts_with("#ifdef ") || t.starts_with("#ifndef ") || t == "#if" {
            depth += 1;
        } else if t.starts_with("#endif") {
            depth -= 1;
            if depth == 0 {
                endif_idx = Some(i);
                break;
            }
        }
    }
    let Some(end_idx) = endif_idx else { return content.to_string(); };
    if lines[end_idx + 1..].iter().any(|l| !is_ignorable(l)) {
        return content.to_string();
    }

    let mut out = String::with_capacity(content.len());
    for (i, l) in lines.iter().enumerate() {
        if i == first_idx || i == def_idx || i == end_idx {
            continue;
        }
        out.push_str(l);
        out.push('\n');
    }
    out
}

/// Folds simple `if err != nil { return ..., err }` blocks to `if err!=nil{ret ...,err}`.
fn fold_go_err_checks(content: &str) -> String {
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

        if (trimmed.starts_with("if err != nil {") || trimmed.starts_with("if err!=nil{"))
            && line.find('{').is_some()
        {
            let open_idx = ls + line.find('{').unwrap_or(0);
            let close_after = find_matching_brace(content, open_idx, Language::Go);
            if close_after > open_idx + 1 && bytes.get(close_after - 1) == Some(&b'}') {
                let tail_after_close = {
                    let mut k = close_after;
                    while k < bytes.len() && matches!(bytes[k], b' ' | b'\t') { k += 1; }
                    &content[k..]
                };
                if !tail_after_close.starts_with("else") {
                    let body = content[open_idx + 1..close_after - 1].trim();
                    let stmts: Vec<&str> = body.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
                    if stmts.len() == 1 && !stmts[0].contains(';') && stmts[0].starts_with("return ") {
                        let ret_expr = stmts[0].trim_start_matches("return ").trim();
                        if ret_expr.ends_with("err") && ret_expr.len() <= 64 {
                            let indent = &line[..line.len() - line.trim_start().len()];
                            out.push_str(&format!("{indent}if err!=nil{{ret {ret_expr}}}"));
                            i = close_after;
                            if bytes.get(i) == Some(&b'\r') { i += 1; }
                            if bytes.get(i) == Some(&b'\n') { out.push('\n'); i += 1; }
                            continue;
                        }
                    }
                }
            }
        }

        out.push_str(line);
        if le < bytes.len() { out.push('\n'); }
    }
    out
}

fn strip_rust_extern_crate(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with("extern crate ") && t.ends_with(';') {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Folds short (<= 25 lines) trivial Rust trait impls (`Default`, `Debug`, `Display`, `From`, ...).
fn fold_rust_trivial_impls(content: &str) -> String {
    const TRAITS: &[&str] = &[
        "Default for ", "Debug for ", "fmt::Debug for ", "std::fmt::Debug for ",
        "Display for ", "fmt::Display for ", "std::fmt::Display for ",
        "From<", "Into<", "TryFrom<", "AsRef<", "AsMut<", "Deref for ", "DerefMut for ",
        "Error for ", "std::error::Error for ",
    ];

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

        if t.starts_with("impl ") || t.starts_with("impl<") {
            let after_generics = skip_leading_impl_generics(t);
            if TRAITS.iter().any(|tr| after_generics.starts_with(tr)) {
                if let Some(brace_off) = content[ls..].find('{') {
                    let open_idx = ls + brace_off;
                    let header = content[ls..open_idx].trim();
                    if !header.contains(';') {
                        let close_after = find_matching_brace(content, open_idx, Language::Rust);
                        if close_after > open_idx + 1 && bytes.get(close_after - 1) == Some(&b'}') {
                            let body = &content[open_idx + 1..close_after - 1];
                            if body.lines().count() <= 25 {
                                let indent = &line[..line.len() - line.trim_start().len()];
                                let compact_hdr = header.split_whitespace().collect::<Vec<_>>().join(" ");
                                out.push_str(&format!("{indent}{compact_hdr}{{/*...*/}}"));
                                i = close_after;
                                if bytes.get(i) == Some(&b'\r') { i += 1; }
                                if bytes.get(i) == Some(&b'\n') { out.push('\n'); i += 1; }
                                continue;
                            }
                        }
                    }
                }
            }
        }

        out.push_str(line);
        if le < bytes.len() { out.push('\n'); }
    }
    out
}

fn skip_leading_impl_generics(t: &str) -> &str {
    let r = t.strip_prefix("impl").unwrap_or(t).trim_start();
    if !r.starts_with('<') { return r; }
    let mut depth = 0usize;
    for (idx, ch) in r.char_indices() {
        if ch == '<' { depth += 1; }
        else if ch == '>' {
            depth -= 1;
            if depth == 0 { return r[idx + 1..].trim_start(); }
        }
    }
    r
}

fn strip_php_strict_types(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    for line in content.lines() {
        let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
        if compact.eq_ignore_ascii_case("declare(strict_types=1);") {
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Drops `'use strict'/'use client'/'use server'` directives and compacts pure barrel re-export files.
fn strip_js_directives_and_barrel(content: &str) -> String {
    let mut kept = Vec::new();
    for line in content.lines() {
        let t = line.trim().trim_end_matches(';');
        if matches!(t, "'use strict'" | "\"use strict\"" | "'use client'" | "\"use client\"" | "'use server'" | "\"use server\"") {
            continue;
        }
        kept.push(line);
    }

    let non_empty: Vec<&str> = kept
        .iter()
        .copied()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("//"))
        .collect();

    if non_empty.len() >= 2 && non_empty.iter().all(|l| l.starts_with("export * from ")) {
        let targets: Vec<&str> = non_empty
            .iter()
            .filter_map(|l| l.strip_prefix("export * from "))
            .map(|r| r.trim().trim_end_matches(';').trim_matches(['\'', '"']))
            .collect();
        return format!("reexports: {}\n", targets.join(", "));
    }

    let mut out = kept.join("\n");
    if content.ends_with('\n') { out.push('\n'); }
    out
}

/// Drops single-statement trivial getter/setter methods (`getX(){return this.x;}`, `setX(v){this.x=v;}`).
fn strip_oop_getters_setters(content: &str, lang: Language) -> String {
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

        if is_getter_or_setter_header(t) {
            if let Some(brace_off) = line.find('{') {
                let open_idx = ls + brace_off;
                let close_after = find_matching_brace(content, open_idx, lang);
                if close_after > open_idx + 1 && bytes.get(close_after - 1) == Some(&b'}') {
                    let body = content[open_idx + 1..close_after - 1].trim();
                    if is_trivial_gs_body(body, t) {
                        i = close_after;
                        if bytes.get(i) == Some(&b'\r') { i += 1; }
                        if bytes.get(i) == Some(&b'\n') { i += 1; }
                        continue;
                    }
                }
            }
        }

        out.push_str(line);
        if le < bytes.len() { out.push('\n'); }
    }
    out
}

fn is_getter_or_setter_header(t: &str) -> bool {
    let Some(paren) = t.find('(') else { return false; };
    let before = t[..paren].trim();
    let Some(name) = before.split_whitespace().last() else { return false; };
    let check_cap = |rest: &str| rest.bytes().next().is_some_and(|b| b.is_ascii_uppercase());
    name.strip_prefix("get").is_some_and(check_cap)
        || name.strip_prefix("set").is_some_and(check_cap)
        || name.strip_prefix("is").is_some_and(check_cap)
}

fn is_trivial_gs_body(body: &str, header: &str) -> bool {
    let stmt = body.trim().trim_end_matches(';').trim();
    if stmt.is_empty() || stmt.contains([';', '{', '}', '(', ')', '?', '+', '*', '/']) || stmt.lines().count() > 1 {
        return false;
    }
    let is_setter = header.contains(" set") || header.starts_with("set");
    if is_setter {
        let Some((lhs, rhs)) = stmt.split_once('=') else { return false; };
        let (l, r) = (lhs.trim(), rhs.trim());
        !r.is_empty() && !r.contains('=') && is_simple_field_ref(l) && is_simple_ident_or_param(r)
    } else {
        stmt.strip_prefix("return ").is_some_and(|expr| is_simple_field_ref(expr.trim()))
    }
}

fn is_simple_field_ref(s: &str) -> bool {
    let stripped = s
        .strip_prefix("$this->")
        .or_else(|| s.strip_prefix("this->"))
        .or_else(|| s.strip_prefix("this."))
        .unwrap_or(s);
    is_simple_ident_or_param(stripped)
}

fn is_simple_ident_or_param(s: &str) -> bool {
    let t = s.strip_prefix('$').unwrap_or(s);
    !t.is_empty() && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// Folds empty or pure field-assignment constructors (keeps signature so LLM knows args).
fn strip_oop_trivial_ctors(content: &str, lang: Language) -> String {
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

        let is_ctor = t.starts_with("constructor(") || t.contains(" constructor(")
            || t.contains("function __construct(");
        if is_ctor {
            if let Some(brace_off) = content[ls..].find('{') {
                let open_idx = ls + brace_off;
                let header = content[ls..open_idx].trim_end();
                if !header.contains(';') {
                    let close_after = find_matching_brace(content, open_idx, lang);
                    if close_after > open_idx + 1 && bytes.get(close_after - 1) == Some(&b'}') {
                        let body = content[open_idx + 1..close_after - 1].trim();
                        let trivial = body.is_empty()
                            || body.split(';').map(str::trim).filter(|s| !s.is_empty()).all(|stmt| {
                                stmt.split_once('=').is_some_and(|(l, r)| {
                                    let (lt, rt) = (l.trim(), r.trim());
                                    !stmt.contains(['(', ')'])
                                        && (lt.starts_with("this.") || lt.starts_with("$this->") || lt.starts_with("this->") || lt.starts_with('_'))
                                        && is_simple_field_ref(lt)
                                        && is_simple_ident_or_param(rt)
                                })
                            });
                        if trivial {
                            out.push_str(header);
                            out.push_str(if body.is_empty() { "{}" } else { "{/*assign*/}" });
                            i = close_after;
                            if bytes.get(i) == Some(&b'\r') { i += 1; }
                            if bytes.get(i) == Some(&b'\n') { out.push('\n'); i += 1; }
                            continue;
                        }
                    }
                }
            }
        }

        out.push_str(line);
        if le < bytes.len() { out.push('\n'); }
    }
    out
}

fn fold_python_main_guard(content: &str) -> String {
    let mut out = String::with_capacity(content.len());
    let mut skip_gt: Option<usize> = None;

    for line in content.lines() {
        let t = line.trim();
        let ind = line.bytes().take_while(|&b| b == b' ' || b == b'\t').count();
        if let Some(si) = skip_gt {
            if t.is_empty() || ind > si { continue; }
            skip_gt = None;
        }
        let compact: String = t.chars().filter(|c| !c.is_whitespace()).collect();
        if compact == "if__name__==\"__main__\":" || compact == "if__name__=='__main__':" {
            skip_gt = Some(ind);
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn fold_python_trivial_init(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut out = String::with_capacity(content.len());
    let mut i = 0usize;

    while i < lines.len() {
        let raw = lines[i];
        let t = raw.trim();
        if t.starts_with("def __init__(") {
            let ind = raw.bytes().take_while(|&b| b == b' ' || b == b'\t').count();
            let mut end_sig = i;
            while !lines[end_sig].trim_end().ends_with(':') && end_sig + 1 < lines.len() {
                end_sig += 1;
            }
            let mut j = end_sig + 1;
            let mut body_lines = Vec::new();
            while j < lines.len() {
                let lt = lines[j].trim();
                let li = lines[j].bytes().take_while(|&b| b == b' ' || b == b'\t').count();
                if !lt.is_empty() && li <= ind { break; }
                if !lt.is_empty() && !lt.starts_with('#') { body_lines.push(lt); }
                j += 1;
            }
            let all_trivial = !body_lines.is_empty() && body_lines.iter().all(|l| {
                *l == "pass"
                    || *l == "..."
                    || l.starts_with("super().__init__(")
                    || l.strip_prefix("self.")
                        .and_then(|r| r.split_once('='))
                        .is_some_and(|(lhs, rhs)| {
                            !rhs.contains('(')
                                && is_simple_ident_or_param(lhs.trim())
                                && is_simple_ident_or_param(rhs.trim())
                        })
            });
            if all_trivial {
                for l in &lines[i..=end_sig] {
                    out.push_str(l);
                    out.push('\n');
                }
                out.push_str(&" ".repeat(ind + 4));
                out.push_str("...\n");
                i = j;
                continue;
            }
        }
        out.push_str(raw);
        out.push('\n');
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_has_everything_off() {
        assert!(!BoilerplateOptions::default().any_enabled());
    }

    #[test]
    fn cpp_guard_removed_only_when_matching_eof() {
        let h = "#ifndef FOO_H\n#define FOO_H\nint x();\n#endif\n";
        let mut bp = BoilerplateOptions::default();
        bp.cpp_include_guards = true;
        let out = strip_boilerplate(h, Language::Cpp, &bp);
        assert!(out.contains("int x();"));
        assert!(!out.contains("#ifndef"));
        assert!(!out.contains("#endif"));
    }

    #[test]
    fn go_err_fold_keeps_else_untouched() {
        let src = "func f() error {\n\tif err != nil {\n\t\treturn err\n\t}\n\tif err != nil {\n\t\treturn err\n\t} else {\n\t\treturn nil\n\t}\n}\n";
        let mut bp = BoilerplateOptions::default();
        bp.go_err_checks = true;
        let out = strip_boilerplate(src, Language::Go, &bp);
        assert!(out.contains("if err!=nil{ret err}"));
        assert!(out.contains("} else {"));
    }

    #[test]
    fn getters_setters_preserve_logic() {
        let src = "class A {\n  public String getName() { return this.name; }\n  public int getSafe() { if (x < 0) return 0; return x; }\n}\n";
        let mut bp = BoilerplateOptions::default();
        bp.oop_getters_setters = true;
        let out = strip_boilerplate(src, Language::Java, &bp);
        assert!(!out.contains("getName"));
        assert!(out.contains("getSafe"));
    }

    #[test]
    fn python_main_and_init_fold() {
        let src = "class A:\n    def __init__(self, x, y):\n        self.x = x\n        self.y = y\nif __name__ == \"__main__\":\n    print(1)\n";
        let mut bp = BoilerplateOptions::default();
        bp.py_main_guard = true;
        bp.py_trivial_init = true;
        let out = strip_boilerplate(src, Language::Python, &bp);
        assert!(out.contains("def __init__(self, x, y):"));
        assert!(!out.contains("self.x = x"));
        assert!(!out.contains("print(1)"));
    }
}