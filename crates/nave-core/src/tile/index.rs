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

    pub fn small_tile_dimensions(&self) -> u32 {
        world_tile_dimensions(self.small_tile_width)
    }

    pub fn large_tile_dimensions(&self) -> u32 {
        world_tile_dimensions(self.large_tile_width)
    }
}

pub fn world_tile_dimensions(tile_width: u32) -> u32 {
    assert!(tile_width > 0, "tile width must be greater than 0");
    let tiles_per_half = (super::WORLD_HALF_WIDTH / tile_width as f64).ceil() as u32;
    tiles_per_half * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_tile_dimensions_rounds_up_partial_tiles() {
        let index = TileIndex {
            magic: TILE_INDEX_HEADER_MAGIC,
            small_tile_width: 2_000,
            large_tile_width: 50_000,
            small_tile_presence: U32Bitmap {
                valid_bit_count: 0,
                data: vec![],
            },
            large_tile_presence: U32Bitmap {
                valid_bit_count: 0,
                data: vec![],
            },
        };

        assert_eq!(index.small_tile_dimensions(), 20_038);
        assert_eq!(index.large_tile_dimensions(), 802);
    }
}
