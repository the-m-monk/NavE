pub mod gs;
mod pgbm;
pub mod sources;
mod ti;

use gs::GlobalState;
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

    let working_dir_error = |error| {
        format!(
            "could not inspect working directory '{}': {error}",
            state.working_directory.display()
        )
    };

    let mut entries = fs::read_dir(&state.working_directory).map_err(working_dir_error)?;
    if entries
        .next()
        .transpose()
        .map_err(working_dir_error)?
        .is_some()
    {
        return Err(format!(
            "working directory '{}' must be empty",
            state.working_directory.display()
        ));
    }

    sources::get(&state);
    sources::prepare(&state);

    let tile_index = ti::create_from_sources(&state);
    tile_index
        .save(&state.working_directory.join("tile.idx"))
        .expect("Error: failed to save tile.idx to disk");

    Ok(())

    // create tile index
    //  create tile lookup bitmap
    // create tile files
    //  create coastline BVGTFs
}
