use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub struct ScanResult {
    pub total_files: usize,
    pub candidates: Vec<(u64, PathBuf)>,
}

pub fn find_size_candidates(root: &Path) -> ScanResult {
    let mut size_groups: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    let mut total_files = 0usize;

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                let size = meta.len();
                if size > 0 {
                    size_groups
                        .entry(size)
                        .or_default()
                        .push(entry.into_path());
                    total_files += 1;
                }
            }
        }
    }

    let candidates = size_groups
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .flat_map(|(size, paths)| paths.into_iter().map(move |p| (size, p)))
        .collect();

    ScanResult {
        total_files,
        candidates,
    }
}
