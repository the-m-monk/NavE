// Binary Vector Graphics for Tiled Features

// notes:
// add bit flag for pure ocean tiles, if that type, just auto return a giant blue feature
// for coastal tiles, have a vector shape for drawing the coast

// have feature precision bit flags (u8 for small objects, u16 for larger objects)

#[repr(C, packed)]
struct BvgtfHeader {
    magic: i32,
    version: u8,
}
