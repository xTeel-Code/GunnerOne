use serde::{Deserialize, Serialize};
use crate::player::Player;
use directories::ProjectDirs;
use std::path::PathBuf;

fn save_path() -> PathBuf {
    match ProjectDirs::from("com", "xTeel-Code", "GunnerOne") {
        Some(dirs) => {
            let dir = dirs.data_dir();
            let _ = std::fs::create_dir_all(dir); // make the folder if it doesn't exist
            dir.join("save.json")
        }
        None => PathBuf::from("save.json"), // fallback: old behavior
    }
}
#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Progress {
    pub coins: u32,
    pub dmg_level: u32,
    pub hp_level: u32,
    pub speed_level: u32,
}
impl Progress {
    pub fn load() -> Self {
        match std::fs::read_to_string(save_path()) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(), // no save yet → start from zero
        }
    }
    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(save_path(), text);
        }
    }
    pub fn apply(&self, player: &mut Player) {
        player.dmg = self.dmg_level as i32 * 2 + 4;
        player.max_hp += self.hp_level as i16 * 20;
        player.hp = player.max_hp;
        player.speed += self.speed_level as f32 * 30.0;
    }
}
pub fn upgrade_cost (level: u32) -> u32{
    50*(level+1)
}
pub fn buy(coins: &mut u32, level: &mut u32) -> bool {
    let cost = upgrade_cost(*level);
    if *coins >= cost {
        *coins -= cost;
        *level += 1;
        true
    }
    else {
        false
    }
}