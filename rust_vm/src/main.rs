mod compiler;
mod vm;

use std::io::{self, Write};
use vm::VM;

fn main() {
    println!("==================================================");
    println!("  RUST_VM — Custom Bytecode Compiler & Stack VM");
    println!("==================================================");
    println!("  Examples:");
    println!("    x = 10 + 5 * 2");
    println!("    y = (x ^ 2) / 4");
    println!("    print y + 1");
    println!("  Commands: :asm (toggle bytecode view) | exit");
    println!("==================================================\n");

    let mut machine = VM::new();
    let mut show_bytecode = true;

    loop {
        print!("rust_vm> ");
        let _ = io::stdout().flush();

        let mut line = String::new();
        if io::stdin().read_line(&mut line).is_err() {
            break;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "exit" || trimmed == "quit" {
            break;
        }
        if trimmed == "cls" || trimmed == ":cls" {
            print!("\x1b[2J\x1b[H");
            let _ = io::stdout().flush();
            continue;
        }
        if trimmed == ":vars" {
            println!("  [Memory] {:?}", machine.globals);
            continue;
        }
        if trimmed == ":asm" {
            show_bytecode = !show_bytecode;
            println!("  [Bytecode disassembly: {}]", if show_bytecode { "ON" } else { "OFF" });
            continue;
        }

        match compiler::compile(trimmed) {
            Ok(bytecode) => {
                if show_bytecode {
                    println!("  [Bytecode] {:?}", bytecode);
                }
                match machine.execute(&bytecode) {
                    Ok(Some(res)) => println!("  => {}", res),
                    Ok(None) => {}
                    Err(e) => eprintln!("  [VM Error] {}", e),
                }
            }
            Err(e) => eprintln!("  [Compile Error] {}", e),
        }
    }
}
