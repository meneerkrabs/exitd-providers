#![forbid(unsafe_code)]
use exitd_providers::{parse, MAX_BYTES};
use std::{collections::BTreeSet, fs::File, io::Read, path::Path, process::ExitCode};
fn validate(path: &Path, seen: &mut BTreeSet<String>) -> Result<(), Box<dyn std::error::Error>> {
    let mut text = String::new();
    File::open(path)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_string(&mut text)?;
    let id = parse(&text)?.id();
    if !seen.insert(id.to_owned()) {
        return Err(format!("duplicate id {id}").into());
    }
    println!("ok {id}");
    Ok(())
}
fn main() -> ExitCode {
    let paths = std::env::args_os().skip(1);
    if paths.len() == 0 {
        eprintln!("usage: exitd-providers FILE ...");
        return ExitCode::from(2);
    }
    let mut seen = BTreeSet::new();
    let mut status = ExitCode::SUCCESS;
    for path in paths {
        if let Err(e) = validate(Path::new(&path), &mut seen) {
            eprintln!("{path:?}: {e}");
            status = ExitCode::FAILURE;
        }
    }
    status
}
