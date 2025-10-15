use std::fs;
use std::path::PathBuf;

mod lexer;
mod parser;
mod ast;
mod codegen_c;

use parser::Parser;
use lexer::Lexer;
use codegen_c::emit_c;

fn usage() {
    eprintln!("Usage:\n  agenc build <input.agen> -o <output.c>\n  agenc transpile <input.agen> -o <output.c>");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 { usage(); std::process::exit(1); }
    let cmd = args[1].as_str();
    match cmd {
        "lex" => {
            let input_path = args.get(2).expect("missing input file for lex");
            let source = fs::read_to_string(input_path).expect("failed to read input");
            let mut lexer = Lexer::new(&source);
            let tokens = lexer.lex_all().unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1) });
            for (i,t) in tokens.iter().enumerate() { println!("{:03}: {:?} (line {}, col {})", i, t.k, t.line, t.col); }
            std::process::exit(0);
        }
        "build" | "transpile" => {
            // parse args
            let mut input = None;
            let mut out = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "-o" => { i+=1; if i<args.len(){ out = Some(args[i].clone()); } }
                    s if !s.starts_with("-") => { input = Some(s.to_string()); }
                    _ => {}
                }
                i+=1;
            }
            let input_path = input.expect("missing input file (.agen)");
            let output_path = out.unwrap_or_else(|| "out.c".to_string());

            let source = fs::read_to_string(&input_path).expect("failed to read input");
            let mut lexer = Lexer::new(&source);
            let tokens = lexer.lex_all().unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1) });
            let mut parser = Parser::new(tokens);
            let program = parser.parse_program().unwrap_or_else(|e| { eprintln!("{}", e); std::process::exit(1) });

            let c_code = emit_c(&program);
            fs::write(&output_path, c_code).expect("failed to write C file");

            if cmd == "build" {
                // Try to compile with system cc
                let mut out_exe = PathBuf::from(&output_path);
                out_exe.set_extension("");
                let exe = out_exe.to_string_lossy().to_string();
                let status = std::process::Command::new("cc")
                    .args([&output_path, "-O2", "-std=c11", "-o", &exe])
                    .status().expect("failed to invoke C compiler (cc)");
                if !status.success() {
                    eprintln!("C compilation failed. You can compile manually: cc {} -O2 -std=c11 -o {}", output_path, exe);
                    std::process::exit(1);
                } else {
                    println!("Built {}", exe);
                }
            } else {
                println!("Transpiled to {}", output_path);
            }
        }
        _ => { usage(); std::process::exit(1); }
    }
}
