//! SigmaOS-math CLI — front-end over the `SigmaOS_math` integration library.
//!
//! Commands: status, version, symbols, launch <files...>.
//! `launch` starts the real application binary and requires a session.

use SigmaOS_math::{Math, MathConfig};
use std::process::exit;

fn usage() -> ! {
    eprintln!("Usage: sigmaos-math <command> [args]");
    eprintln!("Commands:");
    eprintln!("  status            Detection + config paths");
    eprintln!("  version           Application version");
    eprintln!("  symbols   List user symbols");
    eprintln!("  launch <files..>  Open files with the application");
    exit(2);
}

fn print_paths(list: Vec<std::path::PathBuf>) {
    if list.is_empty() {
        println!("(none)");
    } else {
        for p in list {
            println!("{}", p.display());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let cfg = MathConfig::new();
    let app = Math::detect().ok();

    match args[0].as_str() {
        "status" => {
            match &app {
                Some(a) => println!("installed: yes ({:?})", a.backend()),
                None => println!("installed: no"),
            }
            println!("config: {}", cfg.config_path.display());
            println!("symbols: {}", cfg.symbol_path.display());
        }
        "version" => match &app {
            Some(a) => println!("{}", a.version().unwrap_or_else(|e| format!("error: {e}"))),
            None => {
                eprintln!("sigmaos-math: not installed");
                exit(1);
            }
        },
        "symbols" => {
            let list = cfg.list_symbols();
            match list {
                Ok(l) => print_paths(l),
                Err(e) => {
                    eprintln!("sigmaos-math: {e}");
                    exit(1);
                }
            }
        }
        "launch" => {
            let files: Vec<std::path::PathBuf> =
                args.iter().skip(1).map(std::path::PathBuf::from).collect();
            if files.is_empty() {
                usage();
            }
            let app = app.unwrap_or_else(|| {
                eprintln!("sigmaos-math: not installed");
                exit(1);
            });
            match app.launch(&files) {
                Ok(child) => println!("launched (pid {})", child.id()),
                Err(e) => {
                    eprintln!("sigmaos-math: {e}");
                    exit(1);
                }
            }
        }
        _ => usage(),
    }
}
