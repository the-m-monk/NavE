pub struct GeoCoordinate {
    lat: f64,
    long: f64,
}

struct IndexHeader {
    magic: u32,
    // tiles are always squares, so recording height is not needed
    small_tile_width: u32, // todo: default to 2,000 metres
    large_tile_width: u32, // todo: default to 50,000 metres
}

struct TileHeader {}

struct TileSizeOverride {
    width: f64,
    height: f64,
}

pub const INDEX_HEADER_MAGIC: u32 = 0x4C9CC7A1;

pub const GRID_CENTRE: GeoCoordinate = GeoCoordinate {
    lat: 0.0,
    long: 0.0,
};
const WORLD_HALF_WIDTH: f64 = std::f64::consts::PI * 6_378_137.0;
