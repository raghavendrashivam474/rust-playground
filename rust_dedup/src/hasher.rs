use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

pub struct DuplicateGroup {
    pub hash: String,
    pub size: u64,
    pub keep: PathBuf,
    pub duplicates: Vec<PathBuf>,
}

pub fn group_duplicates(candidates: Vec<(u64, PathBuf)>) -> Vec<DuplicateGroup> {
    let hashed_files: Vec<(String, u64, PathBuf)> = candidates
        .into_par_iter()
        .filter_map(|(size, path)| sha256_file(&path).ok().map(|hash| (hash, size, path)))
        .collect();

    let mut hash_groups: HashMap<(String, u64), Vec<PathBuf>> = HashMap::new();
    for (hash, size, path) in hashed_files {
        hash_groups.entry((hash, size)).or_default().push(path);
    }

    hash_groups
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|((hash, size), mut paths)| {
            // Keep the file with the shortest path (usually the original root copy)
            paths.sort_by_key(|p| p.as_os_str().len());
            let keep = paths.remove(0);
            DuplicateGroup {
                hash,
                size,
                keep,
                duplicates: paths,
            }
        })
        .collect()
}

fn sha256_file(path: &Path) -> io::Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::with_capacity(65_536, file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65_536];

    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }

    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{:02x}", b)).collect())
}
