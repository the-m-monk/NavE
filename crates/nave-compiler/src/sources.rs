use std::io::{self, Write};
use std::{fs::File, path::Path};

use crate::gs;

fn get_src(url: &str, path: &Path) {
    if path.exists() {
        println!("OK (cached)");
        return;
    }

    let mut response = reqwest::blocking::get(url)
        .expect("Error: failed to request source")
        .error_for_status()
        .expect("Error: source returned an unsuccessful HTTP status");
    let mut file = File::create(path).expect("Error: failed to create source file");

    response
        .copy_to(&mut file)
        .expect("Error: failed to download source to file");

    println!("OK")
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
