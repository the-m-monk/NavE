use macroquad::prelude::*;
use nave_core as _;

#[macroquad::main("NavE")]
async fn main() {
    loop {
        clear_background(BLACK);
        next_frame().await;
    }
}
