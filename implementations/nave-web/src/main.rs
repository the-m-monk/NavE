use macroquad::prelude::*;
use nave_core as _;

mod theme;

#[macroquad::main("NavE")]
async fn main() {
    loop {
        clear_background(theme::BACKGROUND_COLOUR);
        next_frame().await;
    }
}
