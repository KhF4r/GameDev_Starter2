mod basis;
mod linalg;
mod tower;
mod vector_items;

use linalg::Vec2;
use serde::{Deserialize, Serialize};
use tower::{MAP_COLUMNS, MAP_ID, MAP_ROWS};
use vector_items::VECTOR_ITEMS;
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;
const RIVER_COLUMN: usize = 12;
const BRIDGE_ROW: usize = 7;
const RIVER_WIDTH: usize = 3;
const BRIDGE_WIDTH: usize = 2;
const PLANK_WIDTH: i32 = 6;
const PLANK_COUNT: i32 = RIVER_WIDTH as i32 * 16 / PLANK_WIDTH;
const PLANK_INTERVAL: i32 = 4;
const PLANK_DROP_TICKS: i32 = 6;
const BRIDGE_BUILT_TICK: i32 = (PLANK_COUNT - 1) * PLANK_INTERVAL + PLANK_DROP_TICKS;
const BRIDGE_PLAQUE: &[u8; 72 * 18 * 4] = include_bytes!("../../assets/sprites/bridge-plaque.rgba");
const ADVENTURER: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/adventurer.rgba");
const MOSS_MONSTER: &[u8; 16 * 16 * 4] = include_bytes!("../../assets/sprites/moss-monster.rgba");
const SIGNPOST: &[u8; 64 * 33 * 4] = include_bytes!("../../assets/sprites/signpost.rgba");
const SIGNPOST_POS: (i32, i32) = (112, 75);
const BRIDGE_LANDING_X: f32 = (RIVER_COLUMN as f32 - 1.0) * 16.0;
const BRIDGE_Y: f32 = BRIDGE_ROW as f32 * 16.0;
const START: Vec2 = Vec2 { x: 32.0, y: 112.0 };
const TORCH_RADIUS: f32 = 40.0; // [Farras F4] radius cahaya obor (px)
const MOSS_MONSTER_POSITIONS: [(i32, i32); 3] = [(64, 144), (256, 112), (288, 176)];
const PICKUP_POSITIONS: [(f32, f32); VECTOR_ITEMS.len()] =
    [(48.0, 96.0), (96.0, 112.0), (128.0, 128.0), (160.0, 112.0)];

// Peta labirin (1 tile = 16 px). 0 = Rumput, 1 = Dinding, 2 = Lantai Es,
// 3 = Sungai, 4 = Jembatan (diatur di map_tile), 5 = Pintu keluar.
// MAP       : sisi KIRI,  kolom 0-11  (kolom 12-14 = sungai, diatur di map_tile)
// MAP_RIGHT : sisi KANAN, kolom 15-22 (indeks array = kolom - 15)
// Baris 0-14 dipakai; baris 15 dan kolom 0 / 23 dinding otomatis di map_tile.
const MAP: [[u8; 12]; 15] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],  // baris 0
    [1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],  // baris 1
    [1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1],  // baris 2
    [1, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0, 1],  // baris 3
    [1, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 1],  // baris 4
    [1, 1, 0, 1, 0, 1, 0, 1, 0, 0, 0, 1],  // baris 5
    [1, 1, 0, 0, 1, 1, 0, 1, 1, 1, 1, 1],  // baris 6
    [1, 1, 0, 1, 0, 1, 0, 0, 0, 1, 0, 0],  // baris 7
    [1, 1, 0, 1, 0, 1, 1, 1, 0, 1, 0, 0],  // baris 8
    [1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1],  // baris 9
    [1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1],  // baris 10
    [1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1],  // baris 11
    [1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1],  // baris 12
    [1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1],  // baris 13
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],  // baris 14
];

const MAP_RIGHT: [[u8; 8]; 15] = [
    [1, 1, 1, 1, 1, 1, 1, 1],  // baris 0
    [1, 0, 0, 0, 0, 0, 0, 0],  // baris 1
    [1, 0, 1, 1, 1, 1, 1, 0],  // baris 2
    [1, 0, 1, 0, 0, 0, 1, 0],  // baris 3
    [1, 0, 1, 0, 1, 0, 1, 0],  // baris 4
    [1, 0, 0, 0, 1, 0, 1, 0],  // baris 5
    [1, 0, 1, 1, 1, 0, 1, 0],  // baris 6
    [0, 0, 0, 0, 1, 0, 1, 0],  // baris 7
    [0, 0, 1, 1, 1, 0, 1, 0],  // baris 8
    [1, 0, 1, 0, 0, 0, 1, 0],  // baris 9
    [1, 0, 1, 0, 1, 1, 1, 1],  // baris 10
    [1, 0, 1, 0, 0, 0, 0, 0],  // baris 11
    [1, 0, 1, 1, 1, 1, 1, 0],  // baris 12
    [1, 0, 0, 0, 0, 0, 1, 5],  // baris 13
    [1, 1, 1, 1, 1, 1, 1, 1],  // baris 14
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[derive(Serialize)]
struct InventoryItem {
    id: usize,
    label: &'static str,
    x: f32,
    y: f32,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    sprites_enabled: bool,
    input_mask: u8,
    inventory_mask: u8,
    bridge_open: bool,
    bridge_build_tick: i32,
    fall_count: u32,    // Untuk menghitung berapa kali pemain jatuh ke sungai
    // [Farras F4] intermission & obor
    darkness: f32,                  // 0.0 terang ... 1.0 gelap penuh di luar radius obor
    debug_light: bool,              // tombol debug L: matikan gelap
    cam_override: Option<(f32, f32)>, // kamera manual (panning); None = mengikuti pemain
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32, bridge_open: Option<bool>) -> Self {
        let bridge_open = bridge_open.unwrap_or(false);
        let player_pos = if !bridge_open && pos_x + 13.9 >= RIVER_COLUMN as f32 * 16.0 {
            Vec2::new(BRIDGE_LANDING_X, BRIDGE_Y)
        } else {
            Vec2::new(pos_x, pos_y)
        };
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos,
            player_vel: Vec2::new(0.0, 0.0),
            sprites_enabled: false,
            input_mask: 0,
            inventory_mask: 0,
            bridge_open,
            bridge_build_tick: if bridge_open { BRIDGE_BUILT_TICK } else { 0 },
            fall_count: 0,
            darkness: 0.0,
            debug_light: false,
            cam_override: None,
        };
        if !engine.player_pos.x.is_finite() 
            || !engine.player_pos.y.is_finite()
            || engine.hits_wall(engine.player_pos.x, engine.player_pos.y)
        {
            engine.player_pos = START;
        }
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn set_sprites_enabled(&mut self, enabled: bool) {
        self.sprites_enabled = enabled;
        self.render();
    }

    pub fn near_signpost(&self) -> bool {
        let (x, y) = SIGNPOST_POS;
        let center = self.player_pos.add(Vec2::new(8.0, 8.0));
        (center.x - (x + 32) as f32).abs() <= 34.0 && (center.y - (y + 33) as f32).abs() <= 18.0
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn load_inventory(&mut self, ids: &[u8]) {
        for &id in ids {
            if usize::from(id) < VECTOR_ITEMS.len() {
                self.inventory_mask |= 1 << id;
            }
        }
        self.render();
    }

    pub fn inventory_mask(&self) -> u8 {
        self.inventory_mask
    }

    pub fn inventory_json(&self) -> String {
        let items: Vec<_> = VECTOR_ITEMS
            .iter()
            .enumerate()
            .filter(|(id, _)| self.inventory_mask & (1 << id) != 0)
            .map(|(id, &(label, x, y))| InventoryItem { id, label, x, y })
            .collect();
        serde_json::to_string(&items).expect("Katalog vektor harus bisa diserialisasi")
    }

    pub fn bridge_open(&self) -> bool {
        self.bridge_open
    }

    /// True jika pemain berdiri di tile pintu keluar (tile 5).
    pub fn at_exit(&self) -> bool {
        self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0) == 5
    }

    pub fn map_id(&self) -> String {
        MAP_ID.to_owned()
    }

    pub fn near_bridge(&self) -> bool {
        let center = self.player_pos.add(Vec2::new(8.0, 8.0));
        (center.x - (RIVER_COLUMN as f32 * 16.0 + 8.0)).abs() <= 24.0
            && (BRIDGE_Y - 4.0..=BRIDGE_Y + (BRIDGE_WIDTH * 16) as f32 + 4.0).contains(&center.y)
    }

    pub fn basis_is_valid(&self, first: u8, second: u8) -> bool {
        self.owned_basis(first, second)
            .is_some_and(|(a, b)| basis::spans_plane(a, b))
    }

    pub fn try_open_bridge(&mut self, first: u8, second: u8, c1: f32, c2: f32) -> bool {
        if self.bridge_open || !self.near_bridge() {
            return false;
        }
        let Some((a, b)) = self.owned_basis(first, second) else {
            return false;
        };
        let Some(expected) = basis::coordinates_in_basis(a, b, Vec2::new(4.0, 2.0)) else {
            return false;
        };
        if (c1 - expected.x).abs() <= 1e-4 && (c2 - expected.y).abs() <= 1e-4 {
            self.bridge_open = true;
            self.render();
            return true;
        }
        false
    }

    fn owned_basis(&self, first: u8, second: u8) -> Option<(Vec2, Vec2)> {
        let &(_, ax, ay) = VECTOR_ITEMS.get(usize::from(first))?;
        let &(_, bx, by) = VECTOR_ITEMS.get(usize::from(second))?;
        let selected = (1 << first) | (1 << second);
        if first == second || self.inventory_mask & selected != selected {
            return None;
        }
        Some((Vec2::new(ax, ay), Vec2::new(bx, by)))
    }

    pub fn update(&mut self) {
        if self.bridge_open && self.bridge_build_tick < BRIDGE_BUILT_TICK {
            self.bridge_build_tick += 1;
        }
        let mut input = Vec2::new(0.0, 0.0);
        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        if input.x != 0.0 && input.y != 0.0 {
            input = input.scale(std::f32::consts::FRAC_1_SQRT_2);
        }
        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
        if tile == 2 {
            if input.x != 0.0 || input.y != 0.0 {
                let target = input.scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.scale(1.5);
        }

        let mut next = self.player_pos.add(self.player_vel);
        if self.touches_river(next) {   // Jika pemain jatuh ke sungai, reset ke posisi awal dan hitung jumlah jatuh
            self.fall_into_river();
            self.render();
            return;
        }
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel.x = 0.0;
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel.y = 0.0;
            next.y = self.player_pos.y;
        }
        self.player_pos = next;
        for (id, &(x, y)) in PICKUP_POSITIONS.iter().enumerate() {
            if (self.player_pos.x - x).abs() <= 9.0 && (self.player_pos.y - y).abs() <= 9.0 {
                self.inventory_mask |= 1 << id;
            }
        }
        self.render();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16) as usize;
        let ty = (py.floor() as i32).div_euclid(16) as usize;
        self.map_tile(tx, ty)
    }

    fn map_tile(&self, tx: usize, ty: usize) -> u8 {
        if tx == 0 || ty == 0 || tx >= MAP_COLUMNS - 1 || ty >= MAP_ROWS - 1 {
            return 1;
        }
        if (RIVER_COLUMN..RIVER_COLUMN + RIVER_WIDTH).contains(&tx) {
            return if (BRIDGE_ROW..BRIDGE_ROW + BRIDGE_WIDTH).contains(&ty) {
                4
            } else {
                3
            };
        }
        if tx < RIVER_COLUMN {
            return MAP[ty][tx];
        }
        if tx >= RIVER_COLUMN + RIVER_WIDTH {
            return MAP_RIGHT[ty][tx - (RIVER_COLUMN + RIVER_WIDTH)];
        }
        0
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        match self.tile_at(px, py) {
            1 | 3 => true,
            4 => !self.bridge_open,
            _ => false,
        }
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;
        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    fn draw_sprite(&mut self, x: i32, y: i32, width: usize, pixels: &[u8]) {
        for (index, rgba) in pixels.chunks_exact(4).enumerate() {
            let px = x + (index % width) as i32;
            let py = y + (index / width) as i32;
            if rgba[3] != 0 && (0..WIDTH as i32).contains(&px) && (0..HEIGHT as i32).contains(&py) {
                let offset = (py as usize * WIDTH + px as usize) * 4;
                self.buffer[offset..offset + 4].copy_from_slice(rgba);
            }
        }
    }

    fn draw_bridge(&mut self, camera_x: i32, camera_y: i32) {
        let left = RIVER_COLUMN as i32 * 16 - camera_x;
        let top = BRIDGE_ROW as i32 * 16 - camera_y;
        let height = BRIDGE_WIDTH as i32 * 16;
        // The bank posts mark the crossing even before any boards are laid.
        for x in [left - 3, left + PLANK_COUNT * PLANK_WIDTH] {
            for y in [top, top + height - 4] {
                self.draw_rect(x, y, 3, 4, [102, 64, 47, 255]);
            }
        }
        if !self.bridge_open {
            return;
        }
        for plank in 0..PLANK_COUNT {
            let age = self.bridge_build_tick - plank * PLANK_INTERVAL;
            if age < 0 {
                break;
            }
            let x = left + plank * PLANK_WIDTH;
            let y = top - (PLANK_DROP_TICKS - age).max(0);
            self.draw_rect(x, y, PLANK_WIDTH, height, [110, 71, 46, 255]);
            self.draw_rect(x, y, PLANK_WIDTH - 1, height - 1, [199, 150, 84, 255]);
            self.draw_rect(x, y, PLANK_WIDTH - 1, 1, [232, 188, 117, 255]);
            for nail_y in [y + 3, y + height - 4] {
                self.draw_rect(x + 2, nail_y, 1, 1, [81, 61, 53, 255]);
            }
        }
    }

    fn render(&mut self) {
        let (camera_x, camera_y) = self.camera();
        let left = camera_x as usize / 16;
        let top = camera_y as usize / 16;
        for ty in top..(camera_y as usize + HEIGHT).div_ceil(16) {
            for tx in left..(camera_x as usize + WIDTH).div_ceil(16) {
                let c = match self.map_tile(tx, ty) {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 | 4 => [42, 128, 185, 255],
                    5 => [255, 215, 0, 255],
                    _ => [130, 200, 100, 255],
                };
                self.draw_rect(
                    tx as i32 * 16 - camera_x,
                    ty as i32 * 16 - camera_y,
                    16,
                    16,
                    c,
                );
            }
        }
        self.draw_bridge(camera_x, camera_y);
        let (x, y) = SIGNPOST_POS;
        self.draw_sprite(x - camera_x - 4, y - camera_y - 17, 72, BRIDGE_PLAQUE);
        self.draw_sprite(x - camera_x, y - camera_y, 64, SIGNPOST);
        for (x, y) in MOSS_MONSTER_POSITIONS {
            let (x, y) = (x - camera_x, y - camera_y);
            if self.sprites_enabled {
                self.draw_sprite(x, y, 16, MOSS_MONSTER);
            } else {
                self.draw_rect(x + 2, y + 2, 12, 12, [66, 52, 96, 255]);
            }
        }
        for (id, &(x, y)) in PICKUP_POSITIONS.iter().enumerate() {
            if self.inventory_mask & (1 << id) == 0 {
                let (x, y) = (x as i32 - camera_x, y as i32 - camera_y);
                self.draw_rect(x + 4, y + 4, 8, 8, [94, 56, 137, 255]);
                self.draw_rect(x + 6, y + 6, 4, 4, [248, 219, 128, 255]);
            }
        }
        self.apply_darkness(camera_x, camera_y); // [Farras F4] gelap di luar radius obor; pemain digambar sesudahnya
        let x = self.player_pos.x as i32 - camera_x;
        let y = self.player_pos.y as i32 - camera_y;
        if self.sprites_enabled {
            self.draw_sprite(x, y, 16, ADVENTURER);
        } else {
            self.draw_rect(x + 2, y + 2, 12, 12, [225, 55, 55, 255]);
        }
    }

    /// Kamera yang mengikuti pemain (perilaku asli starter).
    fn follow_camera(&self) -> (i32, i32) {
        let x = (self.player_pos.x as i32 + 8 - WIDTH as i32 / 2)
            .clamp(0, (MAP_COLUMNS * 16).saturating_sub(WIDTH) as i32);
        let y = (self.player_pos.y as i32 + 8 - HEIGHT as i32 / 2)
            .clamp(0, (MAP_ROWS * 16).saturating_sub(HEIGHT) as i32);
        (x, y)
    }

    /// [Farras F4] Kamera yang dipakai render: override panning jika ada, jika tidak mengikuti pemain.
    fn camera(&self) -> (i32, i32) {
        if let Some((x, y)) = self.cam_override {
            let max_x = (MAP_COLUMNS * 16).saturating_sub(WIDTH) as f32;
            let max_y = (MAP_ROWS * 16).saturating_sub(HEIGHT) as f32;
            return (x.clamp(0.0, max_x) as i32, y.clamp(0.0, max_y) as i32);
        }
        self.follow_camera()
    }
}

#[wasm_bindgen]
impl GameEngine {
    pub fn get_fall_count(&self) -> u32 {
        self.fall_count
    }
}

impl GameEngine {
    fn touches_river(&self, pos: Vec2) -> bool {
        let (min_x, max_x) = (pos.x + 2.0, pos.x + 13.9);
        let (min_y, max_y) = (pos.y + 2.0, pos.y + 13.9);
        [(min_x, min_y), (max_x, min_y), (min_x, max_y), (max_x, max_y)]
            .iter()
            .any(|&(x, y)| self.tile_at(x, y) == 3)
    }

    fn fall_into_river(&mut self) {
        self.player_pos = START;
        self.player_vel = Vec2::new(0.0, 0.0);
        self.fall_count += 1;
    }
}

// ===================== [Farras F4] Intermission, kamera panning, dan obor =====================
#[wasm_bindgen]
impl GameEngine {
    // 0.0 = terang penuh ... 1.0 = gelap penuh (hanya radius obor yang terang).
    pub fn set_darkness(&mut self, d: f32) {
        self.darkness = d.clamp(0.0, 1.0);
    }

    // Tombol debug (L): matikan/nyalakan gelap. true = gelap sedang dimatikan.
    pub fn toggle_debug_light(&mut self) -> bool {
        self.debug_light = !self.debug_light;
        self.debug_light
    }

    // Kamera manual (piksel dunia, pojok kiri atas viewport). Dijepit ke batas peta.
    pub fn set_camera(&mut self, x: f32, y: f32) {
        self.cam_override = Some((x, y));
    }

    // Kembali ke kamera yang mengikuti pemain.
    pub fn clear_camera(&mut self) {
        self.cam_override = None;
    }

    pub fn follow_camera_x(&self) -> f32 {
        self.follow_camera().0 as f32
    }

    pub fn follow_camera_y(&self) -> f32 {
        self.follow_camera().1 as f32
    }

    pub fn camera_max_x(&self) -> f32 {
        (MAP_COLUMNS * 16).saturating_sub(WIDTH) as f32
    }

    pub fn camera_max_y(&self) -> f32 {
        (MAP_ROWS * 16).saturating_sub(HEIGHT) as f32
    }

    // Gambar ulang tanpa menggerakkan apa pun (dipakai saat intermission/hasil).
    pub fn redraw(&mut self) {
        self.render();
    }

    /// Ronde baru: pemain kembali ke START, kamera dan gelap direset.
    // Inventori, status jembatan, dan jumlah jatuh tetap (progres dari database).
    pub fn reset_round(&mut self) {
        self.player_pos = START;
        self.player_vel = Vec2::new(0.0, 0.0);
        self.input_mask = 0;
        self.darkness = 0.0;
        self.cam_override = None;
        self.render();
    }
}

impl GameEngine {
    /// Redupkan piksel menurut jaraknya dari pusat obor (pusat pemain di layar):
    /// lit = 1 - d / R (dijepit 0..1), faktor f = 1 - darkness * (1 - lit).
    fn apply_darkness(&mut self, camera_x: i32, camera_y: i32) {
        if self.debug_light || self.darkness <= 0.0 {
            return;
        }
        let cx = self.player_pos.x + 8.0 - camera_x as f32;
        let cy = self.player_pos.y + 8.0 - camera_y as f32;
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let d = (x as f32 - cx).hypot(y as f32 - cy);
                let lit = (1.0 - d / TORCH_RADIUS).clamp(0.0, 1.0);
                let f = 1.0 - self.darkness * (1.0 - lit);
                let i = (y * WIDTH + x) * 4;
                for k in 0..3 {
                    self.buffer[i + k] = (self.buffer[i + k] as f32 * f) as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod intermission_tests {
    use super::*;

    fn rgb(e: &GameEngine, x: usize, y: usize) -> [u8; 3] {
        let i = (y * WIDTH + x) * 4;
        [e.buffer[i], e.buffer[i + 1], e.buffer[i + 2]]
    }

    #[test]
    fn camera_override_pans_clamps_and_can_be_cleared() {
        let mut e = GameEngine::new(START.x, START.y, None);
        let follow = e.camera();
        e.set_camera(9999.0, 9999.0);
        assert_eq!(e.camera(), (e.camera_max_x() as i32, e.camera_max_y() as i32));
        e.set_camera(-50.0, -50.0);
        assert_eq!(e.camera(), (0, 0));
        e.clear_camera();
        assert_eq!(e.camera(), follow);
    }

    #[test]
    fn darkness_keeps_the_torch_circle_and_blackens_far_pixels() {
        let mut lit = GameEngine::new(START.x, START.y, None);
        lit.redraw();
        let (cam_x, cam_y) = lit.camera();
        let (cx, cy) = (
            (START.x + 8.0) as i32 - cam_x,
            (START.y + 8.0) as i32 - cam_y,
        );
        let mut dark = GameEngine::new(START.x, START.y, None);
        dark.set_darkness(1.0);
        dark.redraw();
        assert_eq!(rgb(&dark, cx as usize, cy as usize), rgb(&lit, cx as usize, cy as usize));
        assert_eq!(rgb(&dark, WIDTH - 2, 2), [0, 0, 0]);
        // tombol debug mematikan gelap
        assert!(dark.toggle_debug_light());
        dark.redraw();
        assert_eq!(dark.buffer, lit.buffer);
    }

    #[test]
    fn reset_round_returns_to_start_but_keeps_progress() {
        let mut e = GameEngine::new(200.0, 112.0, Some(true));
        e.load_inventory(&[0, 1]);
        let mask = e.inventory_mask();
        e.set_camera(100.0, 50.0);
        e.set_darkness(0.8);
        e.fall_count = 2;
        e.reset_round();
        assert_eq!((e.player_pos.x, e.player_pos.y), (START.x, START.y));
        assert_eq!(e.inventory_mask(), mask);
        assert!(e.bridge_open());
        assert_eq!(e.get_fall_count(), 2);
        assert_eq!(e.camera(), e.follow_camera());
        assert_eq!(e.darkness, 0.0);
    }
}

#[cfg(test)]
mod river_tests {
    use super::*;

    fn hold(e: &mut GameEngine, mask: u8, frames: usize) {
        e.set_input(mask);
        for _ in 0..frames {
            e.update();
        }
    }

    /// Tahan tombol sampai jatuh; berhenti tepat di frame jatuh.
    fn hold_until_fall(e: &mut GameEngine, mask: u8, max: usize) -> bool {
        e.set_input(mask);
        for _ in 0..max {
            e.update();
            if e.get_fall_count() > 0 {
                return true;
            }
        }
        false
    }

    #[test]
    fn walking_into_the_river_resets_to_start_and_keeps_inventory() {
        let mut e = GameEngine::new(176.0, 112.0, None);
        e.load_inventory(&[0, 1]);
        let mask = e.inventory_mask();
        assert!(hold_until_fall(&mut e, BTN_UP | BTN_RIGHT, 20));
        assert_eq!((e.player_pos.x, e.player_pos.y), (START.x, START.y));
        assert_eq!(e.get_fall_count(), 1);
        assert_eq!(e.inventory_mask(), mask);
        assert!(!e.bridge_open());
    }

    #[test]
    fn closed_bridge_blocks_but_does_not_drown() {
        let mut e = GameEngine::new(176.0, 112.0, None);
        hold(&mut e, BTN_RIGHT, 40);
        assert_eq!(e.get_fall_count(), 0);
        assert!(e.player_pos.x < RIVER_COLUMN as f32 * 16.0);
    }

    #[test]
    fn stepping_off_an_open_bridge_sideways_drops_into_the_river() {
        let mut e = GameEngine::new(200.0, 112.0, Some(true));
        hold(&mut e, BTN_RIGHT, 10);
        assert_eq!(e.get_fall_count(), 0);
        let mut e = GameEngine::new(200.0, 112.0, Some(true));
        assert!(hold_until_fall(&mut e, BTN_UP, 20));
        assert_eq!((e.player_pos.x, e.player_pos.y), (START.x, START.y));
        assert!(e.bridge_open());
    }
}

#[cfg(test)]
mod bridge_tests {
    use super::*;

    #[test]
    fn bridge_requires_collected_vectors_and_correct_coordinates() {
        let mut game = GameEngine::new(48.0, 96.0, None);
        for &(x, y) in &PICKUP_POSITIONS {
            assert!(!game.hits_wall(x, y), "Item terhalang pada ({x}, {y})");
        }
        game.update();
        assert_eq!(game.inventory_mask(), 1);
        let (c_id, d_id) = (2u8, 3u8);
        let (_, cx, cy) = VECTOR_ITEMS[usize::from(c_id)];
        let (_, dx, dy) = VECTOR_ITEMS[usize::from(d_id)];
        let target = Vec2::new(4.0, 2.0);
        let coords =
            basis::coordinates_in_basis(Vec2::new(cx, cy), Vec2::new(dx, dy), target).unwrap();
        assert!((coords.x * cx + coords.y * dx - target.x).abs() <= 1e-4);
        assert!((coords.x * cy + coords.y * dy - target.y).abs() <= 1e-4);

        game.player_pos = Vec2::new(BRIDGE_LANDING_X, BRIDGE_Y);
        game.load_inventory(&[1, c_id, 255]);
        assert!(!game.try_open_bridge(c_id, d_id, coords.x, coords.y));
        game.load_inventory(&[d_id]);
        assert_eq!(game.inventory_mask(), 15);
        game.player_pos = Vec2::new(48.0, 96.0);
        assert!(!game.try_open_bridge(c_id, d_id, coords.x, coords.y));

        game.player_pos = Vec2::new(BRIDGE_LANDING_X, BRIDGE_Y);
        assert!(game.hits_wall(184.0, BRIDGE_Y));
        assert!(!game.basis_is_valid(0, 1));
        assert!(game.basis_is_valid(c_id, d_id));
        assert!(!game.try_open_bridge(c_id, d_id, coords.x + 1.0, coords.y));
        assert!(!game.try_open_bridge(c_id, d_id, coords.x, coords.y + 1.0));
        assert!(!game.bridge_open());
        assert!(game.try_open_bridge(c_id, d_id, coords.x, coords.y));
        assert!(game.bridge_open());
        assert!(!game.hits_wall(184.0, BRIDGE_Y));
        assert!(game.hits_wall(184.0, BRIDGE_Y - 16.0));
        for row in 0..BRIDGE_WIDTH {
            for column in RIVER_COLUMN..RIVER_COLUMN + RIVER_WIDTH {
                assert!(!game.hits_wall((column * 16) as f32, BRIDGE_Y + (row * 16) as f32));
            }
        }
        assert!(game.hits_wall(216.0, BRIDGE_Y + (BRIDGE_WIDTH * 16) as f32));
        let resumed = GameEngine::new(208.0, BRIDGE_Y + 16.0, Some(true));
        assert_eq!(resumed.player_pos, Vec2::new(208.0, BRIDGE_Y + 16.0));
    }

    #[test]
    fn moss_monsters_are_on_walkable_bridge_floor_tiles() {
        let game = GameEngine::new(32.0, 112.0, None);
        for (x, y) in MOSS_MONSTER_POSITIONS {
            let (x, y) = (x as f32, y as f32);
            assert!(!game.hits_wall(x, y));
            assert!(!PICKUP_POSITIONS.contains(&(x, y)));
        }
    }
}

#[cfg(test)]
mod map_tests {
    use super::*;
    use std::collections::VecDeque;

    /// Semua tile yang bisa dicapai dari START saat jembatan terbuka (BFS 4 arah).
    fn reachable(game: &GameEngine) -> Vec<Vec<bool>> {
        let mut seen = vec![vec![false; MAP_COLUMNS]; MAP_ROWS];
        let (sx, sy) = ((START.x / 16.0) as usize, (START.y / 16.0) as usize);
        let mut queue = VecDeque::from([(sx, sy)]);
        seen[sy][sx] = true;
        while let Some((x, y)) = queue.pop_front() {
            let neighbours = [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))];
            for (nx, ny) in neighbours {
                if nx < MAP_COLUMNS && ny < MAP_ROWS && !seen[ny][nx] {
                    let solid = game.is_solid((nx * 16 + 8) as f32, (ny * 16 + 8) as f32);
                    if !solid {
                        seen[ny][nx] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
        }
        seen
    }

    #[test]
    fn items_bridge_landing_and_exit_are_reachable() {
        let game = GameEngine::new(32.0, 112.0, Some(true));
        let seen = reachable(&game);
        for &(x, y) in &PICKUP_POSITIONS {
            assert!(seen[(y / 16.0) as usize][(x / 16.0) as usize], "Item ({x}, {y}) tidak terjangkau");
        }
        let exit = (0..MAP_ROWS)
            .flat_map(|y| (0..MAP_COLUMNS).map(move |x| (x, y)))
            .find(|&(x, y)| game.map_tile(x, y) == 5)
            .expect("Peta harus punya tile pintu keluar (5)");
        assert!(seen[exit.1][exit.0], "Pintu keluar tidak terjangkau");
    }

    #[test]
    fn left_side_is_sealed_until_the_bridge_opens() {
        let game = GameEngine::new(32.0, 112.0, None);
        let seen = reachable(&game);
        // Tanpa jembatan, tidak ada tile di kanan sungai yang boleh terjangkau.
        for y in 0..MAP_ROWS {
            for x in (RIVER_COLUMN + RIVER_WIDTH)..MAP_COLUMNS {
                assert!(!seen[y][x], "Tile ({x}, {y}) terjangkau tanpa jembatan");
            }
        }
    }

    #[test]
    fn right_side_walkable_points_stay_open() {
        let game = GameEngine::new(32.0, 112.0, Some(true));
        assert!(!game.hits_wall(208.0, 128.0));
        for (x, y) in MOSS_MONSTER_POSITIONS {
            assert!(!game.hits_wall(x as f32, y as f32));
        }
        // Posisi lanjut setelah jembatan terbuka
        let resumed = GameEngine::new(256.0, 112.0, Some(true));
        assert_eq!(resumed.player_pos, Vec2::new(256.0, 112.0));
    }
}