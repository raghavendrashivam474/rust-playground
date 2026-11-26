mod cleaner;
mod gui;
mod hasher;
mod scanner;

use std::env;
use std::path::Path;
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        if let Err(e) = gui::run() {
            eprintln!("GUI error: {}", e);
        }
        return;
    }

    let target_dir = &args[1];
    let delete_mode = args.iter().any(|a| a == "--delete");

    let root = Path::new(target_dir);
    if !root.is_dir() {
        eprintln!("Error: '{}' is not a valid directory.", root.display());
        println!("Usage: cargo run --release -- <folder_path> [--delete]");
        return;
    }

    let start = Instant::now();
    println!("Scanning '{}'...", root.display());

    let scan = scanner::find_size_candidates(root);
    println!(
        "Scanned {} files. Hashing {} size-matched candidates across all CPU cores...",
        scan.total_files,
        scan.candidates.len()
    );

    let duplicate_groups = hasher::group_duplicates(scan.candidates);
    cleaner::process_report(&duplicate_groups, delete_mode, start.elapsed());
}
