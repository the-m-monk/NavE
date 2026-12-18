pub mod gs;

use gs::GlobalState;
use nave_core as _;
use std::{env, fs, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let usage = "Usage: nave-compiler <config.jsonc>";
    let config_path = PathBuf::from(args.next().ok_or(usage)?);

    if args.next().is_some() {
        return Err(format!("expected exactly one config path\n{usage}"));
    }

    let config_text = fs::read_to_string(&config_path)
        .map_err(|error| format!("could not read config '{}': {error}", config_path.display()))?;
    let state = GlobalState::new(&config_text)
        .map_err(|error| format!("invalid config '{}': {error}", config_path.display()))?;

    Ok(())

    // clear working dir
    // get sources
    // create tile index
    //  create tile lookup bitmap
    // create tile files
    //  create coastline BVGTFs
}
