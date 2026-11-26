mod cipher;
mod gui;
mod stego;

use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        if let Err(e) = gui::run() {
            eprintln!("GUI error: {}", e);
        }
        return;
    }

    match args[1].as_str() {
        "hide-file" if args.len() >= 5 => {
            let pass = args.get(5).map(String::as_str).unwrap_or("");
            match stego::hide_file(
                Path::new(&args[2]),
                Path::new(&args[3]),
                Path::new(&args[4]),
                pass,
            ) {
                Ok(n) => println!("Hid {} bytes inside '{}'", n, args[3]),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        "reveal" if args.len() >= 3 => {
            let pass = args.get(3).map(String::as_str).unwrap_or("");
            match stego::reveal_payload(Path::new(&args[2]), pass) {
                Ok(p) => {
                    let out = format!("extracted_{}", p.filename);
                    let _ = fs::write(&out, &p.data);
                    println!(
                        "Extracted '{}' ({} bytes) -> saved as '{}'",
                        p.filename,
                        p.data.len(),
                        out
                    );
                }
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        _ => println!("Run without arguments for GUI, or use: hide-file <cover.png> <out.png> <secret.file> [pass]"),
    }
}
