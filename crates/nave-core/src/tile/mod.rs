pub mod bitmap;
pub mod index;

pub struct GeoCoordinate {
    lat: f64,
    long: f64,
}

struct TileHeader {}

struct TileSizeOverride {
    width: f64,
    height: f64,
}

pub const GRID_CENTRE: GeoCoordinate = GeoCoordinate {
    lat: 0.0,
    long: 0.0,
};
const WORLD_HALF_WIDTH: f64 = std::f64::consts::PI * 6_378_137.0;
