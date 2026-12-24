# 📦 md-snapshot

> **Fast, lightweight desktop app to pack your codebase into a single ultra-compact file for AI chatbots.**  
> Built with **Rust**, **egui**, and **eframe** — no Electron bloat.

[![Release](https://img.shields.io/github/v/release/AmiiirCom/md-snapshot?style=flat-square&color=89b4fa)](https://github.com/AmiiirCom/md-snapshot/releases)
[![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-informational?style=flat-square)](https://github.com/AmiiirCom/md-snapshot/releases)

📖 **Documentation:** [English Guide (`GUIDE_EN.md`)](GUIDE_EN.md) | [راهنمای فارسی (`GUIDE_FA.md`)](GUIDE_FA.md)

---

## 🌟 Why md-snapshot?

Coding a real project with AI coding agents is great — until you hit tight usage limits or expensive subscription bills. Regular AI chatbots (**ChatGPT**, **Claude**, **Gemini**, **DeepSeek**) are far more accessible, yet manually copy-pasting files wastes time, burns tokens on junk (`node_modules`, lockfiles, comments, boilerplate), and leaves the model blind to your project structure.

**md-snapshot** solves that by turning your selected project files — along with your **directory structure and relative paths** — into **one heavily compressed file** ready to upload directly into chat (or copy & paste in one click).

---

## 🚀 Key Features

### 🌿 Fast, Virtualized File Tree (Full Manual Control)
- **Starts Cleanly Unchecked**: Open a folder (or Drag & Drop) and pick the exact files you want — zero preset guesswork.
- **Per-File / Per-Folder Mode (`[F]` / `[S]`)**: Send core files as **Full** source code (`[F]`) and supporting files as **Skeleton / Signatures** (`[S]`) so the model sees your whole architecture at a fraction of the tokens. Bulk switch with `Sel→F` / `Sel→S`.
- **Tri-State Checkboxes & Instant Search**: Smooth `show_rows` virtualization for large repositories, vector-drawn checkboxes (no missing glyph boxes), live substring search that auto-expands matching parents.
- **Hidden Files & Smart Visibility**: Dotfiles like `.env` and `.github` stay visible unless explicitly ignored. Toggle `.gitignore` inheritance, lazy `Show ign` (shows ignored dirs without recursing into them), and `Skip tests`.
- **Single-Pass Async Indexing**: Non-blocking background tree builder with cancellation, symlink cycle detection, and access warnings reported in the `Skipped` tab.

### 🗜️ Deep Token Compression Studio (Live Preview)
- **Instant Live Feedback**: Cached raw files in RAM mean toggling any option recalculates in milliseconds — showing exact token delta (`Δ`), total savings `%`, and a **side-by-side `Raw | Compressed` single-file diff**.
- **Quick Profiles**: `Raw`, `Lean` *(default)*, `Aggressive`, and `Extreme`.
- **Fine-Grained Selectable Controls**:
  - **Language-aware comment stripping** (preserves strings, URLs, Rust `#[attrs]`, PHP `#[Attr]`, and Markdown `#` headings) with optional `Keep doc comments`
  - **Blank lines** (`Keep` / `Max 1` / `Remove`) and **Indentation** (`Keep` / `2sp` / `Tab` / `Strip` for brace languages — safely skips Python, YAML, Makefiles)
  - **Strip** `import`/`use`/`using`/`#include`, test blocks, and debug logs
  - **Fold** base64 data URIs, long SVG `<path d="...">` blobs, and long pure-literal arrays (`[0,1,2,...+252]`)
  - **Safe punctuation minification** (preserves `#preprocessor` lines and CSS `calc()` spacing) and **line joining** for safe brace languages (skips Python, Go ASI, YAML, Shell, `//` lines)
  - **Minify** JSON, CSS, HTML, and XML
  - **Deduplication**: SHA-256 identical file dedup, repeated license header extraction, net-positive cross-file repeated block dedup (`[b1]`), and net-positive directory path aliasing (`$a`)
  - **Compact grouped tree** (`src/ui/: chips.rs, file_tree.rs*, theme.rs`)
  - Configurable `Max file (KB)` and `Max output (MB)` caps; skipped list omitted from output by default

### 🦴 Configurable Multi-Language Skeleton / Signatures Extractor
Extract structural maps and API signatures instead of full function bodies (automatically falls back to original text if the skeleton would not save space).

- **Languages**: **Python**, **Go**, **Rust**, **C**, **C++**, **C#**, **JavaScript**, **TypeScript**, **PHP**, **Java**, **Kotlin**, **Swift**, **Dart**, **Zig**, **Scala**, plus outlines/schemas for **Markdown**, **JSON**, **SQL**, **TOML/YAML/INI**, **CSS**, **Vue/Svelte**, and **HTML/XML**.
- **Profiles**: `Detailed`, `API Only` *(default)*, and `Ultra Map`.
- **Individually Toggleable Options**:
  - Visibility (`All` vs `Public/Export` — handles Rust `pub`, Go uppercase, JS/TS `export`, C/C++ `public:`/non-`static`, PHP top-level & `public`, C#/Java visibility, Python non-`_` + dunders)
  - Body mode (`Drop (;)`, `Ultra`, or `Preview` first `1–10` lines) + optional **call/error flow hints** (`// ->db.get,charge|err|await`)
  - Keep/drop types, fields/properties/variants, functions, `impl`/extensions, constants/`#define`, namespaces/`mod`/`package`, imports, attributes/decorators, doc comments, tests
  - Signature compression: param names, param types, return types, generics/`where`, default values, modifiers (`async`, `virtual`, `override`, `static`, …), 1-line signatures, inline structs/enums, drop empty containers

### 🧹 Opt-In Boilerplate Removal (All OFF by Default)
11 individually selectable rules with `All OFF` / `All ON` buttons:
- Visual divider lines (`// ====`, `# ----`)
- C/C++ matching include guards (`#ifndef` / `#define` / `#endif`)
- Go `if err != nil { return ..., err }` folding
- Rust short trivial trait impls (`Default`, `Debug`, `Display`, `From`, …) & legacy `extern crate`
- PHP `declare(strict_types=1);`
- OOP single-statement trivial getters/setters & trivial/empty constructors
- JS/TS `'use strict'/'use client'/'use server'` & pure barrel re-export files
- Python `if __name__ == "__main__":` guard & trivial `__init__`

### 📑 Multi-Format Output
- **Compact (`.txt`)** *(default — fewest tokens)*: Minimal 1-line `@f path` delimiters with collision-safe prefixing.
- **Compact XML (`.xml`)**: Lean `<f p="...">` tags optimized for Claude and coding agents (CDATA only when `<`, `&`, or `]]>` appears).
- **Markdown (`.md`)**: Readable headings with adaptive backtick fences.

### 🛡️ Smart Defaults, Performance & UX
- **Comprehensive Default Ignores**: Covers library/build/cache directories across **JS/TS**, **Python**, **Go**, **Rust**, **C/C++**, **C#/.NET**, **PHP** (Laravel/Symfony/PHPUnit), **JVM**, **Dart/Flutter**, **Swift**, **Ruby**, and **Elixir** — plus lockfiles (`Cargo.lock`, `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`, `uv.lock`, `poetry.lock`, `go.sum`, `composer.lock`, …), minified bundles, sourcemaps, generated code, OS junk, and fast-skipped binary extensions. Supports leading dots (`.next`), `*` wildcards, nested paths (`bootstrap/cache`), and protects `src/bin`.
- **`Stats & Hogs` Tab**: BPE-aware token estimator, `128k` / `200k` context usage bars, and heaviest files list with 1-click `→Skel` / `→Full`, `Diff`, and uncheck actions.
- **Built-in Help**: Hover over any option in the UI to view a plain explanation and a `Before → After` example.
- **Extra Context Docs & Drag & Drop**: Drop a project folder or attach external `.md` / `.txt` / `.prompt` instruction files.
- **Reliable & Persistent**: Bounded parallel scanning, UTF-8-safe truncation, virtualized output preview (up to 40,000 lines; Copy/Save always exports full content), panic hook with crash log (`md-snapshot-crash.log`), and automatic settings persistence (`settings.conf`).

---

## 📚 Documentation

- **Persian Full Settings Guide (with `Before → After` examples for every option):**  
  👉 **[`GUIDE_FA.md`](GUIDE_FA.md)**

Settings are automatically saved to:
- **Windows:** `%APPDATA%\md-snapshot\settings.conf`
- **macOS:** `~/Library/Application Support/md-snapshot/settings.conf`
- **Linux:** `$XDG_CONFIG_HOME/md-snapshot/settings.conf` (or `~/.config/md-snapshot/settings.conf`)

---

## 📥 Download & Installation

Pre-compiled binaries are automatically built via GitHub Actions for every release tag:

👉 **[Download Latest Release](https://github.com/AmiiirCom/md-snapshot/releases/latest)**

| OS | Asset | Architecture |
|---|---|---|
| **Windows** | `md-snapshot-windows-x86_64.zip` | x86_64 |
| **Linux (Ubuntu/Debian)** | `md-snapshot-linux-x86_64.tar.gz` | x86_64 |
| **macOS** | `md-snapshot-macos-arm64.tar.gz` | Apple Silicon (arm64) |

---

## 🛠️ Building from Source

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) **1.85+** (required for Rust `edition = "2024"`)
- **Windows**: [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get update
  sudo apt-get install -y pkg-config libglib2.0-dev libgtk-3-dev libx11-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)

### Build & Test
```bash
git clone https://github.com/AmiiirCom/md-snapshot.git
cd md-snapshot
cargo test
cargo build --release
```

The compiled binary will be available at `target/release/md-snapshot` (or `md-snapshot.exe` on Windows).

---

## 📄 License

Dual-licensed under **MIT** or **Apache-2.0**. See [LICENSE](LICENSE) for details.
