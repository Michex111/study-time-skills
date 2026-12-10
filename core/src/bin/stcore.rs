//! stcore: a small command-line front end to study-time-core, for testing and debugging.
//!
//!     stcore validate <memory.md>          print the checker report as JSON (exit 1 on ERROR)
//!     stcore organise <memory.md>          rewrite in canonical form (backup first)
//!     stcore split <memory.md> <out_dir>   split a combined file into one memory per course
//!     stcore rules                         list every validator rule

use std::path::Path;
use std::process::ExitCode;

use study_time_core::memory::organise::organise_file;
use study_time_core::memory::parse::parse;
use study_time_core::memory::split::split_file;
use study_time_core::memory::validate::{validate, RULES};
use study_time_core::{fsutil, CoreError};

fn usage() -> ExitCode {
    eprintln!("usage: stcore validate <file> | organise <file> | split <file> <out_dir> | rules");
    ExitCode::from(2)
}

fn print<T: serde::Serialize>(v: &T) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
}

fn fail(e: CoreError) -> ExitCode {
    print(&serde_json::json!({ "ok": false, "error": e }));
    ExitCode::from(1)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["validate", file] => match fsutil::read_text(Path::new(file)) {
            Ok(text) => {
                let r = validate(&parse(&text));
                print(&r);
                if r.ok {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            Err(e) => fail(e),
        },
        ["organise", file] => match organise_file(Path::new(file), 20) {
            Ok(r) => {
                print(&serde_json::json!({
                    "ok": true, "changed": r.changed, "backup": r.backup,
                    "blocks": r.organised.blocks, "dropped": r.organised.dropped,
                    "errors": r.report.errors, "warnings": r.report.warnings,
                }));
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        },
        ["split", file, out] => {
            match split_file(Path::new(file), Path::new(out), 20) {
                Ok(parts) => {
                    let v: Vec<_> = parts
                    .iter()
                    .map(|(p, path)| serde_json::json!({ "title": p.title, "blocks": p.blocks, "path": path }))
                    .collect();
                    print(&serde_json::json!({ "ok": true, "courses": v }));
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        ["rules"] => {
            for r in RULES {
                println!(
                    "{:<6} {:<5} {}{}",
                    r.id,
                    format!("{:?}", r.severity).to_uppercase(),
                    r.summary,
                    if r.structural { " (structural)" } else { "" }
                );
            }
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
