use macroquad::color::YELLOW;
use macroquad::math::Vec2;
use macroquad::prelude::draw_circle;
pub struct Bullet {
    pub(crate) pos: Vec2,
    pub(crate) vel: Vec2,   // direction × speed
    pub(crate) dmg: i16,
    pub(crate) alive: bool,
}
impl Bullet {
    pub fn new(pos: Vec2, vel: Vec2, dmg: i16) -> Self {
        Self { pos, vel, dmg, alive: true }
    }

    pub fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, 5.0, YELLOW);
    }
}
