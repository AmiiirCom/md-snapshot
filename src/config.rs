use crate::boilerplate::BoilerplateOptions;
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputFormat {
    Compact,
    CompactXml,
    Markdown,
}

impl OutputFormat {
    pub fn label(&self) -> &'static str {
        match self {
            OutputFormat::Compact => "Compact",
            OutputFormat::CompactXml => "Compact XML",
            OutputFormat::Markdown => "Markdown",
        }
    }
    pub fn extension(&self) -> &'static str {
        match self {
            OutputFormat::Compact => "txt",
            OutputFormat::CompactXml => "xml",
            OutputFormat::Markdown => "md",
        }
    }
    fn as_key(self) -> &'static str {
        match self {
            OutputFormat::Compact => "compact",
            OutputFormat::CompactXml => "xml",
            OutputFormat::Markdown => "markdown",
        }
    }
    fn from_key(s: &str) -> Self {
        match s {
            "xml" => OutputFormat::CompactXml,
            "markdown" | "md" => OutputFormat::Markdown,
            _ => OutputFormat::Compact,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileMode {
    Full,
    Skeleton,
}

impl FileMode {
    pub fn as_key(self) -> &'static str {
        if self == FileMode::Skeleton { "skeleton" } else { "full" }
    }
    pub fn from_key(s: &str) -> Self {
        if s == "skeleton" { FileMode::Skeleton } else { FileMode::Full }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlankLineMode {
    Keep,
    MaxOne,
    RemoveAll,
}

impl BlankLineMode {
    pub fn label(&self) -> &'static str {
        match self {
            BlankLineMode::Keep => "Keep",
            BlankLineMode::MaxOne => "Max 1",
            BlankLineMode::RemoveAll => "Remove",
        }
    }
    fn as_key(self) -> &'static str {
        match self {
            BlankLineMode::Keep => "keep",
            BlankLineMode::MaxOne => "max1",
            BlankLineMode::RemoveAll => "none",
        }
    }
    fn from_key(s: &str) -> Self {
        match s {
            "keep" => BlankLineMode::Keep,
            "none" => BlankLineMode::RemoveAll,
            _ => BlankLineMode::MaxOne,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndentMode {
    Keep,
    TwoSpaces,
    Tab,
    StripBraceLangs,
}

impl IndentMode {
    pub fn label(&self) -> &'static str {
        match self {
            IndentMode::Keep => "Keep",
            IndentMode::TwoSpaces => "2sp",
            IndentMode::Tab => "Tab",
            IndentMode::StripBraceLangs => "Strip",
        }
    }
    fn as_key(self) -> &'static str {
        match self {
            IndentMode::Keep => "keep",
            IndentMode::TwoSpaces => "2sp",
            IndentMode::Tab => "tab",
            IndentMode::StripBraceLangs => "strip",
        }
    }
    fn from_key(s: &str) -> Self {
        match s {
            "keep" => IndentMode::Keep,
            "2sp" => IndentMode::TwoSpaces,
            "strip" => IndentMode::StripBraceLangs,
            _ => IndentMode::Tab,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisibilityFilter {
    All,
    PublicOnly,
}

impl VisibilityFilter {
    pub fn label(&self) -> &'static str {
        match self {
            VisibilityFilter::All => "All",
            VisibilityFilter::PublicOnly => "Public/Export",
        }
    }
    fn as_key(self) -> &'static str {
        if self == VisibilityFilter::PublicOnly { "pub" } else { "all" }
    }
    fn from_key(s: &str) -> Self {
        if s == "pub" { VisibilityFilter::PublicOnly } else { VisibilityFilter::All }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyMode {
    Drop,
    SignatureOnly,
    Preview,
}

impl BodyMode {
    pub fn label(&self) -> &'static str {
        match self {
            BodyMode::Drop => "Drop (;)",
            BodyMode::SignatureOnly => "Ultra",
            BodyMode::Preview => "Preview",
        }
    }
    fn as_key(self) -> &'static str {
        match self {
            BodyMode::Drop => "drop",
            BodyMode::SignatureOnly => "sig",
            BodyMode::Preview => "prev",
        }
    }
    fn from_key(s: &str) -> Self {
        match s {
            "sig" => BodyMode::SignatureOnly,
            "prev" => BodyMode::Preview,
            _ => BodyMode::Drop,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkeletonOptions {
    pub visibility: VisibilityFilter,
    pub keep_imports: bool,
    pub keep_macros_attrs: bool,
    pub keep_doc_comments: bool,
    pub keep_tests: bool,
    pub keep_types: bool,
    pub keep_fields: bool,
    pub keep_constants: bool,
    pub keep_functions: bool,
    pub keep_impl_blocks: bool,
    pub keep_namespaces: bool,
    pub keep_param_names: bool,
    pub keep_param_types: bool,
    pub keep_return_types: bool,
    pub keep_generics_where: bool,
    pub keep_default_values: bool,
    pub keep_modifiers: bool,
    pub body_mode: BodyMode,
    pub body_preview_lines: usize,
    pub keep_control_hints: bool,
    pub collapse_signatures_1line: bool,
    pub compact_struct_inline: bool,
    pub compact_enum_inline: bool,
    pub strip_empty_containers: bool,
}

impl SkeletonOptions {
    pub fn detailed() -> Self {
        Self {
            visibility: VisibilityFilter::All,
            keep_imports: true,
            keep_macros_attrs: true,
            keep_doc_comments: true,
            keep_tests: false,
            keep_types: true,
            keep_fields: true,
            keep_constants: true,
            keep_functions: true,
            keep_impl_blocks: true,
            keep_namespaces: true,
            keep_param_names: true,
            keep_param_types: true,
            keep_return_types: true,
            keep_generics_where: true,
            keep_default_values: true,
            keep_modifiers: true,
            body_mode: BodyMode::Drop,
            body_preview_lines: 2,
            keep_control_hints: true,
            collapse_signatures_1line: true,
            compact_struct_inline: false,
            compact_enum_inline: false,
            strip_empty_containers: true,
        }
    }

    pub fn api_only() -> Self {
        Self {
            visibility: VisibilityFilter::PublicOnly,
            keep_imports: false,
            keep_macros_attrs: false,
            keep_doc_comments: false,
            keep_tests: false,
            keep_types: true,
            keep_fields: true,
            keep_constants: true,
            keep_functions: true,
            keep_impl_blocks: true,
            keep_namespaces: true,
            keep_param_names: true,
            keep_param_types: true,
            keep_return_types: true,
            keep_generics_where: true,
            keep_default_values: false,
            keep_modifiers: true,
            body_mode: BodyMode::Drop,
            body_preview_lines: 2,
            keep_control_hints: false,
            collapse_signatures_1line: true,
            compact_struct_inline: true,
            compact_enum_inline: true,
            strip_empty_containers: true,
        }
    }

    pub fn ultra_map() -> Self {
        Self {
            visibility: VisibilityFilter::PublicOnly,
            keep_imports: false,
            keep_macros_attrs: false,
            keep_doc_comments: false,
            keep_tests: false,
            keep_types: true,
            keep_fields: false,
            keep_constants: false,
            keep_functions: true,
            keep_impl_blocks: true,
            keep_namespaces: false,
            keep_param_names: false,
            keep_param_types: true,
            keep_return_types: true,
            keep_generics_where: false,
            keep_default_values: false,
            keep_modifiers: false,
            body_mode: BodyMode::SignatureOnly,
            body_preview_lines: 1,
            keep_control_hints: false,
            collapse_signatures_1line: true,
            compact_struct_inline: true,
            compact_enum_inline: true,
            strip_empty_containers: true,
        }
    }
}

impl Default for SkeletonOptions {
    fn default() -> Self {
        Self::api_only()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OptimizationOptions {
    pub deduplication: bool,
    pub dedup_license_headers: bool,
    pub dedup_repeated_blocks: bool,
    pub strip_comments: bool,
    pub keep_doc_comments: bool,
    pub blank_lines: BlankLineMode,
    pub indent_mode: IndentMode,
    pub strip_imports: bool,
    pub strip_test_blocks: bool,
    pub strip_debug_logs: bool,
    pub fold_long_literals: bool,
    pub collapse_arrays: bool,
    pub minify_punctuation: bool,
    pub collapse_newlines: bool,
    pub minify_json: bool,
    pub minify_markup_css: bool,
    pub abbreviate_paths: bool,
    pub compact_tree: bool,
    pub include_omitted_in_output: bool,
}

impl OptimizationOptions {
    pub fn raw() -> Self {
        Self {
            deduplication: false,
            dedup_license_headers: false,
            dedup_repeated_blocks: false,
            strip_comments: false,
            keep_doc_comments: true,
            blank_lines: BlankLineMode::Keep,
            indent_mode: IndentMode::Keep,
            strip_imports: false,
            strip_test_blocks: false,
            strip_debug_logs: false,
            fold_long_literals: false,
            collapse_arrays: false,
            minify_punctuation: false,
            collapse_newlines: false,
            minify_json: false,
            minify_markup_css: false,
            abbreviate_paths: false,
            compact_tree: true,
            include_omitted_in_output: false,
        }
    }

    pub fn lean() -> Self {
        Self {
            deduplication: true,
            dedup_license_headers: true,
            dedup_repeated_blocks: false,
            strip_comments: true,
            keep_doc_comments: false,
            blank_lines: BlankLineMode::MaxOne,
            indent_mode: IndentMode::Tab,
            strip_imports: false,
            strip_test_blocks: false,
            strip_debug_logs: false,
            fold_long_literals: true,
            collapse_arrays: true,
            minify_punctuation: false,
            collapse_newlines: false,
            minify_json: true,
            minify_markup_css: false,
            abbreviate_paths: false,
            compact_tree: true,
            include_omitted_in_output: false,
        }
    }

    pub fn aggressive() -> Self {
        Self {
            deduplication: true,
            dedup_license_headers: true,
            dedup_repeated_blocks: true,
            strip_comments: true,
            keep_doc_comments: false,
            blank_lines: BlankLineMode::RemoveAll,
            indent_mode: IndentMode::StripBraceLangs,
            strip_imports: true,
            strip_test_blocks: true,
            strip_debug_logs: false,
            fold_long_literals: true,
            collapse_arrays: true,
            minify_punctuation: true,
            collapse_newlines: false,
            minify_json: true,
            minify_markup_css: true,
            abbreviate_paths: true,
            compact_tree: true,
            include_omitted_in_output: false,
        }
    }

    pub fn extreme() -> Self {
        Self {
            deduplication: true,
            dedup_license_headers: true,
            dedup_repeated_blocks: true,
            strip_comments: true,
            keep_doc_comments: false,
            blank_lines: BlankLineMode::RemoveAll,
            indent_mode: IndentMode::StripBraceLangs,
            strip_imports: true,
            strip_test_blocks: true,
            strip_debug_logs: true,
            fold_long_literals: true,
            collapse_arrays: true,
            minify_punctuation: true,
            collapse_newlines: true,
            minify_json: true,
            minify_markup_css: true,
            abbreviate_paths: true,
            compact_tree: true,
            include_omitted_in_output: false,
        }
    }
}

impl Default for OptimizationOptions {
    fn default() -> Self {
        Self::lean()
    }
}

pub fn default_ignored_directories() -> HashSet<String> {
    [
        // VCS
        ".git", ".hg", ".svn",
        // JS / TS / Web / Node / Frameworks
        "node_modules", "bower_components", "jspm_packages", ".pnp",
        ".next", ".nuxt", ".svelte-kit", ".astro", ".output", ".turbo",
        ".parcel-cache", ".vite", ".angular", ".docusaurus", ".vercel",
        ".netlify", ".yarn", ".pnpm-store", ".expo", ".nx", ".rush",
        ".wrangler", ".serverless", ".sst", ".webpack", ".rollup.cache",
        ".eslintcache", ".stylelintcache", "storybook-static",
        "playwright-report", "test-results", "cypress/screenshots", "cypress/videos",
        // Rust
        "target",
        // Python
        "__pycache__", ".venv", "venv", "site-packages", "dist-packages",
        "__pypackages__", ".pdm-packages", ".pytest_cache", ".mypy_cache",
        ".ruff_cache", ".pytype", ".hypothesis", ".tox", ".ipynb_checkpoints",
        ".eggs", "*.egg-info", "htmlcov", "pip-wheel-metadata", "wheels",
        ".conda", "conda-env", ".uv",
        // Go
        "vendor", ".gocache", "pkg/mod",
        // C / C++
        "cmake-build-*", "CMakeFiles", "vcpkg_installed", "_deps",
        "conan", ".conan", ".conan2", "bazel-*", "meson-private",
        "builddir", "autom4te.cache", "ipch",
        // C# / .NET
        "obj", "bin", "packages", ".vs", "TestResults",
        "BenchmarkDotNet.Artifacts", "wwwroot/lib",
        // PHP (Laravel / Symfony / PHPUnit)
        "storage/framework", "storage/logs", "bootstrap/cache",
        "var/cache", "var/log", ".phpunit.cache", ".php-cs-fixer.cache",
        // JVM / Dart / Flutter / Swift / Ruby / Elixir
        ".gradle", ".mvn", ".cxx", ".bundle", "deps", "_build",
        ".dart_tool", ".pub-cache", "Pods", "DerivedData", ".build", "Carthage",
        // General Build / Cache / IDE / Temp
        "dist", "build", "out", "coverage", ".nyc_output", ".cache",
        ".idea", ".vscode", ".fleet", "tmp", "temp", "logs",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

pub fn default_ignored_files() -> HashSet<String> {
    [
        "Cargo.lock", "package-lock.json", "pnpm-lock.yaml", "yarn.lock",
        "bun.lockb", "bun.lock", "poetry.lock", "uv.lock", "Pipfile.lock",
        "composer.lock", "Gemfile.lock", "go.sum", "flake.lock", "pubspec.lock",
        "Podfile.lock", "mix.lock", "packages.lock.json", "gradle.lockfile",
        "*.min.js", "*.min.css", "*.min.mjs", "*.bundle.js", "*.chunk.js",
        "*.map", "*.d.ts.map", "*.snap", "*.generated.*", "*.g.dart",
        "*.freezed.dart", "*.pb.go", "*_pb2.py", "*.designer.cs",
        ".DS_Store", "Thumbs.db", "desktop.ini",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub output_format: OutputFormat,
    pub default_check_mode: FileMode,
    pub opt: OptimizationOptions,
    pub skel: SkeletonOptions,
    pub bp: BoilerplateOptions,
    pub ignored_directories: HashSet<String>,
    pub ignored_files: HashSet<String>,
    pub ignore_test_files: bool,
    pub skip_binary_extensions: bool,
    pub respect_gitignore: bool,
    pub show_ignored: bool,
    pub max_file_size_kb: usize,
    pub total_output_limit_mb: usize,
    pub ignore_dir_input: String,
    pub ignore_file_input: String,
    pub tree_search_query: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            output_format: OutputFormat::Compact,
            default_check_mode: FileMode::Full,
            opt: OptimizationOptions::lean(),
            skel: SkeletonOptions::api_only(),
            bp: BoilerplateOptions::default(), // all boilerplate rules OFF by default
            ignored_directories: default_ignored_directories(),
            ignored_files: default_ignored_files(),
            ignore_test_files: false,
            skip_binary_extensions: true,
            respect_gitignore: false,
            show_ignored: false,
            max_file_size_kb: 512,
            total_output_limit_mb: 10,
            ignore_dir_input: String::new(),
            ignore_file_input: String::new(),
            tree_search_query: String::new(),
        }
    }
}

impl AppConfig {
    pub fn reset_ignore_defaults(&mut self) {
        self.ignored_directories = default_ignored_directories();
        self.ignored_files = default_ignored_files();
        self.skip_binary_extensions = true;
    }

    pub fn load_or_default() -> Self {
        let mut cfg = Self::default();
        let Some(path) = settings_path() else { return cfg; };
        let Ok(text) = std::fs::read_to_string(path) else { return cfg; };

        let (mut saw_dirs, mut saw_files) = (false, false);
        let (mut loaded_dirs, mut loaded_files) = (HashSet::new(), HashSet::new());
        let pb = |v: &str, d: bool| match v {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => d,
        };

        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            let Some((k, v)) = line.split_once('=') else { continue; };
            if cfg.bp.load_key(k, v) { continue; }
            match k {
                "output_format" => cfg.output_format = OutputFormat::from_key(v),
                "default_check_mode" => cfg.default_check_mode = FileMode::from_key(v),
                "opt.dedup" => cfg.opt.deduplication = pb(v, cfg.opt.deduplication),
                "opt.dedup_hdr" => cfg.opt.dedup_license_headers = pb(v, cfg.opt.dedup_license_headers),
                "opt.dedup_blk" => cfg.opt.dedup_repeated_blocks = pb(v, cfg.opt.dedup_repeated_blocks),
                "opt.comments" => cfg.opt.strip_comments = pb(v, cfg.opt.strip_comments),
                "opt.keep_docs" => cfg.opt.keep_doc_comments = pb(v, cfg.opt.keep_doc_comments),
                "opt.blanks" => cfg.opt.blank_lines = BlankLineMode::from_key(v),
                "opt.indent" => cfg.opt.indent_mode = IndentMode::from_key(v),
                "opt.imports" => cfg.opt.strip_imports = pb(v, cfg.opt.strip_imports),
                "opt.tests" => cfg.opt.strip_test_blocks = pb(v, cfg.opt.strip_test_blocks),
                "opt.debug" => cfg.opt.strip_debug_logs = pb(v, cfg.opt.strip_debug_logs),
                "opt.fold" => cfg.opt.fold_long_literals = pb(v, cfg.opt.fold_long_literals),
                "opt.arrays" => cfg.opt.collapse_arrays = pb(v, cfg.opt.collapse_arrays),
                "opt.min_punct" => cfg.opt.minify_punctuation = pb(v, cfg.opt.minify_punctuation),
                "opt.join_lines" => cfg.opt.collapse_newlines = pb(v, cfg.opt.collapse_newlines),
                "opt.min_json" => cfg.opt.minify_json = pb(v, cfg.opt.minify_json),
                "opt.min_web" => cfg.opt.minify_markup_css = pb(v, cfg.opt.minify_markup_css),
                "opt.abbr_paths" => cfg.opt.abbreviate_paths = pb(v, cfg.opt.abbreviate_paths),
                "opt.compact_tree" => cfg.opt.compact_tree = pb(v, cfg.opt.compact_tree),
                "opt.inc_omit" => cfg.opt.include_omitted_in_output = pb(v, cfg.opt.include_omitted_in_output),
                "skel.vis" => cfg.skel.visibility = VisibilityFilter::from_key(v),
                "skel.imports" => cfg.skel.keep_imports = pb(v, cfg.skel.keep_imports),
                "skel.attrs" => cfg.skel.keep_macros_attrs = pb(v, cfg.skel.keep_macros_attrs),
                "skel.docs" => cfg.skel.keep_doc_comments = pb(v, cfg.skel.keep_doc_comments),
                "skel.tests" => cfg.skel.keep_tests = pb(v, cfg.skel.keep_tests),
                "skel.types" => cfg.skel.keep_types = pb(v, cfg.skel.keep_types),
                "skel.fields" => cfg.skel.keep_fields = pb(v, cfg.skel.keep_fields),
                "skel.consts" => cfg.skel.keep_constants = pb(v, cfg.skel.keep_constants),
                "skel.fns" => cfg.skel.keep_functions = pb(v, cfg.skel.keep_functions),
                "skel.impls" => cfg.skel.keep_impl_blocks = pb(v, cfg.skel.keep_impl_blocks),
                "skel.ns" => cfg.skel.keep_namespaces = pb(v, cfg.skel.keep_namespaces),
                "skel.pnames" => cfg.skel.keep_param_names = pb(v, cfg.skel.keep_param_names),
                "skel.ptypes" => cfg.skel.keep_param_types = pb(v, cfg.skel.keep_param_types),
                "skel.ret" => cfg.skel.keep_return_types = pb(v, cfg.skel.keep_return_types),
                "skel.generics" => cfg.skel.keep_generics_where = pb(v, cfg.skel.keep_generics_where),
                "skel.defaults" => cfg.skel.keep_default_values = pb(v, cfg.skel.keep_default_values),
                "skel.mods" => cfg.skel.keep_modifiers = pb(v, cfg.skel.keep_modifiers),
                "skel.body" => cfg.skel.body_mode = BodyMode::from_key(v),
                "skel.body_n" => if let Ok(n) = v.parse::<usize>() { cfg.skel.body_preview_lines = n.clamp(1, 10); },
                "skel.hints" => cfg.skel.keep_control_hints = pb(v, cfg.skel.keep_control_hints),
                "skel.1line" => cfg.skel.collapse_signatures_1line = pb(v, cfg.skel.collapse_signatures_1line),
                "skel.inline_s" => cfg.skel.compact_struct_inline = pb(v, cfg.skel.compact_struct_inline),
                "skel.inline_e" => cfg.skel.compact_enum_inline = pb(v, cfg.skel.compact_enum_inline),
                "skel.drop_empty" => cfg.skel.strip_empty_containers = pb(v, cfg.skel.strip_empty_containers),
                "ignore_test_files" => cfg.ignore_test_files = pb(v, cfg.ignore_test_files),
                "skip_binary_extensions" => cfg.skip_binary_extensions = pb(v, cfg.skip_binary_extensions),
                "respect_gitignore" => cfg.respect_gitignore = pb(v, cfg.respect_gitignore),
                "max_file_size_kb" => if let Ok(n) = v.parse::<usize>() { cfg.max_file_size_kb = n.clamp(16, 16_384); },
                "total_output_limit_mb" => if let Ok(n) = v.parse::<usize>() { cfg.total_output_limit_mb = n.clamp(1, 200); },
                "ignore_dir_list_present" => saw_dirs = true,
                "ignore_file_list_present" => saw_files = true,
                "ignore_dir" => { saw_dirs = true; if !v.is_empty() { loaded_dirs.insert(v.to_string()); } }
                "ignore_file" => { saw_files = true; if !v.is_empty() { loaded_files.insert(v.to_string()); } }
                _ => {}
            }
        }
        if saw_dirs { cfg.ignored_directories = loaded_dirs; }
        if saw_files { cfg.ignored_files = loaded_files; }
        cfg
    }

    pub fn save_to_disk(&self) {
        let Some(path) = settings_path() else { return; };
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        let (o, s) = (&self.opt, &self.skel);
        let mut out = format!(
            "output_format={}\ndefault_check_mode={}\n\
             opt.dedup={}\nopt.dedup_hdr={}\nopt.dedup_blk={}\nopt.comments={}\nopt.keep_docs={}\n\
             opt.blanks={}\nopt.indent={}\nopt.imports={}\nopt.tests={}\nopt.debug={}\n\
             opt.fold={}\nopt.arrays={}\nopt.min_punct={}\nopt.join_lines={}\n\
             opt.min_json={}\nopt.min_web={}\nopt.abbr_paths={}\nopt.compact_tree={}\nopt.inc_omit={}\n\
             skel.vis={}\nskel.imports={}\nskel.attrs={}\nskel.docs={}\nskel.tests={}\n\
             skel.types={}\nskel.fields={}\nskel.consts={}\nskel.fns={}\nskel.impls={}\nskel.ns={}\n\
             skel.pnames={}\nskel.ptypes={}\nskel.ret={}\nskel.generics={}\nskel.defaults={}\nskel.mods={}\n\
             skel.body={}\nskel.body_n={}\nskel.hints={}\nskel.1line={}\n\
             skel.inline_s={}\nskel.inline_e={}\nskel.drop_empty={}\n\
             ignore_test_files={}\nskip_binary_extensions={}\nrespect_gitignore={}\n\
             max_file_size_kb={}\ntotal_output_limit_mb={}\n",
            self.output_format.as_key(), self.default_check_mode.as_key(),
            o.deduplication, o.dedup_license_headers, o.dedup_repeated_blocks, o.strip_comments, o.keep_doc_comments,
            o.blank_lines.as_key(), o.indent_mode.as_key(), o.strip_imports, o.strip_test_blocks, o.strip_debug_logs,
            o.fold_long_literals, o.collapse_arrays, o.minify_punctuation, o.collapse_newlines,
            o.minify_json, o.minify_markup_css, o.abbreviate_paths, o.compact_tree, o.include_omitted_in_output,
            s.visibility.as_key(), s.keep_imports, s.keep_macros_attrs, s.keep_doc_comments, s.keep_tests,
            s.keep_types, s.keep_fields, s.keep_constants, s.keep_functions, s.keep_impl_blocks, s.keep_namespaces,
            s.keep_param_names, s.keep_param_types, s.keep_return_types, s.keep_generics_where, s.keep_default_values, s.keep_modifiers,
            s.body_mode.as_key(), s.body_preview_lines, s.keep_control_hints, s.collapse_signatures_1line,
            s.compact_struct_inline, s.compact_enum_inline, s.strip_empty_containers,
            self.ignore_test_files, self.skip_binary_extensions, self.respect_gitignore,
            self.max_file_size_kb, self.total_output_limit_mb,
        );
        self.bp.save_keys(&mut out);

        out.push_str("ignore_dir_list_present=1\n");
        let mut dirs: Vec<&str> = self.ignored_directories.iter().map(String::as_str).collect();
        dirs.sort();
        for d in dirs {
            if !d.contains(['\n', '\r']) { out.push_str(&format!("ignore_dir={d}\n")); }
        }
        out.push_str("ignore_file_list_present=1\n");
        let mut files: Vec<&str> = self.ignored_files.iter().map(String::as_str).collect();
        files.sort();
        for f in files {
            if !f.contains(['\n', '\r']) { out.push_str(&format!("ignore_file={f}\n")); }
        }
        let _ = std::fs::write(path, out);
    }
}

fn settings_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    { std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("md-snapshot").join("settings.conf")) }
    #[cfg(target_os = "macos")]
    { std::env::var_os("HOME").map(|p| PathBuf::from(p).join("Library/Application Support/md-snapshot/settings.conf")) }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(|p| PathBuf::from(p).join("md-snapshot/settings.conf"))
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config/md-snapshot/settings.conf")))
    }
}