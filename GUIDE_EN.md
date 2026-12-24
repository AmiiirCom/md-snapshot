# Complete `md-snapshot` Settings Guide (`v0.3.0`)

This guide explains every button, tab, and option across **Compression**, **Skeleton / Signatures**, **Boilerplate Removal**, and **Ignores**, complete with `Before → After` examples.

> **Note:** Every change in `Compressor & Skeleton` applies **live** from an in-memory RAM cache. The exact token difference from your last toggle appears as `Δ` in the bottom bar and tab header (`Δ -420` means saved tokens, `Δ +120` means added tokens).

---

## 1. Top Toolbar & Output Formats

| Control | Purpose |
|---|---|
| `Open Folder` | Pick a project directory. All files start **unchecked** so you choose exactly what gets packed. (Drag & Drop is also supported.) |
| `Refresh` | Re-index the directory tree from disk while keeping your currently checked files. |
| `Cancel` | Immediately abort an ongoing folder index or compression job. |
| `Copy` | Copies the full generated snapshot (not limited to preview truncation) to your clipboard. |
| `Save` | Saves the full generated snapshot to disk (`.txt`, `.xml`, or `.md`). |

### Output Formats

- **`Compact`** *(default — fewest tokens)*: Minimal 1-line `@f path` delimiters instead of verbose Markdown/XML wrappers. If file content collides with `@f `, the prefix automatically escalates to `@@`, etc.
  ```text
  @tree
  src/: main.rs, lib.rs
  @f src/main.rs
  fn main() {}
  ```

- **`Compact XML`**: Wraps files in `<f p="...">` tags; very reliable for Claude and coding agents. Only wraps bodies in `CDATA` when `<`, `&`, or `]]>` is present.
  ```xml
  <ctx>
  <t>
  src/: a.rs
  </t>
  <f p="src/a.rs">
  fn hi() {}
  </f>
  </ctx>
  ```

- **`Markdown`**: Human-readable headings with adaptive backtick fences (expands outer fence automatically when code contains ```` ``` ````).
  ```markdown
  ## `src/a.rs`
  ```rust
  fn hi() {}
  ```
  ```

---

## 2. Main Tabs

- **`Preview`**: Virtualized view of the final output (up to 40,000 lines; Copy/Save always exports everything). Toggle `Split single-file view (Raw | Output)` to inspect one file side-by-side.
- **`Compressor & Skeleton`**: All token-reduction, Skeleton/Signatures, and Boilerplate controls plus the live single-file diff box.
- **`Tree`**: Human-readable nested ASCII tree containing **only checked files** (`[S]` = Skeleton, `[dup]` = duplicate).
- **`Stats & Hogs`**: Savings summary, KB/token before-and-after metrics, `128k` / `200k` context usage bars, and top token-heavy files with 1-click `→Skel` / `→Full`, `Diff`, and `x` (uncheck) buttons.
- **`Skipped (N)`**: Files skipped during packing (binary, non-UTF-8, oversized) plus directory read/symlink warnings.
- **`Docs (N)`**: Attach external instruction files (`.md`, `.txt`, `.prompt`) such as `rules.md` to prepend before your codebase.
- **`Ignores`**: Manage ignored directories, lockfiles, binary extensions, and wildcard glob patterns.

---

## 3. Left Panel (File Tree Controls)

| Control | Description & Example |
|---|---|
| `All` | Checks every visible non-ignored file in the tree. |
| `None` | Unchecks all files and clears the output. |
| `Exp` / `Col` | Expands or collapses all subdirectories under root. |
| `Sel→F` | Switches all checked files to **Full** mode (`[F]` — complete code, after compression). |
| `Sel→S` | Switches all checked files to **Skeleton** mode (`[S]` — signatures & structure only). |
| `.gitignore` *(default: OFF)* | Applies nested `.gitignore` rules. Dotfiles such as `.env` remain visible unless explicitly ignored. |
| `Show ign` *(default: OFF)* | Shows ignored folders/files in gray with reason tags (e.g. `node_modules/ [ignored dir]`) **without** recursing inside heavy folders. |
| `Skip tests` *(default: OFF)* | Hides common test files and folders (`*.test.*`, `*.spec.*`, `*_test.go`, `*_test.rs`, `*_test.py`, `test_*.py`, `*.snap`, `__tests__/`, `__mocks__/`). |
| `Search...` | Live substring filter over file names and relative paths; matching parent directories expand automatically. |
| `[F]` / `[S]` badge per row | Toggles Full vs Skeleton mode for that file or recursively for a folder. |

> **Token badge colors in the tree:** gray (`<1.5k`), yellow (`1.5k–5k`), pink/red (`5k+` tokens).

---

## 4. `Compression Pipeline` Section

### Quick Profiles

| Profile | What It Enables | Best For |
|---|---|---|
| `Raw` | Everything OFF | Exact formatting, comments, or line-number debugging. |
| `Lean` *(default)* | Comment strip, `Max 1` blank, `Tab`, blob/array folding, JSON minify, file & license dedup, compact grouped tree | Great balance between token savings and readability. |
| `Aggressive` | `Lean` + remove all blanks, strip brace-lang indent, strip imports & tests, minify punctuation/CSS/HTML/XML, repeated-block dedup, path aliasing | Heavy compression for medium-to-large repos. |
| `Extreme` | `Aggressive` + line joining (`Join lines`) + strip debug logs | Smallest possible full-code output. |

---

### `Blanks` (Empty Lines)

- **`Keep`**: Preserves all blank lines as-is.
- **`Max 1`** *(default)*: Collapses 2 or more consecutive blank lines into 1.
- **`Remove`**: Deletes every blank line to eliminate wasted newline tokens.

```rust
// Keep          // Max 1       // Remove
fn a() {}        fn a() {}      fn a() {}
                                fn b() {}
                 fn b() {}
fn b() {}
```

### `Indent` (Leading Whitespace)

- **`Keep`**: Leaves leading spaces/tabs untouched.
- **`2sp`**: Converts 4-space indentation levels to 2 spaces. Skipped automatically for Python, YAML, and Makefiles.
- **`Tab`** *(default)*: Replaces each indentation level (2 or 4 spaces) with `\t`.
- **`Strip`**: Removes all leading indentation in brace languages (Rust, Go, C, C++, C#, JS, TS, PHP, Java, Kotlin, Swift, Dart, Zig, Scala, CSS, JSON). **Never applied to Python, YAML, Makefiles, Sass, etc.**

```rust
// Before (4 spaces)      // Tab                 // Strip
if ok {                   if ok {              if ok {
    run();                \trun();             run();
}                         }                    }
```

---

### Compression Checkboxes (All 17)

#### 1. `Strip comments` *(default: ON in Lean)*
Removes comments via a language-aware scanner. Preserves string literals, URLs (`"https://..."`), Rust `#[attrs]`, PHP `#[Attr]`, and Markdown `# Heading`.
```rust
// Before
let url = "https://example.com"; // helper note
// After
let url = "https://example.com";
```

#### 2. `Keep doc comments` *(default: OFF in Lean — active when `Strip comments` is ON)*
Preserves doc comments (`///`, `//!`, `/** ... */`, and Python docstrings) while removing regular comments.
```rust
// Before
/// Returns user balance
// temporary hack
pub fn balance() -> u64 { 0 }
// After
/// Returns user balance
pub fn balance() -> u64 { 0 }
```

#### 3. `Strip imports/use/#include` *(default: OFF in Lean)*
Removes `import`, `use`, `using`, and `#include` lines in Full mode (keeps re-exports like Rust `pub use` and JS/TS `export`).
```ts
// Before
import { useState } from 'react';
export function Counter() { return useState(0); }
// After
export function Counter() { return useState(0); }
```

#### 4. `Strip test blocks` *(default: OFF in Lean)*
Removes embedded test code inside source files:
- **Rust**: `#[cfg(test)]`, `#[test]`, `#[tokio::test]`, `#[async_std::test]`
- **Go**: `func Test*`, `func Benchmark*`, `func Fuzz*`, `func Example*`
- **Python**: `def test_*`, `async def test_*`, `class Test*`
- **JS/TS**: `describe(...)`, `it(...)`, `test(...)`
- **C/C++**: `TEST(...)`, `TEST_F(...)`, `TEST_P(...)`, `TEST_CASE(...)`
- **C#**: `[Test]`, `[Fact]`, `[Theory]`
- **PHP**: `function test*`, `#[Test]`

#### 5. `Strip debug logs` *(default: OFF)*
Removes standalone debug/trace logging calls: `console.log/debug/trace`, `dbg!`, `log::trace!/debug!`, `tracing::trace!/debug!`, `logging.debug`, `logger.debug`, `log.Printf/Println`, `var_dump`, `error_log`, `Debug.WriteLine`, `Trace.WriteLine`.
```ts
// Before
console.debug("user=", user);
return user.id;
// After
return user.id;
```

#### 6. `Fold base64 / SVG blobs` *(default: ON in Lean)*
Collapses `data:...;base64,...` (`>64` chars), numeric SVG `<path d="...">` data (`>100` chars), and single-token quoted blobs (`>180` chars) to a short length placeholder.
```html
<!-- Before -->
<img src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAA..."/>
<!-- After -->
<img src="data:image/png;base64,[...4200c]"/>
```

#### 7. `Collapse long arrays` *(default: ON in Lean)*
Shortens pure-literal arrays (numbers, short strings, `true/false/null/None`) containing **16+ items** and `>140` characters.
```js
// Before
const table = [0, 1, 2, 3, 4, 5, ..., 255];
// After
const table = [0,1,2,...+252];
```

#### 8. `Minify punctuation` *(default: OFF in Lean)*
Strips redundant spaces around operators and delimiters (`=`, `,`, `;`, `{`, `}`, `(`, `)`, `+`, `-`, `:`, etc.) outside strings and comments. Preserves C/C++ `#preprocessor` lines verbatim and CSS `calc(...)` spacing.
```js
// Before
let total = a + b * (c - 1);
// After
let total=a+b*(c-1);
```

#### 9. `Join lines (brace langs)` *(default: OFF in Lean)*
Joins consecutive lines up to ~220 chars wide to eliminate newline tokens. Safely skips Python, Go (ASI), YAML, Shell, `#preprocessor` lines, and lines with `//` comments.
```rust
// Before
let a = 1;
let b = 2;
return a + b;
// After
let a=1;let b=2;return a+b;
```

#### 10. `Minify JSON` *(default: ON in Lean)*
Removes all pretty-print whitespace and newlines from `.json` files outside string values.
```json
// Before
{
  "name": "app",
  "ok": true
}
// After
{"name":"app","ok":true}
```

#### 11. `Minify CSS/HTML/XML` *(default: OFF in Lean)*
Minifies CSS (keeping `calc()` spaces intact) and collapses inter-tag whitespace in HTML/XML (preserving `<pre>`, `<textarea>`, and `<script>` blocks).
```css
/* Before */
.btn {
  color: red;
  padding: 4px;
}
/* After */
.btn{color:red;padding:4px;}
```

#### 12. `SHA-256 file dedup` *(default: ON in Lean)*
After optimization, replaces duplicate files with a concise reference pointer to the first occurrence.
```text
@d b/utils.rs=a/utils.rs
```

#### 13. `Dedup license headers` *(default: ON in Lean)*
When `Strip comments` is **OFF**, extracts repeated copyright/license comment headers shared by 2+ files once as `@l1` and references them via `[l1]`.

#### 14. `Dedup repeated blocks` *(default: OFF in Lean)*
Detects identical 4-line code chunks (`>=120` chars) appearing across 2+ files and replaces them with `[b1]` **only** when net token savings are positive.

#### 15. `Abbreviate dir paths` *(default: OFF in Lean)*
Replaces long repeated directory prefixes (2+ files) with short aliases (`$a`, `$b`) in `Compact` and `Compact XML` formats — **only** when net savings are positive.
```text
@p $a=src/components/features/auth
@f $a/Login.tsx
@f $a/Register.tsx
```

#### 16. `Compact grouped tree` *(default: ON in Lean)*
Groups sibling files onto one line per directory (~60–75% smaller tree section).
```text
// Standard                     // Compact
├── src/ui/chips.rs             src/ui/: chips.rs, file_tree.rs*, theme.rs
├── src/ui/file_tree.rs [S]
└── src/ui/theme.rs
```

#### 17. `Include skipped list` *(default: OFF)*
Appends skipped/omitted files to the exported snapshot. OFF by default to save tokens.

### Limits & Default File Mode

- **`Max file (KB)`** *(default: `512 KB`, range `16–16384`)*: Skips individual files larger than this cap.
- **`Max output (MB)`** *(default: `10 MB`, range `1–200`)*: Safety ceiling on total combined output.
- **`Default new file`**: Choose whether newly indexed files start in `Full` (`[F]`) or `Skeleton` (`[S]`) mode.

---

## 5. `Skeleton / Signatures Extractor` Section

**Skeleton** mode drops function bodies and keeps types, structure, and signatures (typically **70–95%** smaller). If a skeleton would ever be longer than the original file, the original text is kept automatically.

**Supported languages:** Python, Go, Rust, C, C++, C#, JavaScript, TypeScript, PHP, Java, Kotlin, Swift, Dart, Zig, Scala, plus outlines/schemas for Markdown (headings), JSON (compact schema), SQL (DDL only), TOML/YAML/INI, CSS (selectors & `--var`), Vue/Svelte, and HTML/XML.

### Skeleton Profiles

- **`Detailed`**: Keeps all visibility, imports, decorators/attrs, doc comments, fields, constants, generics, defaults, and call/error flow hints.
- **`API Only`** *(default)*: `Public/Export` only; keeps types, fields, constants, functions, impls, namespaces; inlines structs & enums; drops imports, docs, attrs, and defaults.
- **`Ultra Map`**: Maximum compression — `Public/Export` types & signatures only; strips fields, param names, generics, modifiers, and trailing `;`.

### `Visibility`

- **`All`**: Includes both public and private items.
- **`Public/Export`** *(default)*:
  - **Rust**: `pub` / `pub(...)`
  - **Go**: Uppercase leading identifier (`Handle` kept, `helper` dropped)
  - **JS/TS**: Top-level `export` only; inside classes skips `private`, `#private`, and `_internal`
  - **C/C++**: Drops file-scope `static`; inside classes respects `public:` / `protected:` / `private:`
  - **PHP**: Top-level classes/functions are public; inside classes keeps `public` (or unmarked) members
  - **C#/Java/Kotlin/Swift/Dart**: Keeps `public` / `protected`, drops `private`
  - **Python**: Non-`_` names plus dunder methods like `__init__`

### `Body`

- **`Drop (;)`** *(default)*: `pub fn save(x:i32)->bool;` (Python: `: ...`)
- **`Ultra`**: Drops the trailing `;` / `: ...` as well: `pub fn save(x:i32)->bool`
- **`Preview` + slider `1L..10L`**: Keeps the first `N` non-empty lines of each function body:
  ```rust
  pub fn pay(x:i32){if x<=0 {return Err(Bad);} ...}
  ```

### Skeleton Checkboxes (All 21)

| Option | Default (`API Only`) | Effect / Example |
|---|---|---|
| `Keep types/classes/structs` | ON | Keeps `struct`, `class`, `enum`, `interface`, `trait`, `type`, `typedef` |
| `Keep fields/properties/variants` | ON | ON: `struct User{id:u64,name:String}` / OFF: `struct User` |
| `Keep functions/methods` | ON | OFF: keeps data models/types only |
| `Keep impl/extensions` | ON | Keeps Rust `impl` and Swift `extension` blocks |
| `Keep constants/#define` | ON | Keeps `const`, `static`, `#define`, `#pragma`, and top-level Python assignments |
| `Keep mod/namespace/pkg` | ON | OFF: removes wrapper blocks and flattens their contents |
| `Keep imports/#include` | OFF | Includes `import`/`use`/`#include` statements in Skeleton |
| `Keep attrs/decorators` | OFF | `#[derive(Debug)]`, `#[Route]`, `[ApiController]`, `@dataclass` |
| `Keep doc comments` | OFF | Keeps `///`, `//!`, `/** ... */`, and Python docstrings above signatures |
| `Keep tests in skeleton` | OFF | OFF: strips tests before extracting signatures |
| `Keep param names` | ON | OFF: `fn fetch(user_id:u64, limit:usize)` → `fn fetch(u64,usize)` |
| `Keep param types` | ON | OFF: `def save(user:User, dry:bool)` → `def save(user,dry)` |
| `Keep return types` | ON | OFF: `pub fn load(id:u64)->Result<User,Err>;` → `pub fn load(id:u64);` |
| `Keep generics / where` | ON | OFF: `fn map<T:Clone>(x:T) where T:Send;` → `fn map(x:T);` |
| `Keep default values` | OFF | ON: `def run(timeout:int=30)` / OFF: `def run(timeout:int)` |
| `Keep modifiers` | ON | OFF: strips `async`, `unsafe`, `virtual`, `override`, `final`, `readonly`, `inline`, `constexpr`, `static`, `abstract`, `internal`; shortens `pub(crate)` → `pub` |
| `Call/err flow hints` | OFF | `pub fn checkout(id:u64); // ->db.get,charge,log\|err\|await` |
| `1-line signatures` | ON | Collapses multi-line signatures onto a single line |
| `Inline structs/classes` | ON | `struct User{id: u64,name: String}` (when `<=240` chars) |
| `Inline enums` | ON | `enum Role{Admin,User,Guest}` |
| `Drop empty impl/ns` | ON | Drops `impl` or `namespace` blocks emptied by filtering |

---

## 6. `Boilerplate Removal` Section (All 11 OFF by Default)

Every boilerplate rule is **strictly opt-in**. Use `All OFF` / `All ON` to toggle the entire group at once.

| Option | Languages | `Before → After` Example |
|---|---|---|
| `Divider lines (// ===)` | All | `// ==========` / `# ----------` → removed (preserves `# Heading`, `///`, `#[attr]`) |
| `C/C++ include guards` | C / C++ | `#ifndef APP_H` / `#define APP_H` / `int run();` / `#endif` → `int run();` *(only when `#endif` is at EOF)* |
| `Go fold if err != nil` | Go | `if err != nil {\n    return nil, err\n}` → `if err!=nil{ret nil,err}` *(leaves `else` blocks untouched)* |
| `Rust trivial impls` | Rust | Short (`<=25` lines) `impl Default / Debug / Display / From / Into / TryFrom / AsRef / Deref / Error` → `impl Default for Cfg{/*...*/}` |
| `Rust extern crate` | Rust | `extern crate serde;` → removed |
| `PHP strict_types` | PHP | `declare(strict_types=1);` → removed |
| `OOP getters/setters` | Java, C#, PHP, JS, TS, Kotlin, Dart, C++ | `public String getName() { return this.name; }` → removed *(keeps methods with validation/logic)* |
| `OOP trivial ctors` | JS, TS, PHP | `constructor(a, b) { this.a = a; this.b = b; }` → `constructor(a, b){/*assign*/}` *(keeps signature)* |
| `JS directives/barrels` | JS / TS | Strips `'use strict'`, `'use client'`, `'use server'` and compacts pure `export * from './a';` barrels to `reexports: ./a, ./b` |
| `Python __main__ guard` | Python | Drops the entire `if __name__ == "__main__": ...` block |
| `Python trivial __init__` | Python | `def __init__(self, x, y):\n    self.x = x\n    self.y = y` → `def __init__(self, x, y):\n    ...` |

---

## 7. `Ignores` Tab

- **`Fast-skip binary extensions`** *(default: ON)*: Skips images, video, audio, archives, binaries/libs, fonts, PDFs, databases, and ML weights (`.safetensors`, `.gguf`, etc.) **before** opening them.
- **`Ignored Directories / Globs`**: Preserves leading dots (`.next`, `.venv`), supports `*` wildcards (`cmake-build-*`, `bazel-*`, `*.egg-info`) and nested paths (`bootstrap/cache`, `wwwroot/lib`). Rust/Go `src/bin` is protected from the plain `bin` rule.
- **`Ignored Files / Lockfiles / Globs`**: Pre-populated with lockfiles (`Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`, `uv.lock`, `poetry.lock`, `composer.lock`, `go.sum`, …), `*.min.*`, `*.map`, generated files, `Thumbs.db`, and `.DS_Store`.
- **`Reset Defaults`**: Restores the full built-in ignore lists.

---

## 8. Quick Recommended Workflows

1. **Focused Coding / Debugging (Maximum Accuracy)**
   - Check only the 2–5 relevant files as `[F]`.
   - Format: `Compact` or `Compact XML` (great for Claude).
   - Profile: `Lean` (or `Raw` if exact line numbers matter).
2. **Whole-Architecture Context (Minimal Tokens)**
   - Check all source files and click `Sel→S`.
   - Skeleton: `API Only` + enable `Call/err flow hints`.
   - Switch only the 1–2 core files back to `[F]`.
3. **Huge Codebases (Absolute Minimum Tokens)**
   - Format: `Compact` + enable `Abbreviate dir paths`.
   - Compression: `Aggressive` or `Extreme`.
   - Skeleton: `Ultra Map` for supporting files.
   - Boilerplate: enable the rules matching your stack.
   - Open `Stats & Hogs` and trim any file taking >15% of total tokens with `→Skel` or `x`.

---

## 9. Settings & Crash Log Paths

- **Settings (`settings.conf`):**
  - Windows: `%APPDATA%\md-snapshot\settings.conf`
  - macOS: `~/Library/Application Support/md-snapshot/settings.conf`
  - Linux: `$XDG_CONFIG_HOME/md-snapshot/settings.conf` (or `~/.config/md-snapshot/settings.conf`)
- **Crash log:** `md-snapshot-crash.log` inside your OS temp directory (a native error dialog is also shown on unexpected panics).
