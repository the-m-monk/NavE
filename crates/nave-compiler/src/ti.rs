// TileIndex preperation

use crate::gs::GlobalState;
use nave_core::tile::{bitmap::U32Bitmap, index};

pub(crate) fn create_from_sources(gs: &GlobalState) -> index::TileIndex {
    let idx_hdr = index::TileIndex {
        magic: index::TILE_INDEX_HEADER_MAGIC,

        small_tile_width: gs
            .config
            .get_number("small_tile_width")
            .expect("Error: missing or non-numeric 'small_tile_width' in config")
            .parse::<u32>()
            .expect("Error: 'small_tile_width' must be a valid u32"),
        large_tile_width: gs
            .config
            .get_number("large_tile_width")
            .expect("Error: missing or non-numeric 'large_tile_width' in config")
            .parse::<u32>()
            .expect("Error: 'large_tile_width' must be a valid u32"),

        //todo: unstub
        small_tile_presence: U32Bitmap {
            valid_bit_count: 0,
            data: vec![],
        },
        large_tile_presence: U32Bitmap {
            valid_bit_count: 0,
            data: vec![],
        },
    };

    return idx_hdr;
}
