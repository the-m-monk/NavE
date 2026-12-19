use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

use crate::tile::bitmap::U32Bitmap;

#[derive(Debug, thiserror::Error)]
pub enum TileIndexError {
    #[error("tile index IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub const TILE_INDEX_HEADER_MAGIC: u32 = 0x4C9CC7A1;

#[repr(C)]
pub struct TileIndex {
    pub magic: u32,
    // tiles are always squares, so recording height is not needed
    pub small_tile_width: u32,
    pub large_tile_width: u32,

    pub small_tile_presence: U32Bitmap,
    pub large_tile_presence: U32Bitmap,
}

impl TileIndex {
    pub fn load(_p: &Path) -> Result<Self, TileIndexError> {
        todo!()
    }

    pub fn save(&self, p: &Path) -> Result<(), TileIndexError> {
        let mut writer = BufWriter::new(File::create(p)?);
        writer.write_all(&self.magic.to_le_bytes())?;
        writer.write_all(&self.small_tile_width.to_le_bytes())?;
        writer.write_all(&self.large_tile_width.to_le_bytes())?;

        self.small_tile_presence.save(&mut writer)?;
        self.large_tile_presence.save(&mut writer)?;

        writer.flush()?;
        Ok(())
    }
}
