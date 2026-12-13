use macroquad::color::{BLUE, RED};
use macroquad::math::Vec2;
use macroquad::prelude::draw_circle;

pub struct Player {
    pub name: String,
    pub hp: i16,
    pub lvl: i32,
    pub dmg: i32,
    pub pos: Vec2,
    pub max_hp: i16,
    pub speed: f32
}

impl Player {
    pub fn new(name: String, hp: i16, lvl: i32, dmg: i32, pos: Vec2) -> Self {
        Self { name, hp, lvl, dmg, pos, max_hp: 100, speed: 20.0}
    }

    pub fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, 20.0, BLUE);
    }
}
