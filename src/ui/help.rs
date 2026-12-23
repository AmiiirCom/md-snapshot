use egui::{Color32, Margin, Response, RichText, Rounding, Ui};

pub type HelpEntry = (&'static str, &'static str, &'static str);

pub fn tip(resp: Response, h: HelpEntry) -> Response {
    resp.on_hover_ui(move |ui| draw_card(ui, h))
        .on_disabled_hover_ui(move |ui| draw_card(ui, h))
}

fn draw_card(ui: &mut Ui, (title, desc, example): HelpEntry) {
    ui.set_max_width(420.0_f32);
    ui.label(
        RichText::new(title)
            .size(12.5_f32)
            .strong()
            .color(Color32::from_rgb(137, 180, 250)),
    );
    ui.add_space(2.0_f32);
    ui.label(
        RichText::new(desc)
            .size(11.5_f32)
            .color(Color32::from_rgb(222, 228, 246)),
    );
    if !example.is_empty() {
        ui.add_space(4.0_f32);
        ui.label(
            RichText::new("Example:")
                .size(10.5_f32)
                .strong()
                .color(Color32::from_rgb(166, 227, 161)),
        );
        egui::Frame::none()
            .fill(Color32::from_rgb(14, 15, 22))
            .rounding(Rounding::same(4.0_f32))
            .inner_margin(Margin::same(6.0_f32))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(example)
                        .monospace()
                        .size(10.5_f32)
                        .color(Color32::from_rgb(205, 214, 244)),
                );
            });
    }
}

pub fn help_cb(ui: &mut Ui, val: &mut bool, label: &str, h: HelpEntry) -> bool {
    let resp = ui.checkbox(val, label);
    let changed = resp.changed();
    tip(resp, h);
    changed
}

pub fn help_cb_enabled(
    ui: &mut Ui,
    enabled: bool,
    val: &mut bool,
    label: &str,
    h: HelpEntry,
) -> bool {
    let resp = ui.add_enabled(enabled, egui::Checkbox::new(val, label));
    let changed = resp.changed();
    tip(resp, h);
    changed
}

pub fn help_btn(ui: &mut Ui, enabled: bool, label: &str, h: HelpEntry) -> bool {
    let resp = ui.add_enabled(enabled, egui::Button::new(label));
    let clicked = resp.clicked();
    tip(resp, h);
    clicked
}

pub fn help_small_btn(ui: &mut Ui, label: &str, h: HelpEntry) -> bool {
    let resp = ui.small_button(label);
    let clicked = resp.clicked();
    tip(resp, h);
    clicked
}

pub fn help_small_btn_en(ui: &mut Ui, enabled: bool, label: &str, h: HelpEntry) -> bool {
    let resp = ui.add_enabled(enabled, egui::Button::new(label).small());
    let clicked = resp.clicked();
    tip(resp, h);
    clicked
}

pub fn help_sel(ui: &mut Ui, selected: bool, label: &str, h: HelpEntry) -> bool {
    let resp = ui.selectable_label(selected, label);
    let clicked = resp.clicked();
    tip(resp, h);
    clicked
}

pub fn help_radio<V: PartialEq>(
    ui: &mut Ui,
    cur: &mut V,
    val: V,
    label: &str,
    h: HelpEntry,
) -> bool {
    let resp = ui.radio_value(cur, val, label);
    let changed = resp.changed();
    tip(resp, h);
    changed
}

// --- Top Toolbar & Export ---
pub const OPEN_FOLDER: HelpEntry = (
    "Open Folder",
    "Pick a project directory from disk. Files start unchecked so you choose exactly what goes to the LLM.",
    "Select: my-app/\n-> Loads file tree (skips node_modules, target, etc.)",
);
pub const REFRESH: HelpEntry = (
    "Refresh",
    "Re-scan the folder tree from disk if files were added, renamed, or deleted. Keeps your checked files.",
    "New file src/new.rs created -> click Refresh -> appears in tree.",
);
pub const CANCEL: HelpEntry = (
    "Cancel",
    "Immediately stop the currently running folder index or compression job.",
    "Huge monorepo still scanning -> click Cancel to abort.",
);
pub const FMT_COMPACT: HelpEntry = (
    "Compact Format (Fewest Tokens)",
    "Uses tiny 1-line `@f path` headers instead of verbose Markdown/XML tags. Best for saving maximum tokens.",
    "@tree\nsrc/: main.rs, lib.rs\n@f src/main.rs\nfn main() {}",
);
pub const FMT_XML: HelpEntry = (
    "Compact XML Format",
    "Wraps files in `<f p=\"...\">` tags. Very reliable for Claude and coding agents. Only adds CDATA when `<` or `&` exists.",
    "<ctx>\n<f p=\"src/a.rs\">\nfn hi() {}\n</f>\n</ctx>",
);
pub const FMT_MARKDOWN: HelpEntry = (
    "Markdown Format",
    "Human-readable headings and fenced code blocks (adaptive backticks so nested ``` never breaks).",
    "## `src/a.rs`\n```rust\nfn hi() {}\n```",
);
pub const COPY_OUT: HelpEntry = (
    "Copy Output",
    "Copies the full generated snapshot (not just the preview limit) to your clipboard to paste into an LLM.",
    "Paste directly into ChatGPT / Claude / Gemini / DeepSeek.",
);
pub const SAVE_OUT: HelpEntry = (
    "Save As File",
    "Writes the full generated snapshot to a `.txt`, `.xml`, or `.md` file on disk.",
    "snapshot.txt / snapshot.xml / snapshot.md",
);

// --- Tabs ---
pub const TAB_PREVIEW: HelpEntry = (
    "Preview Tab",
    "Shows the exact final text that will be copied or saved. Turn on Split View to compare one file Raw vs Compressed.",
    "@f src/app.rs\n...",
);
pub const TAB_COMPRESSOR: HelpEntry = (
    "Compressor & Skeleton Tab",
    "Customize every token-reduction, Skeleton/Signatures, and Boilerplate option. Updates live from RAM cache.",
    "Toggle any box -> watch `Delta -tok` update instantly.",
);
pub const TAB_TREE: HelpEntry = (
    "Tree Tab",
    "Human-readable nested directory tree of only the files you checked. [S] = Skeleton, [dup] = duplicate.",
    "src/\n  ├── app.rs\n  └── lib.rs [S]",
);
pub const TAB_STATS: HelpEntry = (
    "Stats & Hogs Tab",
    "Shows token savings, 128k/200k context usage bars, and the heaviest files with 1-click Skel/Diff/Uncheck buttons.",
    "~12.4k (42.0%) src/big.rs -> click `->Skel` to shrink it!",
);
pub const TAB_SKIPPED: HelpEntry = (
    "Skipped Tab",
    "Lists files skipped during packing (binary, non-UTF-8, too large) and any unreadable folder/symlink warnings.",
    "- assets/logo.png: Binary file detected\n- big.log: Exceeded max file size",
);
pub const TAB_DOCS: HelpEntry = (
    "Docs Tab",
    "Attach extra prompt/instruction files (like rules.md or task.txt) from anywhere on disk. Added at the top of output.",
    "Add agent_rules.md -> included before your codebase tree.",
);
pub const TAB_IGNORES: HelpEntry = (
    "Ignores Tab",
    "Manage folders, lockfiles, and glob patterns hidden by default so library/build junk does not bloat the tree or tokens.",
    "Dirs: node_modules, target, .venv\nFiles: Cargo.lock, *.min.js",
);

// --- Left Panel Tree Controls ---
pub const TREE_ALL: HelpEntry = (
    "Select All",
    "Checks all visible non-ignored files in the tree.",
    "Before: 0/40 checked -> After: 40/40 checked.",
);
pub const TREE_NONE: HelpEntry = (
    "Select None",
    "Unchecks every file in the tree and clears the output.",
    "Before: 12/40 checked -> After: 0/40 checked.",
);
pub const TREE_EXP: HelpEntry = (
    "Expand All Folders",
    "Opens every folder node in the tree so all files are visible.",
    "src/ -> opens src/ui/, src/formatters/, ...",
);
pub const TREE_COL: HelpEntry = (
    "Collapse All Folders",
    "Closes every subfolder under root so the tree stays compact.",
    "src/ui/, src/formatters/ -> collapsed under src/.",
);
pub const SEL_TO_FULL: HelpEntry = (
    "Set Selected to Full [F]",
    "Switches all currently checked files to Full mode (complete source code, after compression).",
    "src/auth.rs [S] -> src/auth.rs [F]",
);
pub const SEL_TO_SKEL: HelpEntry = (
    "Set Selected to Skeleton [S]",
    "Switches all currently checked files to Skeleton mode (keeps types/signatures, strips function bodies).",
    "Before: 100 lines body -> After: `pub fn login(u:&str)->bool;`",
);
pub const GITIGNORE: HelpEntry = (
    "Inherit .gitignore",
    "Also hides files/folders matched by nested `.gitignore` files. Dotfiles like `.env` stay visible unless ignored.",
    ".gitignore contains `*.log` -> app.log is hidden from tree.",
);
pub const SHOW_IGNORED: HelpEntry = (
    "Show Ignored Items",
    "Displays ignored dirs/files in gray with `[reason]` (without scanning inside huge folders like node_modules).",
    "node_modules/ [ignored dir]\nCargo.lock [ignored rule]",
);
pub const SKIP_TESTS: HelpEntry = (
    "Skip Test Files",
    "Hides common test files/folders (`*.test.*`, `*.spec.*`, `*_test.go`, `test_*.py`, `__tests__/`).",
    "auth.test.ts, test_api.py -> hidden from tree.",
);
pub const TREE_SEARCH: HelpEntry = (
    "Search Files / Paths",
    "Filters the tree live by substring match in file name or relative path. Automatically opens matching parent folders.",
    "Type `auth` -> shows `src/services/auth.rs` and `src/auth_mw.ts`.",
);

// --- Compression Presets ---
pub const OPT_RAW: HelpEntry = (
    "Raw Profile (No Compression)",
    "Turns OFF all optimization passes. Keeps original comments, blanks, indentation, and formatting untouched.",
    "Good when debugging exact whitespace or line numbers.",
);
pub const OPT_LEAN: HelpEntry = (
    "Lean Profile (Balanced Default)",
    "Safe, high-value savings with readable code: strips comments, max 1 blank line, tabs, folds blobs/arrays, minifies JSON, dedups files.",
    "Typically saves 25-45% tokens with zero loss of logic.",
);
pub const OPT_AGGRESSIVE: HelpEntry = (
    "Aggressive Profile",
    "Removes blank lines, strips brace-lang indentation, drops imports & tests, minifies punctuation/CSS/HTML, dedups repeated blocks & paths.",
    "Typically saves 50-70% tokens. Still very readable for LLMs.",
);
pub const OPT_EXTREME: HelpEntry = (
    "Extreme Profile",
    "Everything in Aggressive PLUS joins lines together (brace languages) and strips debug logs. Smallest possible full-code output.",
    "Example:\nfn f(x:i32)->i32{let y=x+1;return y;}",
);

// --- Blank Lines & Indent ---
pub const BLANK_KEEP: HelpEntry = (
    "Blank Lines: Keep",
    "Leaves all empty lines exactly as they are in the source file.",
    "a\n\n\n\nb  ->  a\n\n\n\nb",
);
pub const BLANK_MAX1: HelpEntry = (
    "Blank Lines: Max 1",
    "Shrinks 2 or more consecutive blank lines down to a single blank line.",
    "a\n\n\n\nb  ->  a\n\nb",
);
pub const BLANK_REMOVE: HelpEntry = (
    "Blank Lines: Remove All",
    "Deletes all empty lines completely to remove wasted newline tokens.",
    "a\n\nb\n\nc  ->  a\nb\nc",
);
pub const INDENT_KEEP: HelpEntry = (
    "Indent: Keep",
    "Leaves leading spaces/tabs untouched.",
    "    return x  ->  \"    return x\"",
);
pub const INDENT_2SP: HelpEntry = (
    "Indent: 2 Spaces",
    "Converts 4-space indentation to 2 spaces. Safely skipped for Python, YAML, and Makefiles.",
    "        return x  ->      return x",
);
pub const INDENT_TAB: HelpEntry = (
    "Indent: Tab",
    "Replaces each indentation level (2 or 4 spaces) with 1 tab. Usually uses fewer BPE tokens than spaces.",
    "    if ok {\n        run()\n    }\n->\n\\tif ok {\n\\t\\trun()\n\\t}",
);
pub const INDENT_STRIP: HelpEntry = (
    "Indent: Strip (Brace Langs)",
    "Deletes ALL leading indentation in brace languages (Rust, JS, TS, C/C++, C#, Go, PHP, Java, CSS, JSON). Safe: skips Python/YAML!",
    "    if ok {\n        run()\n    }\n->\nif ok {\nrun()\n}",
);

// --- Compression Checkboxes ---
pub const STRIP_COMMENTS: HelpEntry = (
    "Strip Comments",
    "Removes comments using a language-aware scanner. Safely preserves strings, URLs (`https://`), Rust `#[attrs]`, PHP `#[Attr]`, and Markdown `# Heading`.",
    "let u = \"https://a.com\"; // note\n->\nlet u = \"https://a.com\";",
);
pub const KEEP_DOC_COMMENTS: HelpEntry = (
    "Keep Doc Comments",
    "When `Strip comments` is ON, keeps documentation comments (`///`, `//!`, `/** ... */`, Python docstrings) while removing normal comments.",
    "/// Adds 2 numbers\n// internal note\nfn add(a:i32,b:i32)->i32\n-> keeps `/// Adds 2 numbers` only.",
);
pub const STRIP_IMPORTS: HelpEntry = (
    "Strip Imports / Use / #include",
    "Removes `import`, `use`, `using`, and `#include` lines in Full mode. Saves many tokens when the LLM only needs the logic.",
    "import { useState } from 'react';\nuse std::io::Read;\n#include <vector>\n-> removed",
);
pub const STRIP_TEST_BLOCKS: HelpEntry = (
    "Strip Test Blocks",
    "Removes test code inside source files: Rust `#[cfg(test)]`/`#[test]`, Go `Test*`, Python `def test_*`/`class Test*`, JS `describe`/`it`/`test`, C# `[Fact]`/`[Test]`, PHP `test*`, C++ `TEST(...)`.",
    "#[cfg(test)] mod tests { ... }\n-> removed",
);
pub const STRIP_DEBUG_LOGS: HelpEntry = (
    "Strip Debug Logs",
    "Drops common debug/trace lines: `console.log/debug/trace`, `dbg!`, `log::debug!/trace!`, `tracing::debug!/trace!`, `logging.debug`, `log.Printf/Println`, `var_dump`, `error_log`, `Debug.WriteLine`.",
    "console.debug(\"x=\", x);\ndbg!(val);\n-> removed",
);
pub const FOLD_BLOBS: HelpEntry = (
    "Fold Base64 / SVG Blobs",
    "Replaces huge inline base64 data URIs, long SVG `<path d=\"...\">` coordinates, and single-token quoted blobs (>180 chars) with a tiny length marker.",
    "\"data:image/png;base64,iVBORw0KGgo...\"\n->\n\"data:image/png;base64,[...4200c]\"",
);
pub const COLLAPSE_ARRAYS: HelpEntry = (
    "Collapse Long Arrays",
    "Shortens pure literal arrays with 16+ simple items (numbers, strings, bools, null) down to the first 3 items + count.",
    "[0, 1, 2, 3, 4, ..., 255]\n->\n[0,1,2,...+252]",
);
pub const MINIFY_PUNCT: HelpEntry = (
    "Minify Punctuation",
    "Removes extra spaces around operators/delimiters (`=`, `,`, `;`, `{`, `}`, `+`, `-`, `:`) outside strings, comments, `#define`, and CSS `calc()`.",
    "let total = a + b * (c - 1);\n->\nlet total=a+b*(c-1);",
);
pub const JOIN_LINES: HelpEntry = (
    "Join Lines (Brace Languages)",
    "Joins consecutive lines up to ~220 chars wide to eliminate newline tokens. Skips Python, Go (ASI), YAML, Shell, `#preprocessor`, and lines with `//`.",
    "let a = 1;\nlet b = 2;\nreturn a + b;\n->\nlet a=1;let b=2;return a+b;",
);
pub const MINIFY_JSON: HelpEntry = (
    "Minify JSON",
    "Strips all pretty-print spaces and newlines from `.json` files outside string values. Huge savings on config/data JSON.",
    "{\n  \"name\": \"app\",\n  \"ok\": true\n}\n->\n{\"name\":\"app\",\"ok\":true}",
);
pub const MINIFY_WEB: HelpEntry = (
    "Minify CSS / HTML / XML",
    "Collapses whitespace in CSS (keeps `calc()` spaces!) and between HTML/XML tags (keeps `<pre>`, `<textarea>`, `<script>` intact).",
    ".btn {\n  color: red;\n  padding: 4px;\n}\n->\n.btn{color:red;padding:4px;}",
);
pub const FILE_DEDUP: HelpEntry = (
    "SHA-256 File Dedup",
    "After optimization, if two files have identical content, the second is replaced with a tiny pointer to the first.",
    "@f b/utils.rs (same as a/utils.rs)\n->\n@d b/utils.rs=a/utils.rs",
);
pub const DEDUP_HEADERS: HelpEntry = (
    "Dedup License Headers",
    "When `Strip comments` is OFF, extracts repeated copyright/license comment headers shared by 2+ files into a single `[l1]` entry.",
    "/* Copyright 2026 ... */ in 10 files\n-> defined once as @l1, referenced by [l1]",
);
pub const DEDUP_BLOCKS: HelpEntry = (
    "Dedup Repeated Blocks",
    "Finds identical 4-line code chunks (>=120 chars) appearing across 2+ files and replaces duplicates with `[b1]` ONLY when it actually saves tokens.",
    "Same 4-line helper in 3 files\n-> @b1 definition once, [b1] elsewhere",
);
pub const ABBR_PATHS: HelpEntry = (
    "Abbreviate Dir Paths",
    "Replaces long repeated folder paths with short aliases (`$a`, `$b`) ONLY when it saves total tokens. Works in Compact & XML formats.",
    "@p $a=src/components/features/auth\n@f $a/Login.tsx\n@f $a/Register.tsx",
);
pub const COMPACT_TREE: HelpEntry = (
    "Compact Grouped Tree",
    "Groups files by folder on one line instead of repeating the folder path on every line. Cuts tree tokens by ~60-75%.",
    "Standard:          Compact:\n├── src/ui/a.rs    src/ui/: a.rs, b.rs\n└── src/ui/b.rs",
);
pub const INCLUDE_OMITTED: HelpEntry = (
    "Include Skipped List in Output",
    "Appends skipped/omitted files (binaries, oversized files) to the exported output. OFF by default to save tokens.",
    "@omit\nassets/logo.png:Binary file detected",
);
pub const MAX_FILE_KB: HelpEntry = (
    "Max File Size (KB)",
    "Files larger than this limit are skipped during packing so one giant log/data dump cannot blow up RAM or tokens.",
    "512 KB default -> skips a 2 MB generated CSV.",
);
pub const MAX_OUTPUT_MB: HelpEntry = (
    "Max Total Output (MB)",
    "Safety cap on total combined output size across all selected files.",
    "10 MB default -> stops adding files once exceeded.",
);
pub const DEFAULT_FULL: HelpEntry = (
    "Default Mode for New Files: Full",
    "Newly indexed files start with `[F]` badge (include full source code when checked).",
    "src/main.rs [F]",
);
pub const DEFAULT_SKEL: HelpEntry = (
    "Default Mode for New Files: Skeleton",
    "Newly indexed files start with `[S]` badge (signatures/outline only when checked). Best for huge repos.",
    "src/main.rs [S]",
);

// --- Skeleton Presets & Mode Controls ---
pub const SKEL_DETAILED: HelpEntry = (
    "Skeleton: Detailed",
    "Keeps everything (public + private), imports, decorators, doc comments, fields, constants, generics, defaults, and call/error hints — drops only bodies.",
    "Best when the LLM needs full API & internal context without long bodies.",
);
pub const SKEL_API_ONLY: HelpEntry = (
    "Skeleton: API Only (Default)",
    "Keeps only Public/Exported types, fields, constants, functions, and impls. Drops imports, docs, attrs, defaults; inlines structs/enums.",
    "pub struct User{id:u64,name:String}\npub fn find(id:u64)->Option<User>;",
);
pub const SKEL_ULTRA_MAP: HelpEntry = (
    "Skeleton: Ultra Map (Smallest)",
    "Maximum compression (~85-95% smaller): Public/Exported types + function signatures only, no fields/param names/generics/modifiers/semicolons.",
    "pub fn fetch(u64,&'a T)",
);
pub const VIS_ALL: HelpEntry = (
    "Visibility: All",
    "Includes both public/exported and private/internal functions, types, and fields in Skeleton mode.",
    "Keeps private `fn helper()` AND `pub fn api()`.",
);
pub const VIS_PUBLIC: HelpEntry = (
    "Visibility: Public / Export Only",
    "Keeps only public/exported API: Rust `pub`, Go Uppercase, JS/TS `export`, C/C++ public/non-static, C#/PHP `public`, Python non-`_` (+ `__init__`).",
    "Drops `fn helper()`, `private foo()`, Go `parse()`, Python `_internal()`.",
);
pub const BODY_DROP: HelpEntry = (
    "Body Mode: Drop (;)",
    "Replaces every function body with `;` (or `: ...` in Python). Clear and standard.",
    "pub fn save(x:i32)->bool;",
);
pub const BODY_ULTRA: HelpEntry = (
    "Body Mode: Ultra",
    "Drops the body AND trailing `;` or `: ...` to save extra punctuation tokens.",
    "pub fn save(x:i32)->bool",
);
pub const BODY_PREVIEW: HelpEntry = (
    "Body Mode: Preview (First N Lines)",
    "Keeps the first N non-empty lines of each function body so the LLM sees the start of logic (like guards/validation).",
    "pub fn pay(x:i32){if x<=0 {return Err(Bad);} ...}",
);
pub const BODY_PREVIEW_N: HelpEntry = (
    "Preview Lines Count",
    "How many non-empty lines from the start of each function body to keep when Body Mode is `Preview`.",
    "Slider 1L..10L (2L keeps first 2 lines).",
);

// --- Skeleton Checkboxes (all 21) ---
pub const SK_TYPES: HelpEntry = (
    "Keep Types / Classes / Structs",
    "Keeps `struct`, `class`, `enum`, `interface`, `trait`, `union`, `record`, `typedef`, and `type` declarations.",
    "pub struct User{...}  /  export interface Props{...}",
);
pub const SK_FIELDS: HelpEntry = (
    "Keep Fields / Properties / Variants",
    "Keeps struct/class fields, C# `{ get; set; }` properties, and enum variants inside types.",
    "OFF: pub struct User{}\nON:  pub struct User{id:u64,name:String}",
);
pub const SK_FNS: HelpEntry = (
    "Keep Functions / Methods",
    "Keeps standalone function and method signatures. Turn OFF if you only want data types/models.",
    "ON:  pub fn login(id:u64)->bool;\nOFF: removed (types only)",
);
pub const SK_IMPLS: HelpEntry = (
    "Keep impl / Extensions",
    "Keeps Rust `impl` blocks and Swift `extension` blocks along with their method signatures.",
    "impl User { pub fn new()->Self; }",
);
pub const SK_CONSTS: HelpEntry = (
    "Keep Constants / #define",
    "Keeps `const`, `static`, `var` (top-level), C/C++ `#define`/`#pragma`, and Python module assignments.",
    "pub const MAX_USERS: usize = 100;",
);
pub const SK_NS: HelpEntry = (
    "Keep mod / namespace / package",
    "Keeps `mod`, `namespace`, and `package` wrappers. When OFF, flattens items inside them without wrapper lines.",
    "ON:  namespace App { class User{} }\nOFF: class User{}",
);
pub const SK_IMPORTS: HelpEntry = (
    "Keep Imports / #include in Skeleton",
    "Includes `import`, `use`, `using`, and `#include` statements inside Skeleton output.",
    "ON:  use crate::db::Pool;\nOFF: removed",
);
pub const SK_ATTRS: HelpEntry = (
    "Keep Attributes / Decorators",
    "Keeps Rust `#[derive(...)]`, PHP `#[Route]`, C# `[ApiController]`, and Python `@dataclass` / `@app.get`.",
    "#[derive(Debug, Clone)]  /  @property",
);
pub const SK_DOCS: HelpEntry = (
    "Keep Doc Comments in Skeleton",
    "Keeps doc comments (`///`, `//!`, `/** ... */`, Python docstrings) right above signatures.",
    "/// Returns user by ID\npub fn get(id:u64);",
);
pub const SK_TESTS: HelpEntry = (
    "Keep Tests in Skeleton",
    "When OFF (recommended), strips tests before extracting Skeleton signatures.",
    "OFF: skips #[cfg(test)], Test*, describe/it, def test_*",
);
pub const SK_PNAMES: HelpEntry = (
    "Keep Parameter Names",
    "When OFF, strips parameter names and keeps only types (great for ultra-compact maps!).",
    "ON:  fn fetch(user_id:u64, limit:usize)\nOFF: fn fetch(u64,usize)",
);
pub const SK_PTYPES: HelpEntry = (
    "Keep Parameter Types",
    "When OFF, strips type annotations and keeps only parameter names. (If both names & types are OFF, emits `_`.)",
    "ON:  def save(user:User, dry:bool)\nOFF: def save(user,dry)",
);
pub const SK_RET: HelpEntry = (
    "Keep Return Types",
    "When OFF, drops the return type (`-> T`, `: T`, or Go trailing return types).",
    "ON:  pub fn load(id:u64)->Result<User,Err>;\nOFF: pub fn load(id:u64);",
);
pub const SK_GENERICS: HelpEntry = (
    "Keep Generics / where Bounds",
    "When OFF, drops `<T: Clone>` (or Go `[T any]`) and `where ...` constraints from types and signatures.",
    "ON:  fn map<T:Clone>(x:T) where T:Send;\nOFF: fn map(x:T);",
);
pub const SK_DEFAULTS: HelpEntry = (
    "Keep Default Values",
    "When OFF, strips `= default` values on parameters, fields, and constants.",
    "ON:  def run(timeout:int=30)\nOFF: def run(timeout:int)",
);
pub const SK_MODS: HelpEntry = (
    "Keep Modifiers (async/virtual/static)",
    "When OFF, strips extra keywords (`async`, `unsafe`, `virtual`, `override`, `final`, `readonly`, `inline`, `constexpr`, `abstract`, `static`, `internal`) and shortens `pub(crate)` -> `pub`.",
    "ON:  public virtual async Task Run()\nOFF: public Task Run()",
);
pub const SK_HINTS: HelpEntry = (
    "Call / Error Flow Hints",
    "Scans each dropped function body and appends up to 5 called functions plus `err`/`await` flags.",
    "pub fn checkout(id:u64); // ->db.get,charge,log|err|await",
);
pub const SK_1LINE: HelpEntry = (
    "1-Line Signatures",
    "Collapses multi-line function, class, struct, and SQL headers onto one compact line.",
    "fn f(\n  a: i32,\n  b: i32\n) -> i32\n-> fn f(a: i32, b: i32) -> i32",
);
pub const SK_INLINE_S: HelpEntry = (
    "Inline Structs / Classes",
    "Formats structs/classes on one line when fields fit within 240 chars and have no nested newlines.",
    "struct User {\n  id: u64;\n  name: String;\n}\n-> struct User{id: u64,name: String}",
);
pub const SK_INLINE_E: HelpEntry = (
    "Inline Enums",
    "Formats enum variants on one compact comma-separated line.",
    "enum Role {\n  Admin,\n  User,\n  Guest\n}\n-> enum Role{Admin,User,Guest}",
);
pub const SK_DROP_EMPTY: HelpEntry = (
    "Drop Empty impl / namespace",
    "Removes `impl` or `namespace`/`mod` blocks that became empty after visibility or item filtering.",
    "impl PrivateHelper {}  -> removed",
);

// --- Boilerplate Removal (all OFF by default) ---
pub const BP_ALL_OFF: HelpEntry = (
    "Turn All Boilerplate Rules OFF",
    "Disables all 11 optional boilerplate removal toggles at once.",
    "Safe default: keeps all boilerplate code.",
);
pub const BP_ALL_ON: HelpEntry = (
    "Turn All Boilerplate Rules ON",
    "Enables all 11 boilerplate removal toggles at once for maximum compression.",
    "Tip: watch `Live Single-File Diff` right below!",
);
pub const BP_DIVIDERS: HelpEntry = (
    "Visual Divider Lines",
    "Removes decorative comment separators (>=4 repeated `=`, `-`, `*`, `_`, `~`). Never touches `# Heading`, `///`, or `#[attr]`.",
    "// ==================\n# -------------------\n-> removed",
);
pub const BP_CPP_GUARDS: HelpEntry = (
    "C / C++ Include Guards",
    "Removes matching `#ifndef FOO_H` / `#define FOO_H` at the top and `#endif` at EOF. Leaves real conditional `#ifdef` blocks untouched.",
    "#ifndef APP_H\n#define APP_H\nint run();\n#endif\n-> int run();",
);
pub const BP_GO_ERR: HelpEntry = (
    "Go Fold `if err != nil`",
    "Shrinks simple 3-line `if err != nil { return ..., err }` blocks (without `else`) onto one ultra-short line.",
    "if err != nil {\n    return nil, err\n}\n-> if err!=nil{ret nil,err}",
);
pub const BP_RUST_IMPLS: HelpEntry = (
    "Rust Trivial Trait Impls",
    "Folds short (<=25 lines) `impl Default / Debug / Display / From / Into / TryFrom / AsRef / Deref / Error` blocks into `{/*...*/}`.",
    "impl Default for Cfg {\n  fn default()->Self{...}\n}\n-> impl Default for Cfg{/*...*/}",
);
pub const BP_RUST_EXTERN: HelpEntry = (
    "Rust `extern crate`",
    "Removes legacy Rust 2015 `extern crate ...;` lines.",
    "extern crate serde;\n-> removed",
);
pub const BP_PHP_STRICT: HelpEntry = (
    "PHP `declare(strict_types=1);`",
    "Removes repetitive `declare(strict_types=1);` lines from PHP files.",
    "declare(strict_types=1);\n-> removed",
);
pub const BP_OOP_GS: HelpEntry = (
    "OOP Trivial Getters / Setters",
    "Drops single-statement `getX()`, `setX(v)`, `isX()` methods that only return or assign a field. Keeps any method with validation/logic.",
    "public String getName() { return this.name; } -> removed\npublic int getSafe() { if(x<0) return 0; ... } -> KEPT",
);
pub const BP_OOP_CTOR: HelpEntry = (
    "OOP Trivial Constructors",
    "Folds empty or pure field-assignment `constructor(...)` / `function __construct(...)` bodies while keeping the parameter signature.",
    "constructor(a, b) {\n  this.a = a;\n  this.b = b;\n}\n-> constructor(a, b){/*assign*/}",
);
pub const BP_JS_BARREL: HelpEntry = (
    "JS/TS Directives & Barrel Files",
    "Removes `'use strict'`, `'use client'`, `'use server'` and compacts pure `export * from '...'` barrel index files.",
    "export * from './a';\nexport * from './b';\n-> reexports: ./a, ./b",
);
pub const BP_PY_MAIN: HelpEntry = (
    "Python `if __name__ == \"__main__\":`",
    "Removes the entire indented script entrypoint guard block at the bottom of Python modules.",
    "if __name__ == \"__main__\":\n    main()\n-> removed",
);
pub const BP_PY_INIT: HelpEntry = (
    "Python Trivial `__init__`",
    "Folds `__init__` methods whose body only contains `pass`, `...`, `super().__init__(...)`, or `self.x = x`. Keeps the signature!",
    "def __init__(self, x, y):\n    self.x = x\n    self.y = y\n->\ndef __init__(self, x, y):\n    ...",
);

// --- Preview, Docs, Stats & Ignores ---
pub const SPLIT_PREVIEW: HelpEntry = (
    "Split Single-File View",
    "Shows ONE selected file side-by-side: RAW on the left, COMPRESSED/SKELETON on the right, with exact per-file token savings.",
    "Great for testing how each option affects real code.",
);
pub const STAT_TOGGLE_MODE: HelpEntry = (
    "Toggle Full <-> Skeleton",
    "Switches this specific file between Full source (`[F]`) and Skeleton/Signatures (`[S]`) to quickly shrink big files.",
    "Big service file ~6k tok -> click ->Skel -> ~650 tok!",
);
pub const STAT_DIFF: HelpEntry = (
    "Inspect Live Diff",
    "Opens this file in the side-by-side Raw | Output comparison view.",
    "See exactly what was removed or folded.",
);
pub const STAT_UNCHECK: HelpEntry = (
    "Uncheck File",
    "Removes this file from your selection and immediately recalculates tokens.",
    "1-click drop for a noisy file.",
);
pub const ADD_DOC: HelpEntry = (
    "Add Extra Context Doc",
    "Attach external `.md`, `.txt`, or `.prompt` instruction files (even outside your project folder).",
    "system_prompt.md, architecture_notes.txt",
);
pub const FAST_SKIP_BIN: HelpEntry = (
    "Fast-Skip Binary Extensions",
    "Skips known binary file types (images, audio, video, zips, exe/dll/so, fonts, pdf, sqlite, ml weights) BEFORE even opening them.",
    ".png, .exe, .zip, .wasm, .pdf, .safetensors -> skipped fast",
);
pub const RESET_IGNORES: HelpEntry = (
    "Reset Ignore Lists to Defaults",
    "Restores the built-in comprehensive ignore lists for JS/TS, Python, Go, Rust, C/C++, C#/.NET, PHP, JVM, Dart, Swift, etc.",
    "Useful after upgrading or if you removed a rule by mistake.",
);
pub const IGN_DIRS: HelpEntry = (
    "Ignored Directories / Globs",
    "Folders hidden from the tree by default. Leading dots are preserved (`.next`). Supports `*` wildcards and nested paths (`bootstrap/cache`). `src/bin` is kept safe from plain `bin`.",
    "Examples: node_modules, .venv, cmake-build-*, bootstrap/cache",
);
pub const IGN_FILES: HelpEntry = (
    "Ignored Files / Lockfiles / Globs",
    "Auto-generated files, lockfiles, sourcemaps, minified bundles, and OS junk hidden by default so they never burn LLM tokens.",
    "Examples: Cargo.lock, package-lock.json, *.min.js, *.map",
);