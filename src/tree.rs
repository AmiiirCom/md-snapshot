use crate::config::{AppConfig, FileMode};
use crate::ignore_rules::{check_dir_ignored, check_file_ignored, GitignoreStack};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

pub type NodeId = usize;

const MAX_DEPTH: usize = 64;
const MAX_NODES: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckState {
    Unchecked,
    Checked,
    Indeterminate,
}

#[derive(Clone, Debug)]
pub struct TreeNode {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub name: String,
    pub rel_path: String,
    pub abs_path: PathBuf,
    pub is_dir: bool,
    pub is_ignored: bool,
    pub ignore_reason: &'static str,
    pub checked: bool,
    pub check_state: CheckState,
    pub mode: FileMode,
    pub is_expanded: bool,
    pub size_bytes: u64,
    pub est_tokens: usize,
    pub children: Vec<NodeId>,
}

#[derive(Clone, Copy, Debug)]
pub struct FlatTreeRow {
    pub node_id: NodeId,
    pub depth: usize,
}

#[derive(Clone, Debug)]
pub struct SelectedFile {
    pub rel_path: String,
    pub abs_path: PathBuf,
    pub size_bytes: u64,
    pub mode: FileMode,
}

pub struct FileTree {
    pub nodes: Vec<TreeNode>,
    pub root_id: NodeId,
    pub flat_rows: Vec<FlatTreeRow>,
    path_index: HashMap<String, NodeId>,
}

impl FileTree {
    pub fn snapshot_checked_modes(&self) -> HashMap<String, FileMode> {
        let mut map = HashMap::new();
        for n in &self.nodes {
            if !n.is_dir && n.checked {
                map.insert(n.rel_path.clone(), n.mode);
            }
        }
        map
    }

    pub fn restore_checked_modes(&mut self, saved: &HashMap<String, FileMode>) {
        if saved.is_empty() {
            return;
        }
        for n in &mut self.nodes {
            if !n.is_dir {
                if let Some(&mode) = saved.get(&n.rel_path) {
                    n.checked = true;
                    n.check_state = CheckState::Checked;
                    n.mode = mode;
                }
            }
        }
        self.recompute_all_dir_states(self.root_id);
    }

    pub fn toggle_expand(&mut self, id: NodeId) {
        if let Some(n) = self.nodes.get_mut(id) {
            if n.is_dir && !n.children.is_empty() {
                n.is_expanded = !n.is_expanded;
            }
        }
    }

    pub fn toggle_check(&mut self, id: NodeId) {
        let Some(node) = self.nodes.get(id) else {
            return;
        };
        if node.is_dir && node.children.is_empty() {
            return;
        }
        let parent = node.parent;
        let next = node.check_state != CheckState::Checked;
        self.set_check_recursive(id, next, false);
        self.update_ancestors(parent);
    }

    pub fn toggle_mode(&mut self, id: NodeId) {
        let Some(node) = self.nodes.get(id) else {
            return;
        };
        let parent = node.parent;
        let next = if node.mode == FileMode::Full {
            FileMode::Skeleton
        } else {
            FileMode::Full
        };
        self.set_mode_recursive(id, next);
        self.update_ancestors(parent);
    }

    pub fn set_all_checked(&mut self, checked: bool) {
        self.set_check_recursive(self.root_id, checked, true);
        self.recompute_all_dir_states(self.root_id);
    }

    pub fn set_checked_files_mode(&mut self, mode: FileMode) {
        for n in &mut self.nodes {
            if !n.is_dir && n.checked {
                n.mode = mode;
            }
        }
        self.recompute_all_dir_states(self.root_id);
    }

    pub fn set_all_expanded(&mut self, expanded: bool) {
        for n in &mut self.nodes {
            if n.is_dir {
                n.is_expanded = if n.id == self.root_id { true } else { expanded };
            }
        }
    }

    pub fn uncheck_path(&mut self, rel_path: &str) -> bool {
        let Some(&id) = self.path_index.get(rel_path) else {
            return false;
        };
        let parent = self.nodes[id].parent;
        self.nodes[id].checked = false;
        self.nodes[id].check_state = CheckState::Unchecked;
        self.update_ancestors(parent);
        true
    }

    pub fn set_mode_by_path(&mut self, rel_path: &str, mode: FileMode) -> bool {
        let Some(&id) = self.path_index.get(rel_path) else {
            return false;
        };
        let parent = self.nodes[id].parent;
        self.nodes[id].mode = mode;
        self.update_ancestors(parent);
        true
    }

    pub fn apply_measured_tokens(&mut self, tokens_by_rel: &HashMap<String, usize>) {
        for n in &mut self.nodes {
            if !n.is_dir {
                if let Some(&t) = tokens_by_rel.get(&n.rel_path) {
                    n.est_tokens = t;
                }
            }
        }
        self.recompute_token_rollups(self.root_id);
    }

    pub fn collect_selected_files(&self) -> Vec<SelectedFile> {
        let mut out = Vec::new();
        for n in &self.nodes {
            if !n.is_dir && n.checked {
                out.push(SelectedFile {
                    rel_path: n.rel_path.clone(),
                    abs_path: n.abs_path.clone(),
                    size_bytes: n.size_bytes,
                    mode: n.mode,
                });
            }
        }
        out.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
        out
    }

    pub fn count_selected(&self) -> (usize, usize, usize) {
        let mut checked_files = 0usize;
        let mut total_files = 0usize;
        let mut est_tokens = 0usize;
        for n in &self.nodes {
            if !n.is_dir {
                if !n.is_ignored {
                    total_files += 1;
                }
                if n.checked {
                    checked_files += 1;
                    est_tokens += if n.mode == FileMode::Skeleton {
                        (n.est_tokens / 4).max(1)
                    } else {
                        n.est_tokens
                    };
                }
            }
        }
        (checked_files, total_files, est_tokens)
    }

    pub fn rebuild_flat_rows(&mut self, search_query: &str) {
        self.flat_rows.clear();
        let query = search_query.trim().to_ascii_lowercase();
        if query.is_empty() {
            self.flatten_normal(self.root_id, 0);
        } else {
            let mut matched_vis = vec![false; self.nodes.len()];
            self.mark_search_matches(self.root_id, &query, &mut matched_vis);
            self.flatten_filtered(self.root_id, 0, &matched_vis);
        }
    }

    fn flatten_normal(&mut self, id: NodeId, depth: usize) {
        self.flat_rows.push(FlatTreeRow { node_id: id, depth });
        if self.nodes[id].is_dir && self.nodes[id].is_expanded {
            let children = self.nodes[id].children.clone();
            for cid in children {
                self.flatten_normal(cid, depth + 1);
            }
        }
    }

    fn mark_search_matches(&self, id: NodeId, query: &str, vis: &mut [bool]) -> bool {
        let node = &self.nodes[id];
        let self_match = node.name.to_ascii_lowercase().contains(query)
            || node.rel_path.to_ascii_lowercase().contains(query);
        let mut any_child = false;
        for &cid in &node.children {
            if self.mark_search_matches(cid, query, vis) {
                any_child = true;
            }
        }
        vis[id] = id == self.root_id || self_match || any_child;
        self_match || any_child
    }

    fn flatten_filtered(&mut self, id: NodeId, depth: usize, vis: &[bool]) {
        if !vis[id] {
            return;
        }
        self.flat_rows.push(FlatTreeRow { node_id: id, depth });
        if self.nodes[id].is_dir {
            let children = self.nodes[id].children.clone();
            for cid in children {
                self.flatten_filtered(cid, depth + 1, vis);
            }
        }
    }

    fn set_check_recursive(&mut self, id: NodeId, checked: bool, skip_ignored: bool) {
        let is_dir = self.nodes[id].is_dir;
        let is_ignored = self.nodes[id].is_ignored;
        if skip_ignored && is_ignored && id != self.root_id {
            return;
        }
        if !is_dir {
            self.nodes[id].checked = checked;
            self.nodes[id].check_state = if checked {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            };
            return;
        }
        let children = self.nodes[id].children.clone();
        for cid in children {
            self.set_check_recursive(cid, checked, skip_ignored);
        }
        self.recompute_dir_state(id);
    }

    fn set_mode_recursive(&mut self, id: NodeId, mode: FileMode) {
        self.nodes[id].mode = mode;
        if self.nodes[id].is_dir {
            let children = self.nodes[id].children.clone();
            for cid in children {
                self.set_mode_recursive(cid, mode);
            }
        }
    }

    fn update_ancestors(&mut self, mut parent: Option<NodeId>) {
        while let Some(pid) = parent {
            self.recompute_dir_state(pid);
            parent = self.nodes[pid].parent;
        }
    }

    fn recompute_all_dir_states(&mut self, id: NodeId) {
        if !self.nodes[id].is_dir {
            return;
        }
        let children = self.nodes[id].children.clone();
        for cid in children {
            self.recompute_all_dir_states(cid);
        }
        self.recompute_dir_state(id);
    }

    fn recompute_dir_state(&mut self, id: NodeId) {
        if !self.nodes[id].is_dir {
            return;
        }
        let (mut checked_n, mut unchecked_n, mut skel_n, mut total_considered) = (0, 0, 0, 0);

        for &cid in &self.nodes[id].children {
            let c = &self.nodes[cid];
            if c.is_dir && c.children.is_empty() {
                continue;
            }
            if c.is_ignored && c.check_state == CheckState::Unchecked {
                continue;
            }
            total_considered += 1;
            match c.check_state {
                CheckState::Checked => checked_n += 1,
                CheckState::Unchecked => unchecked_n += 1,
                CheckState::Indeterminate => {}
            }
            if c.mode == FileMode::Skeleton {
                skel_n += 1;
            }
        }

        self.nodes[id].check_state = if total_considered == 0 || unchecked_n == total_considered {
            CheckState::Unchecked
        } else if checked_n == total_considered {
            CheckState::Checked
        } else {
            CheckState::Indeterminate
        };

        self.nodes[id].mode = if total_considered > 0 && skel_n == total_considered {
            FileMode::Skeleton
        } else {
            FileMode::Full
        };
    }

    fn recompute_token_rollups(&mut self, id: NodeId) -> usize {
        if !self.nodes[id].is_dir {
            return self.nodes[id].est_tokens;
        }
        let children = self.nodes[id].children.clone();
        let mut sum = 0usize;
        for cid in children {
            sum += self.recompute_token_rollups(cid);
        }
        self.nodes[id].est_tokens = sum;
        sum
    }
}

pub struct TreeBuildResult {
    pub tree: FileTree,
    pub elapsed_ms: u128,
    pub warnings: Vec<String>,
    pub truncated: bool,
}

pub fn build_file_tree_async(
    root: PathBuf,
    config: AppConfig,
    cancel: Arc<AtomicBool>,
) -> Option<TreeBuildResult> {
    let start = Instant::now();
    let root_name = root
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| root.to_string_lossy().into_owned());

    let mut nodes = vec![TreeNode {
        id: 0,
        parent: None,
        name: root_name,
        rel_path: String::new(),
        abs_path: root.clone(),
        is_dir: true,
        is_ignored: false,
        ignore_reason: "",
        checked: false,
        check_state: CheckState::Unchecked,
        mode: config.default_check_mode,
        is_expanded: true,
        size_bytes: 0,
        est_tokens: 0,
        children: Vec::new(),
    }];

    let mut path_index = HashMap::new();
    let mut warnings = Vec::new();
    let mut truncated = false;
    let mut visited_dirs: HashSet<PathBuf> = HashSet::new();
    if let Ok(canon) = std::fs::canonicalize(&root) {
        visited_dirs.insert(canon);
    }
    let mut gi_stack = GitignoreStack::new(config.respect_gitignore);

    let mut ctx = BuildCtx {
        config: &config,
        cancel: &cancel,
        nodes: &mut nodes,
        path_index: &mut path_index,
        warnings: &mut warnings,
        truncated: &mut truncated,
        visited_dirs: &mut visited_dirs,
        gi_stack: &mut gi_stack,
    };

    build_dir_recursive(0, &root, "", 0, &mut ctx);

    if cancel.load(Ordering::Relaxed) {
        return None;
    }

    let mut tree = FileTree {
        nodes,
        root_id: 0,
        flat_rows: Vec::new(),
        path_index,
    };
    tree.rebuild_flat_rows(&config.tree_search_query);

    Some(TreeBuildResult {
        tree,
        elapsed_ms: start.elapsed().as_millis(),
        warnings,
        truncated,
    })
}

struct BuildCtx<'a> {
    config: &'a AppConfig,
    cancel: &'a AtomicBool,
    nodes: &'a mut Vec<TreeNode>,
    path_index: &'a mut HashMap<String, NodeId>,
    warnings: &'a mut Vec<String>,
    truncated: &'a mut bool,
    visited_dirs: &'a mut HashSet<PathBuf>,
    gi_stack: &'a mut GitignoreStack,
}

fn build_dir_recursive(
    parent_id: NodeId,
    abs_dir: &Path,
    rel_dir: &str,
    depth: usize,
    ctx: &mut BuildCtx<'_>,
) {
    if ctx.cancel.load(Ordering::Relaxed) {
        return;
    }
    if depth >= MAX_DEPTH {
        ctx.warnings
            .push(format!("Max depth ({MAX_DEPTH}) reached at `{rel_dir}`"));
        return;
    }
    if ctx.nodes.len() >= MAX_NODES {
        *ctx.truncated = true;
        return;
    }

    let pushed_gi = ctx.gi_stack.push_dir(abs_dir);

    let read_dir = match std::fs::read_dir(abs_dir) {
        Ok(rd) => rd,
        Err(e) => {
            if ctx.warnings.len() < 100 {
                let disp = if rel_dir.is_empty() { "." } else { rel_dir };
                ctx.warnings.push(format!("Cannot read `{disp}`: {e}"));
            }
            ctx.gi_stack.pop(pushed_gi);
            return;
        }
    };

    let mut entries: Vec<(String, PathBuf, bool, bool)> = Vec::new();
    for entry_res in read_dir {
        if ctx.cancel.load(Ordering::Relaxed) {
            ctx.gi_stack.pop(pushed_gi);
            return;
        }
        let Ok(entry) = entry_res else {
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let is_symlink = ft.is_symlink();
        let is_dir = if is_symlink {
            std::fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false)
        } else {
            ft.is_dir()
        };
        entries.push((name, path, is_dir, is_symlink));
    }

    entries.sort_by(|a, b| {
        b.2.cmp(&a.2)
            .then_with(|| a.0.to_ascii_lowercase().cmp(&b.0.to_ascii_lowercase()))
            .then_with(|| a.0.cmp(&b.0))
    });

    let (mut total_size, mut total_tokens) = (0u64, 0usize);
    let mut children = Vec::with_capacity(entries.len());

    for (name, path, is_dir, is_symlink) in entries {
        if ctx.cancel.load(Ordering::Relaxed) {
            ctx.gi_stack.pop(pushed_gi);
            return;
        }
        if ctx.nodes.len() >= MAX_NODES {
            *ctx.truncated = true;
            break;
        }

        let rel_path = if rel_dir.is_empty() {
            name.clone()
        } else {
            format!("{rel_dir}/{name}")
        };

        if is_dir {
            let ignore_reason = check_dir_ignored(&name, &rel_path, ctx.config).or_else(|| {
                if ctx.gi_stack.is_ignored(&path, true) {
                    Some(".gitignore")
                } else {
                    None
                }
            });

            if let Some(reason) = ignore_reason {
                if ctx.config.show_ignored {
                    let id = ctx.nodes.len();
                    ctx.nodes.push(TreeNode {
                        id,
                        parent: Some(parent_id),
                        name,
                        rel_path,
                        abs_path: path,
                        is_dir: true,
                        is_ignored: true,
                        ignore_reason: reason,
                        checked: false,
                        check_state: CheckState::Unchecked,
                        mode: ctx.config.default_check_mode,
                        is_expanded: false,
                        size_bytes: 0,
                        est_tokens: 0,
                        children: Vec::new(),
                    });
                    children.push(id);
                }
                continue;
            }

            let mut pushed_canon = None;
            if is_symlink {
                match std::fs::canonicalize(&path) {
                    Ok(canon) => {
                        if !ctx.visited_dirs.insert(canon.clone()) {
                            if ctx.warnings.len() < 100 {
                                ctx.warnings
                                    .push(format!("Skipped symlink cycle `{rel_path}`"));
                            }
                            continue;
                        }
                        pushed_canon = Some(canon);
                    }
                    Err(_) => {
                        if ctx.warnings.len() < 100 {
                            ctx.warnings
                                .push(format!("Broken symlink dir `{rel_path}`"));
                        }
                        continue;
                    }
                }
            }

            let id = ctx.nodes.len();
            ctx.nodes.push(TreeNode {
                id,
                parent: Some(parent_id),
                name,
                rel_path: rel_path.clone(),
                abs_path: path.clone(),
                is_dir: true,
                is_ignored: false,
                ignore_reason: "",
                checked: false,
                check_state: CheckState::Unchecked,
                mode: ctx.config.default_check_mode,
                is_expanded: false,
                size_bytes: 0,
                est_tokens: 0,
                children: Vec::new(),
            });

            build_dir_recursive(id, &path, &rel_path, depth + 1, ctx);

            if let Some(canon) = pushed_canon {
                ctx.visited_dirs.remove(&canon);
            }

            total_size += ctx.nodes[id].size_bytes;
            total_tokens += ctx.nodes[id].est_tokens;
            children.push(id);
        } else {
            let ignore_reason = check_file_ignored(&name, &rel_path, ctx.config).or_else(|| {
                if ctx.gi_stack.is_ignored(&path, false) {
                    Some(".gitignore")
                } else {
                    None
                }
            });

            if let Some(reason) = ignore_reason {
                if !ctx.config.show_ignored {
                    continue;
                }
                let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let id = ctx.nodes.len();
                ctx.path_index.insert(rel_path.clone(), id);
                ctx.nodes.push(TreeNode {
                    id,
                    parent: Some(parent_id),
                    name,
                    rel_path,
                    abs_path: path,
                    is_dir: false,
                    is_ignored: true,
                    ignore_reason: reason,
                    checked: false,
                    check_state: CheckState::Unchecked,
                    mode: ctx.config.default_check_mode,
                    is_expanded: false,
                    size_bytes,
                    est_tokens: (size_bytes / 4) as usize,
                    children: Vec::new(),
                });
                children.push(id);
                continue;
            }

            let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            let est_tokens = (size_bytes / 4) as usize;
            let id = ctx.nodes.len();
            ctx.path_index.insert(rel_path.clone(), id);
            ctx.nodes.push(TreeNode {
                id,
                parent: Some(parent_id),
                name,
                rel_path,
                abs_path: path,
                is_dir: false,
                is_ignored: false,
                ignore_reason: "",
                checked: false,
                check_state: CheckState::Unchecked,
                mode: ctx.config.default_check_mode,
                is_expanded: false,
                size_bytes,
                est_tokens,
                children: Vec::new(),
            });
            total_size += size_bytes;
            total_tokens += est_tokens;
            children.push(id);
        }
    }

    ctx.gi_stack.pop(pushed_gi);

    let parent = &mut ctx.nodes[parent_id];
    parent.children = children;
    parent.size_bytes = total_size;
    parent.est_tokens = total_tokens;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_builds_unchecked_and_tri_state_works() {
        let dir = std::env::temp_dir().join(format!("md_snap_tree_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/a.rs"), "fn a() {}").unwrap();
        std::fs::write(dir.join("src/b.rs"), "fn b() {}").unwrap();
        std::fs::write(dir.join(".env"), "KEY=1").unwrap();

        let cfg = AppConfig::default();
        let res = build_file_tree_async(dir.clone(), cfg, Arc::new(AtomicBool::new(false))).unwrap();
        let mut tree = res.tree;

        let (sel, total, _) = tree.count_selected();
        assert_eq!(sel, 0);
        assert_eq!(total, 3);

        tree.toggle_check(tree.path_index["src/a.rs"]);
        let src_id = tree.nodes.iter().find(|n| n.rel_path == "src").unwrap().id;
        assert_eq!(tree.nodes[src_id].check_state, CheckState::Indeterminate);

        tree.toggle_check(tree.path_index["src/b.rs"]);
        assert_eq!(tree.nodes[src_id].check_state, CheckState::Checked);

        let _ = std::fs::remove_dir_all(&dir);
    }
}