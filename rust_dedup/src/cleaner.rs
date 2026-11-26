use crate::hasher::DuplicateGroup;
use std::fs;
use std::io::{self, Write};
use std::time::Duration;

pub fn process_report(groups: &[DuplicateGroup], delete_mode: bool, elapsed: Duration) {
    if groups.is_empty() {
        println!("\n✨ Zero duplicate files found! (Completed in {:.2?})", elapsed);
        return;
    }

    let mut wasted_bytes = 0u64;
    let mut dup_count = 0usize;

    println!("\n==================================================");
    println!("  DUPLICATE FILES FOUND");
    println!("==================================================");

    for group in groups {
        let copies = group.duplicates.len();
        wasted_bytes += group.size * copies as u64;
        dup_count += copies;

        println!(
            "\n[SHA-256: {}...] ({:.2} MB each)",
            &group.hash[..12],
            group.size as f64 / 1_048_576.0
        );
        println!("  [KEEP] {}", group.keep.display());
        for dup in &group.duplicates {
            println!("  [DUP]  {}", dup.display());
        }

        if delete_mode {
            prompt_and_delete(group);
        }
    }

    println!("\n==================================================");
    println!(
        "  Summary: {} duplicate(s) wasting {:.2} MB | Time: {:.2?}",
        dup_count,
        wasted_bytes as f64 / 1_048_576.0,
        elapsed
    );
    if !delete_mode {
        println!("  Tip: Run with `--delete` to interactively remove duplicates.");
    }
    println!("==================================================");
}

fn prompt_and_delete(group: &DuplicateGroup) {
    print!("  Delete {} duplicate(s)? [y/N]: ", group.duplicates.len());
    let _ = io::stdout().flush();

    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).is_ok() && answer.trim().eq_ignore_ascii_case("y") {
        for dup in &group.duplicates {
            match fs::remove_file(dup) {
                Ok(_) => println!("    -> Deleted {}", dup.display()),
                Err(e) => eprintln!("    -> Failed to delete {}: {}", dup.display(), e),
            }
        }
    }
}
