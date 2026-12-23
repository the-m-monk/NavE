// TileIndex preperation

use std::{fs::File, io::BufReader};

use crate::gs::GlobalState;
use nave_core::tile::{bitmap::U32Bitmap, index};

pub(crate) fn create_from_sources(gs: &GlobalState) -> index::TileIndex {
    let small_tile_width = gs
        .config
        .get_number("small_tile_width")
        .expect("Error: missing or non-numeric 'small_tile_width' in config")
        .parse::<u32>()
        .expect("Error: 'small_tile_width' must be a valid u32");
    let large_tile_width = gs
        .config
        .get_number("large_tile_width")
        .expect("Error: missing or non-numeric 'large_tile_width' in config")
        .parse::<u32>()
        .expect("Error: 'large_tile_width' must be a valid u32");

    let idx_hdr = index::TileIndex {
        magic: index::TILE_INDEX_HEADER_MAGIC,
        small_tile_width,
        large_tile_width,
        small_tile_presence: create_small_tile_presence_from_sources(gs, small_tile_width),
        large_tile_presence: create_large_tile_presence_from_sources(gs, large_tile_width),
    };

    return idx_hdr;
}

fn open_land_polygons(
    gs: &GlobalState,
) -> Result<shapefile::Reader<BufReader<File>, BufReader<File>>, shapefile::Error> {
    let shp_path = gs
        .source_cache_dir
        .join("unpacked")
        .join("land_polygons_split_4326")
        .join("land-polygons-split-4326")
        .join("land_polygons.shp");

    shapefile::Reader::from_path(shp_path)
}

fn iter_land_polygons(
    reader: &mut shapefile::Reader<BufReader<File>, BufReader<File>>,
) -> impl Iterator<Item = Result<(shapefile::Polygon, shapefile::dbase::Record), shapefile::Error>> + '_ {
    reader.iter_shapes_and_records_as::<shapefile::Polygon, shapefile::dbase::Record>()
}

fn create_small_tile_presence_from_sources(gs: &GlobalState, tile_width: u32) -> U32Bitmap {
    let side = index::world_tile_dimensions(tile_width);
    let total_tiles = side
        .checked_mul(side)
        .expect("Error: total small tile count exceeds u32::MAX");
    let bitmap = U32Bitmap::new(total_tiles);

    //let mut reader = open_land_polygons(gs).expect("Error: failed to open land polygons");
    //for entry in iter_land_polygons(&mut reader) {
    //    let (_polygon, _record) = entry.expect("Error: failed to read land polygon");
    //}

    //todo!()
    return bitmap;
}

fn create_large_tile_presence_from_sources(gs: &GlobalState, tile_width: u32) -> U32Bitmap {
    let side = index::world_tile_dimensions(tile_width);
    let total_tiles = side
        .checked_mul(side)
        .expect("Error: total large tile count exceeds u32::MAX");
    let bitmap = U32Bitmap::new(total_tiles);

    //let mut reader = open_land_polygons(gs).expect("Error: failed to open land polygons");
    //for entry in iter_land_polygons(&mut reader) {
    //    let (_polygon, _record) = entry.expect("Error: failed to read land polygon");
    //}

    //todo!()
    return bitmap;
}
