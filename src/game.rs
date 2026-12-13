use macroquad::prelude::*;
use crate::bullets::Bullet;
use crate::collision::circles_collide;
use crate::enemy::Enemy;
use crate::player::Player;
use crate::progress::{self, Progress};
#[derive(Clone, Copy, PartialEq)]
pub enum GameState{
    Menu,
    Playing,
    Paused,
    GameOver,
}
pub struct Game {
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub wave: u32,
    pub shoot_timer: f32,
    pub hurt_timer: f32,
    pub score: u32,
    pub state: GameState,
    progress: Progress,
    last_reward: u32,
}
impl Game {
    pub fn new() -> Self {
        let center = vec2(screen_width() / 2.0, screen_height() / 2.0);
        // Spawn 2 enemies along the top of the screen
        let mut enemies = Vec::new();
        for i in 0..2 {
            enemies.push(Enemy::new(format!("Enemy {}", i + 1), 30, 1, 2, center));
        }

        Self {
            player: Player::new("Player".to_string(), 100, 0, 4, center),
            enemies,
            bullets: Vec::new(),
            shoot_timer: 0.0,
            hurt_timer: 0.0,
            score: 0,
            state: GameState::Menu,
            wave: 1,
            progress: Progress::load(),
            last_reward: 0
        }
    }
    fn reset_run(&mut self) {
        let center = vec2(screen_width() / 2.0, screen_height() / 2.0);
        self.player = Player::new("Player".to_string(), 100, 0, 4, center);
        self.progress.apply(&mut self.player);

        self.enemies.clear();
        self.bullets.clear();
        self.wave = 0;
        self.score = 0;
        self.hurt_timer = 0.0;
    }
    fn draw_world(&self) {
        clear_background(DARKGRAY);

        self.player.draw();
        for enemy in &self.enemies {
            enemy.draw();
        }
        for bullet in &self.bullets {
            bullet.draw();
        }

        draw_text(&format!("Score: {}", self.score), 20.0, 30.0, 30.0, WHITE);
        draw_text(&format!("HP: {}", self.player.hp), 20.0, 60.0, 30.0, WHITE);
        draw_text(&format!("Wave: {}", self.wave), 20.0, 90.0, 30.0, WHITE);
    }
    pub fn separate_enemies(&mut self) {
        let radius = 20.0;
        let min_dist = radius * 2.0;
        let n = self.enemies.len();

        for i in 0..n {
            for j in (i + 1)..n {
                let diff = self.enemies[i].pos - self.enemies[j].pos;
                let dist = diff.length();

                if dist < min_dist {
                    // which way to push (if exactly on top of each other, pick a random direction)
                    let dir = if dist > 0.0 {
                        diff / dist
                    } else {
                        vec2(macroquad::prelude::rand::gen_range(-1.0, 1.0), macroquad::prelude::rand::gen_range(-1.0, 1.0)).normalize_or_zero()
                    };

                    let push = dir * (min_dist - dist) / 2.0;
                    self.enemies[i].pos += push;
                    self.enemies[j].pos -= push;
                }
            }
        }
    }
    pub fn nearest_enemy(&self) -> Option<&Enemy> {
        let mut nearest: Option<&Enemy> = None;
        let mut best_dist = f32::MAX;
        for enemy in &self.enemies {
            let d = self.player.pos.distance(enemy.pos);
            if d < best_dist {
                best_dist = d;
                nearest = Some(enemy);
            }
        }
        nearest
    }
    pub fn spawn_wave(&mut self) {
        self.wave += 1;
        let w = self.wave;

        let count = 2 + w;                              // 4, 6, 8, 10...
        let hp = 20 + w as i16 * 5;                      // 25, 30, 35...
        let speed = (80.0 + w as f32 * 10.0).min(250.0);    // faster, but capped

        for i in 0..count {
            let mut enemy = Enemy::new(
                format!("Enemy {}", i + 1),
                hp,
                w as i32,
                2,
                self.player.pos
            );
            enemy.speed = speed;
            self.enemies.push(enemy);
        }
    }

    pub fn update(&mut self) {
        match self.state {
            GameState::Menu => {
                let p = &mut self.progress;
                let mut bought = false;

                if is_key_pressed(KeyCode::Key1) { bought = progress::buy(&mut p.coins, &mut p.dmg_level); }
                if is_key_pressed(KeyCode::Key2) { bought = progress::buy(&mut p.coins, &mut p.hp_level); }
                if is_key_pressed(KeyCode::Key3) { bought = progress::buy(&mut p.coins, &mut p.speed_level); }

                if bought {
                    self.progress.save();
                }

                if is_key_pressed(KeyCode::Enter) {
                    self.reset_run();
                    self.state = GameState::Playing;
                }
            }
            GameState::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    self.state = GameState::Paused;
                    return;
                }
                self.update_playing();
            }
            GameState::Paused => {
                if is_key_pressed(KeyCode::Escape) {
                    self.state = GameState::Playing;
                }
            }
            GameState::GameOver => {
                if is_key_pressed(KeyCode::Enter) {
                    self.state = GameState::Menu;
                }
            }
        }
    }
    pub fn update_playing(&mut self) {

        if self.enemies.is_empty() {
            self.spawn_wave();
        }
        let speed = self.player.speed;
        let dt = get_frame_time();
        self.shoot_timer -= dt;
        for enemy in self.enemies.iter_mut() {
            enemy.update(self.player.pos, dt);
        }
        self.separate_enemies();

        self.hurt_timer -= dt;

        for enemy in &self.enemies {
            if self.hurt_timer <= 0.0 && circles_collide(self.player.pos, 20.0, enemy.pos, 20.0) {
                self.player.hp -= enemy.dmg as i16 * 5;   // bigger hit, but rarer
                self.hurt_timer = 1.0;                    // 1 second of invincibility
            }
        }
        if self.player.hp <= 0 {
            self.player.hp = 0;
            self.last_reward = self.score / 10 + self.wave * 5;
            self.progress.coins += self.last_reward;
            self.progress.save();
            self.state = GameState::GameOver;
            return;
        }
        if is_key_down(KeyCode::D) { self.player.pos.x += speed * dt; }
        if is_key_down(KeyCode::A) { self.player.pos.x -= speed * dt; }
        if is_key_down(KeyCode::S) { self.player.pos.y += speed * dt; }
        if is_key_down(KeyCode::W) { self.player.pos.y -= speed * dt; }
        self.player.pos = self.player.pos.clamp(
            vec2(20.0, 20.0),
            vec2(screen_width() - 20.0, screen_height() - 20.0),
        );
        if is_key_pressed(KeyCode::Space) {
            let target = self.nearest_enemy().map(|e| e.pos);
            if let Some(target_pos) = target {
                let direction = (target_pos - self.player.pos).normalize_or_zero();
                let bullet_speed = 600.0;
                self.bullets.push(Bullet::new(
                    self.player.pos,
                    direction * bullet_speed,
                    self.player.dmg as i16
                ));
                self.shoot_timer += 1.0;
            }
        }


        for bullet in self.bullets.iter_mut() {
            bullet.pos += bullet.vel * dt;
            for enemy in &mut self.enemies {
                let hit_distance = 20.0 + 5.0;
                if bullet.alive && bullet.pos.distance(enemy.pos) < hit_distance {
                    enemy.hp -= bullet.dmg;
                    bullet.alive = false;
                }
            }
        }
        self.bullets.retain(|b| {
            b.alive && b.pos.x > 0.0 && b.pos.x < screen_width()
                && b.pos.y > 0.0 && b.pos.y < screen_height()
        });
        let before = self.enemies.len();
        self.enemies.retain(|e| e.hp > 0);
        let killed = before - self.enemies.len();
        self.score += killed as u32 * 10;
    }

// Draw everything
    pub fn draw(&mut self) {
        let cy = screen_height() / 2.0;

        match self.state {
            GameState::Menu => {
                clear_background(DARKGRAY);
                let p = &self.progress;

                draw_centered("MY GAME", cy - 150.0, 80.0);
                draw_centered(&format!("Coins: {}", p.coins), cy - 90.0, 35.0);

                let rows = [
                    ("Damage", p.dmg_level),
                    ("Max HP", p.hp_level),
                    ("Speed", p.speed_level),
                ];
                for (i, (name, level)) in rows.iter().enumerate() {
                    let text = format!("[{}] {}  Lv {}  - cost {}", i + 1, name, level, progress::upgrade_cost(*level));
                    draw_centered(&text, cy - 30.0 + i as f32 * 40.0, 30.0);
                }

                draw_centered("Press Enter to start", cy + 120.0, 30.0);
            }
            GameState::Playing => {
                self.draw_world();
            }
            GameState::Paused => {
                self.draw_world();
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.5));
                draw_centered("PAUSED", cy, 80.0);
                draw_centered("Press Esc to continue", cy + 50.0, 30.0);
            }
            GameState::GameOver => {
                self.draw_world();
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.7));
                draw_centered("You Died.", cy - 40.0, 100.0);
                draw_centered(&format!("Score: {}   Wave: {}", self.score, self.wave), cy + 20.0, 35.0);
                draw_centered(&format!("+{} coins", self.last_reward), cy + 60.0, 35.0);
                draw_centered("Press Enter to return to lobby", cy + 110.0, 30.0);
                if is_key_pressed(KeyCode::Enter){
                    self.state = GameState::Menu;
                }
            }

        }
    }
}

fn draw_centered(text: &str, y: f32, size: f32) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, screen_width() / 2.0 - dims.width / 2.0, y, size, WHITE);
}