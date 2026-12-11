use std::path::{Path, PathBuf};

use gpui_kit::*;

pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
}

pub struct AppState {
    pub cwd: PathBuf,
    pub entries: Vec<FileEntry>,
    pub selected: Option<PathBuf>,
}

impl AppState {
    pub fn new() -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        Self {
            entries: read_entries(&cwd),
            cwd,
            selected: None,
        }
    }

    pub fn navigate(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.entries = read_entries(&path);
        self.cwd = path;
        self.selected = None;
        cx.notify();
    }

    pub fn select(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.selected = Some(path);
        cx.notify();
    }
}

fn read_entries(dir: &Path) -> Vec<FileEntry> {
    let mut entries: Vec<FileEntry> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(Result::ok)
                .map(|e| {
                    let meta = e.metadata().ok();
                    FileEntry {
                        name: e.file_name().to_string_lossy().to_string(),
                        is_dir: meta.as_ref().is_some_and(|m| m.is_dir()),
                        size: meta.map_or(0, |m| m.len()),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}
