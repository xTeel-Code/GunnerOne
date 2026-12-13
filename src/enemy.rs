use macroquad::color::RED;
use macroquad::math::{vec2, Vec2};
use macroquad::prelude::{draw_circle, screen_height, screen_width};

pub struct Enemy {
    name: String,
    pub(crate) hp: i16,
    lvl: i32,
    pub(crate) dmg: i32,
    pub(crate) pos: Vec2,
    pub(crate) speed: f32,

}

impl Enemy {
    pub fn new(name: String, hp: i16, lvl: i32, dmg: i32) -> Self {
        let _rnd1 : f32 = macroquad::prelude::rand::gen_range(1.0, 3.0);
        let min_distance:f32 = 65.0;
        let pos = vec2(
            macroquad::prelude::rand::gen_range(0.0, screen_width()) + min_distance,
            macroquad::prelude::rand::gen_range(0.0, screen_height()) + min_distance,
        );
        Self { name, hp, lvl, dmg, pos, speed: 100.0}
    }
    pub fn update(&mut self, player_pos: Vec2, dt: f32) {
        let direction = (player_pos - self.pos).normalize_or_zero();
        self.pos += direction * self.speed * dt;
    }
    pub fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, 20.0, RED);
    }

}