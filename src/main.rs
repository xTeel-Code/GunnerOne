mod game;
mod player;
mod enemy;
mod bullets;
mod collision;
mod progress;

use macroquad::prelude::*;
use crate::game::Game;

#[macroquad::main("GunnerOne")]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let mut game = Game::new();
    loop {
        game.update();
        game.draw();
        next_frame().await;
    }
}