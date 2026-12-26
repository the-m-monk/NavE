use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::gs;

fn resolve_url(url: &str) -> String {
    let null_device = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let output = Command::new("curl")
        .args([
            "--silent",
            "--head",
            "--location",
            "--output",
            null_device,
            "--write-out",
            "%{url_effective}",
        ])
        .arg(url)
        .output();

    if let Ok(output) = output
        && output.status.success()
    {
        let resolved = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !resolved.is_empty() {
            return resolved;
        }
    }

    url.to_string()
}

fn get_src(url: &str, path: &Path) {
    if path.exists() {
        println!("OK (cached)");
        return;
    }

    println!();

    let mut part_os = path.as_os_str().to_os_string();
    part_os.push(".part");
    let part_path = PathBuf::from(part_os);

    let effective_url = resolve_url(url);

    let status = Command::new("curl")
        .args(["--fail", "--location", "--progress-bar", "-C", "-", "-o"])
        .arg(&part_path)
        .arg(&effective_url)
        .status()
        .expect("Error: failed to invoke curl");

    if !status.success() {
        panic!("Error: curl failed to download source (exit status: {status})");
    }

    fs::rename(&part_path, path).expect("Error: failed to finalize downloaded source file");
    println!("OK");
}

pub fn get(state: &gs::GlobalState) {
    if !std::fs::exists(&state.source_cache_dir)
        .expect("Error: failed to check if 'source_cache_dir' exists")
    {
        std::fs::create_dir(&state.source_cache_dir)
            .expect("Error: failed to create source directory");
    }

    std::print!("fetching 'sources.land_polygons_split_4326': ");
    let _ = std::io::stdout().flush();
    get_src(
        state
            .config
            .get_object("sources")
            .and_then(|sources| sources.get_string("land_polygons_split_4326"))
            .expect("Error: failed to fetch 'sources.land_polygons_split_4326' from the config")
            .as_ref(),
        &state.source_cache_dir.join("land_polygons_split_4326.zip"),
    );

    std::print!("fetching 'sources.planet_latest': ");
    let _ = std::io::stdout().flush();
    get_src(
        state
            .config
            .get_object("sources")
            .and_then(|sources| sources.get_string("planet_latest"))
            .expect("Error: failed to fetch 'sources.planet_latest' from the config")
            .as_ref(),
        &state.source_cache_dir.join("planet-latest.osm.pbf"),
    );
}

fn unpack_archive(path: &Path, destination: &Path) {
    let complete = destination.join(".unpacked");
    if complete.is_file() {
        println!("OK (cached)");
        return;
    }

    let file = File::open(path).expect("Error: failed to open source archive");
    let mut archive = zip::ZipArchive::new(file)
        .expect("Error: failed to read source archive");
    archive
        .extract(destination)
        .expect("Error: failed to unpack source archive");
    File::create(complete).expect("Error: failed to mark source archive as unpacked");
    println!("OK");
}

pub fn prepare(state: &gs::GlobalState) {
    let destination = state.source_cache_dir.join("unpacked");

    print!("unpacking 'sources.land_polygons_split_4326': ");
    let _ = std::io::stdout().flush();
    unpack_archive(
        &state.source_cache_dir.join("land_polygons_split_4326.zip"),
        &destination.join("land_polygons_split_4326"),
    );
}
