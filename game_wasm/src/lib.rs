mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// 0 = Jalur salju / teras Toko Mochi
// 1 = Dinding Toko Mochi, rumah warga, dan hutan cemara
// 2 = Kolam es licin
// 3 = Zona badai angin (mendorong ke selatan)

const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 2, 2, 0, 1, 1, 1, 1],
    [1, 0, 1, 1, 0, 3, 3, 2, 2, 2, 0, 0, 0, 0, 1],
    [1, 0, 1, 1, 0, 0, 0, 0, 2, 2, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 3, 3, 0, 0, 1, 1, 0, 1],
    [1, 0, 0, 0, 0, 2, 2, 2, 0, 0, 0, 1, 1, 0, 1],
    [1, 0, 1, 1, 0, 0, 3, 3, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 1, 1, 0, 0, 2, 0, 1, 1, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 2, 0, 1, 1, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

struct Guard {
    pos: Vec2,
    dir: Vec2,
    waypoints: Vec<Vec2>,
    target_idx: usize,
    speed: f32,
    pause_ticks: u8,
    spotted: bool,
}

impl Guard {
    fn new(waypoints: Vec<Vec2>, speed: f32) -> Self {
        let pos = waypoints[0];
        let dir = if waypoints.len() > 1 {
            waypoints[1].sub(pos).normalize()
        } else {
            Vec2::new(-1.0, 0.0)
        };
        Self {
            pos,
            dir,
            waypoints,
            target_idx: 1,
            speed,
            pause_ticks: 0,
            spotted: false,
        }
    }

    fn reset(&mut self) {
        self.pos = self.waypoints[0];
        self.target_idx = 1 % self.waypoints.len();
        self.dir = self.waypoints[self.target_idx].sub(self.pos).normalize();
        self.pause_ticks = 0;
        self.spotted = false;
    }

    fn update_patrol(&mut self) {
        if self.waypoints.len() < 2 {
            return;
        }
        if self.pause_ticks > 0 {
            self.pause_ticks -= 1;
            return;
        }

        let target = self.waypoints[self.target_idx];
        let diff = target.sub(self.pos);
        let dist = diff.norm();

        if dist <= self.speed {
            self.pos = target;
            self.target_idx = (self.target_idx + 1) % self.waypoints.len();
            let next_target = self.waypoints[self.target_idx];
            let next_diff = next_target.sub(self.pos);
            if next_diff.norm() > 0.001 {
                self.dir = next_diff.normalize();
            }
            self.pause_ticks = 22;
            return;
        }

        self.dir = diff.normalize();
        self.pos = self.pos.add(self.dir.scale(self.speed));
    }
}

fn create_default_guards() -> [Guard; 2] {
    // Penjaga 1: Patroli keliling sektor Utara, Barat, Tengah, hingga Selatan-Barat
    let guard_1 = Guard::new(
        vec![
            Vec2::new(112.0, 16.0),
            Vec2::new(16.0, 16.0),
            Vec2::new(16.0, 64.0),
            Vec2::new(64.0, 64.0),
            Vec2::new(64.0, 128.0),
            Vec2::new(16.0, 128.0),
            Vec2::new(16.0, 64.0),
            Vec2::new(16.0, 16.0),
        ],
        0.26,
    );

    // Penjaga 2: Patroli keliling sektor Timur & Tenggara di sekitar Rumah #2 dan #4
    let guard_2 = Guard::new(
        vec![
            Vec2::new(160.0, 48.0),
            Vec2::new(160.0, 96.0),
            Vec2::new(208.0, 96.0),
            Vec2::new(208.0, 128.0),
            Vec2::new(160.0, 128.0),
            Vec2::new(160.0, 48.0),
        ],
        0.26,
    );

    [guard_1, guard_2]
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    guards: [Guard; 2],
    spotted: bool,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            guards: create_default_guards(),
            spotted: false,
            input_mask: 0,
        };
        engine.render();
        engine
    }

    pub fn set_pos(&mut self, x: f32, y: f32) {
        self.player_pos = Vec2::new(x, y);
        self.player_vel = Vec2::new(0.0, 0.0);
        self.render();
    }

    pub fn reset_to_shop(&mut self, shop_x: f32, shop_y: f32) {
        self.player_pos = Vec2::new(shop_x, shop_y);
        self.player_vel = Vec2::new(0.0, 0.0);
        self.input_mask = 0;
        self.spotted = false;
        for guard in &mut self.guards {
            guard.reset();
        }
        self.render();
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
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

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);

        // Gerakan dasar dan inersia lantai es licin
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.55);
        }

        // Wind Zone: menambahkan gaya angin ke selatan
        if tile == 3 {
            let wind = Vec2::new(0.0, 0.45);
            self.player_vel = self.player_vel.add(wind);

            let max_speed = 2.2;
            let speed = self.player_vel.norm();
            if speed > max_speed {
                self.player_vel = self.player_vel.normalize().scale(max_speed);
            }
        }

        let mut next = self.player_pos.add(self.player_vel);

        // Gerak sumbu-X dengan corner-assist agar tidak nyangkut di sudut bangunan
        if self.hits_wall(next.x, self.player_pos.y) {
            if !self.hits_wall(next.x, self.player_pos.y - 3.5) {
                self.player_pos.y -= 0.9;
            } else if !self.hits_wall(next.x, self.player_pos.y + 3.5) {
                self.player_pos.y += 0.9;
            }
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }

        // Gerak sumbu-Y dengan corner-assist agar tidak nyangkut di sudut bangunan
        if self.hits_wall(next.x, next.y) {
            if !self.hits_wall(next.x - 3.5, next.y) {
                next.x -= 0.9;
            } else if !self.hits_wall(next.x + 3.5, next.y) {
                next.x += 0.9;
            }
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }

        self.player_pos = next;

        // Update patroli & deteksi kedua penjaga Corgi
        let mut any_spotted = false;
        for guard in &mut self.guards {
            guard.update_patrol();
            guard.spotted = trainer_can_see(
                guard.pos,
                guard.dir,
                self.player_pos,
                68.0,
                56.0,
            );
            if guard.spotted {
                any_spotted = true;
            }
        }
        self.spotted = any_spotted;

        self.render();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 3.0;
        let max_x = x + 13.0;
        let min_y = y + 3.0;
        let max_y = y + 13.0;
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

    fn draw_mochi(&mut self, x: i32, y: i32) {
        const SPRITE: [[u8; 16]; 16] = [
            [0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0],
            [0, 1, 3, 2, 1, 0, 0, 0, 0, 0, 0, 1, 2, 3, 1, 0],
            [0, 1, 3, 2, 2, 1, 1, 1, 1, 1, 1, 2, 2, 3, 1, 0],
            [0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 0],
            [1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1],
            [1, 2, 2, 2, 4, 4, 2, 2, 2, 2, 4, 4, 2, 2, 2, 1],
            [1, 2, 2, 2, 4, 4, 2, 2, 2, 2, 4, 4, 2, 2, 2, 1],
            [1, 2, 3, 3, 2, 2, 2, 3, 3, 2, 2, 2, 3, 3, 2, 1],
            [0, 1, 2, 2, 2, 2, 4, 2, 2, 4, 2, 2, 2, 2, 1, 0],
            [0, 0, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 0, 0],
            [0, 0, 0, 1, 3, 3, 3, 5, 5, 3, 3, 3, 1, 0, 0, 0],
            [0, 0, 1, 2, 2, 2, 2, 5, 5, 2, 2, 2, 2, 1, 0, 0],
            [0, 0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 0, 0],
            [0, 0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 0, 0],
            [0, 0, 0, 1, 2, 2, 1, 0, 0, 1, 2, 2, 1, 0, 0, 0],
            [0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0],
        ];
        for (dy, row) in SPRITE.iter().enumerate() {
            for (dx, &px) in row.iter().enumerate() {
                let rgba = match px {
                    1 => [74, 55, 62, 255],
                    2 => [255, 252, 253, 255],
                    3 => [255, 168, 198, 255],
                    4 => [52, 38, 45, 255],
                    5 => [255, 214, 102, 255],
                    _ => continue,
                };
                self.draw_rect(x + dx as i32, y + dy as i32, 1, 1, rgba);
            }
        }
    }

    fn draw_corgi(&mut self, x: i32, y: i32) {
        const SPRITE: [[u8; 16]; 16] = [
            [0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0],
            [1, 2, 5, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 5, 2, 1],
            [1, 2, 5, 2, 1, 1, 1, 1, 1, 1, 1, 1, 2, 5, 2, 1],
            [0, 1, 2, 2, 2, 2, 3, 3, 3, 3, 2, 2, 2, 2, 1, 0],
            [1, 2, 2, 2, 2, 2, 3, 3, 3, 3, 2, 2, 2, 2, 2, 1],
            [1, 2, 2, 2, 4, 2, 3, 3, 3, 3, 2, 4, 2, 2, 2, 1],
            [1, 2, 2, 2, 2, 3, 3, 4, 4, 3, 3, 2, 2, 2, 2, 1],
            [0, 1, 2, 2, 3, 3, 3, 5, 5, 3, 3, 3, 2, 2, 1, 0],
            [0, 0, 1, 1, 3, 3, 3, 3, 3, 3, 3, 3, 1, 1, 0, 0],
            [0, 0, 1, 2, 3, 3, 3, 3, 3, 3, 3, 3, 2, 1, 0, 0],
            [0, 0, 1, 2, 2, 3, 3, 3, 3, 3, 3, 2, 2, 1, 0, 0],
            [0, 0, 1, 2, 2, 2, 3, 3, 3, 3, 2, 2, 2, 1, 0, 0],
            [0, 0, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 0, 0],
            [0, 0, 0, 1, 3, 3, 1, 0, 0, 1, 3, 3, 1, 0, 0, 0],
            [0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ];
        for (dy, row) in SPRITE.iter().enumerate() {
            for (dx, &px) in row.iter().enumerate() {
                let rgba = match px {
                    1 => [74, 50, 35, 255],
                    2 => [245, 166, 78, 255],
                    3 => [255, 250, 244, 255],
                    4 => [45, 34, 30, 255],
                    5 => [255, 148, 175, 255],
                    _ => continue,
                };
                self.draw_rect(x + dx as i32, y + dy as i32, 1, 1, rgba);
            }
        }
    }

    fn draw_vector_line(&mut self, start: Vec2, vec: Vec2, rgba: [u8; 4]) {
        let steps = vec.norm().ceil() as i32;
        if steps <= 0 {
            return;
        }
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let p = start.add(vec.scale(t));
            self.draw_rect(p.x.round() as i32, p.y.round() as i32, 1, 1, rgba);
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [244, 162, 184, 255],
                    2 => [189, 224, 254, 255],
                    3 => [216, 187, 255, 255],
                    _ => [255, 248, 231, 255],
                };
                self.draw_rect(tx as i32 * 16, ty as i32 * 16, 16, 16, c);
            }
        }

        for i in 0..self.guards.len() {
            let g_pos = self.guards[i].pos;
            let g_dir = self.guards[i].dir;
            let g_spotted = self.guards[i].spotted;

            let (tx, ty) = (g_pos.x as i32, g_pos.y as i32);
            self.draw_corgi(tx, ty);

            let c_center = Vec2::new(g_pos.x + 8.0, g_pos.y + 8.0);
            let los_vec = g_dir.normalize().scale(22.0);
            let los_color = if g_spotted {
                [253, 64, 82, 255]
            } else {
                [255, 183, 3, 255]
            };
            self.draw_vector_line(c_center, los_vec, los_color);

            if g_spotted {
                self.draw_rect(tx + 6, ty - 12, 4, 8, [235, 64, 82, 255]);
                self.draw_rect(tx + 6, ty - 2, 4, 2, [235, 64, 82, 255]);
            }
        }

        self.draw_mochi(self.player_pos.x as i32, self.player_pos.y as i32);
        if self.player_vel.norm() > 0.05 {
            let p_center = Vec2::new(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
            self.draw_vector_line(p_center, self.player_vel.scale(8.0), [235, 90, 145, 255]);
        }
    }
}
