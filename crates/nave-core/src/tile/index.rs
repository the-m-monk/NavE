use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum TileIndexError {}

pub const TILE_INDEX_HEADER_MAGIC: u32 = 0x4C9CC7A1;

#[repr(C)]
pub struct TileIndexHeader {
    magic: u32,
    // tiles are always squares, so recording height is not needed
    small_tile_width: u32,
    large_tile_width: u32,
    // todo: presence bitmap here
}

impl TileIndexHeader {
    pub fn load(_p: &Path) -> Result<Self, TileIndexError> {
        todo!()
    }

    pub fn save(&self, _p: &Path) -> Result<(), TileIndexError> {
        todo!()
    }
}
