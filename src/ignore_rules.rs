use crate::config::AppConfig;
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use std::path::Path;

pub fn wildcard_match_ci(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().map(|c| c.to_ascii_lowercase()).collect();
    let t: Vec<char> = text.chars().map(|c| c.to_ascii_lowercase()).collect();

    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_pi: Option<usize> = None;
    let mut star_ti: usize = 0;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_pi = Some(pi);
            star_ti = ti;
            pi += 1;
        } else if let Some(sp) = star_pi {
            pi = sp + 1;
            star_ti += 1;
            ti = star_ti;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }

    pi == p.len()
}

pub fn is_binary_extension(name: &str) -> bool {
    let Some((_, ext)) = name.rsplit_once('.') else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "tiff" | "tif" | "avif"
            | "psd" | "heic" | "heif" | "svgz" | "icns" | "raw"
            | "mp4" | "mkv" | "avi" | "mov" | "webm" | "flv" | "wmv" | "mp3" | "wav" | "flac"
            | "ogg" | "m4a" | "aac" | "wma"
            | "zip" | "tar" | "gz" | "bz2" | "xz" | "7z" | "rar" | "zst" | "tgz"
            | "exe" | "dll" | "so" | "dylib" | "o" | "obj" | "a" | "lib" | "rlib" | "rmeta"
            | "pdb" | "wasm" | "pyc" | "pyo" | "pyd" | "class" | "jar" | "war" | "ear" | "apk"
            | "aab" | "ipa" | "deb" | "rpm" | "msi" | "dmg" | "elf" | "bc"
            | "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods"
            | "woff" | "woff2" | "ttf" | "otf" | "eot"
            | "sqlite" | "sqlite3" | "db" | "mdb" | "parquet" | "feather" | "arrow"
            | "pkl" | "pickle" | "npy" | "npz" | "pt" | "pth" | "onnx" | "safetensors"
            | "gguf" | "bin" | "dat" | "h5" | "hdf5" | "pb" | "msgpack" | "lockb"
    )
}

pub fn check_dir_ignored(name: &str, rel_path: &str, config: &AppConfig) -> Option<&'static str> {
    if config.ignore_test_files && (name == "__tests__" || name == "__mocks__") {
        return Some("test dir");
    }

    for pattern in &config.ignored_directories {
        if pattern.eq_ignore_ascii_case("bin")
            && name.eq_ignore_ascii_case("bin")
            && (rel_path == "src/bin" || rel_path.ends_with("/src/bin"))
        {
            continue;
        }
        if pattern.contains('/') {
            if wildcard_match_ci(pattern, rel_path)
                || wildcard_match_ci(&format!("*/{pattern}"), rel_path)
            {
                return Some("ignored dir");
            }
        } else if wildcard_match_ci(pattern, name) {
            return Some("ignored dir");
        }
    }
    None
}

pub fn check_file_ignored(name: &str, rel_path: &str, config: &AppConfig) -> Option<&'static str> {
    if config.skip_binary_extensions && is_binary_extension(name) {
        return Some("binary ext");
    }

    for pattern in &config.ignored_files {
        if pattern.contains('/') {
            if wildcard_match_ci(pattern, rel_path)
                || wildcard_match_ci(&format!("*/{pattern}"), rel_path)
            {
                return Some("ignored rule");
            }
        } else if wildcard_match_ci(pattern, name) {
            return Some("ignored rule");
        }
    }

    if config.ignore_test_files && is_test_file(name, rel_path) {
        return Some("test file");
    }

    None
}

pub fn is_test_file(name: &str, rel_path: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains(".test.")
        || lower.contains(".spec.")
        || lower.ends_with("_test.go")
        || lower.ends_with("_test.rs")
        || lower.ends_with("_test.py")
        || (lower.starts_with("test_") && lower.ends_with(".py"))
        || lower.ends_with(".snap")
        || rel_path.contains("/__tests__/")
        || rel_path.starts_with("__tests__/")
}

pub struct GitignoreStack {
    enabled: bool,
    stack: Vec<Gitignore>,
}

impl GitignoreStack {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            stack: Vec::new(),
        }
    }

    pub fn push_dir(&mut self, dir: &Path) -> bool {
        if !self.enabled {
            return false;
        }
        let gi_path = dir.join(".gitignore");
        if gi_path.is_file() {
            let mut builder = GitignoreBuilder::new(dir);
            if builder.add(&gi_path).is_none() {
                if let Ok(gi) = builder.build() {
                    self.stack.push(gi);
                    return true;
                }
            }
        }
        false
    }

    pub fn pop(&mut self, pushed: bool) {
        if pushed {
            self.stack.pop();
        }
    }

    pub fn is_ignored(&self, path: &Path, is_dir: bool) -> bool {
        if !self.enabled || self.stack.is_empty() {
            return false;
        }
        for gi in self.stack.iter().rev() {
            let m = gi.matched(path, is_dir);
            if m.is_ignore() {
                return true;
            }
            if m.is_whitelist() {
                return false;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wildcard_and_nested_dir_matching() {
        let cfg = AppConfig::default();
        assert!(check_dir_ignored("cache", "bootstrap/cache", &cfg).is_some());
        assert!(check_dir_ignored("cache", "backend/bootstrap/cache", &cfg).is_some());
        assert!(check_dir_ignored("lib", "src/Web/wwwroot/lib", &cfg).is_some());
        assert!(check_dir_ignored("cmake-build-relwithdebinfo", "cmake-build-relwithdebinfo", &cfg).is_some());
        assert!(check_dir_ignored("bazel-out", "bazel-out", &cfg).is_some());
    }

    #[test]
    fn preserves_src_bin_for_rust() {
        let cfg = AppConfig::default();
        assert!(check_dir_ignored("bin", "bin", &cfg).is_some());
        assert!(check_dir_ignored("bin", "MyApp/bin", &cfg).is_some());
        assert!(check_dir_ignored("bin", "src/bin", &cfg).is_none());
        assert!(check_dir_ignored("bin", "crates/cli/src/bin", &cfg).is_none());
    }
}