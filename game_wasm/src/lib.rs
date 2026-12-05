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

// 0 = Lantai kafe
// 1 = Meja, counter, dan dinding
// 2 = Lantai es licin
// 3 = Wind Zone (kipas angin)

const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 1],
    [1, 0, 3, 3, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 1],
    [1, 0, 1, 1, 0, 0, 0, 0, 3, 3, 0, 1, 1, 0, 1],
    [1, 2, 1, 1, 0, 0, 0, 2, 2, 2, 0, 1, 1, 0, 1],
    [1, 2, 0, 0, 0, 0, 3, 3, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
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
            trainer_pos: Vec2::new(176.0, 48.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            spotted: false,
            input_mask: 0,
        };
        engine.render();
        engine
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
        
        let tile = self.tile_at(
            self.player_pos.x + 8.0,
            self.player_pos.y + 8.0
        );

        // Gerakan dasar dan inersia lantai es
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(
                    target.sub(self.player_vel).scale(0.1)
                );
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        // Wind Zone: menambahkan gaya angin
        if tile == 3 {
            let wind = Vec2::new(0.0, 0.45);

            self.player_vel = self.player_vel.add(wind);

            // Membatasi kecepatan maksimum
            let max_speed = 2.2;
            let speed = self.player_vel.norm();

            if speed > max_speed {
                self.player_vel = self.player_vel
                    .normalize()
                    .scale(max_speed);
            }
        }

        let mut next = self.player_pos.add(self.player_vel);
        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }
        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }
        self.player_pos = next;
        self.update_trainer();
        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );
        self.render();
    }

    fn update_trainer(&mut self) {
        let p1 = Vec2::new(64.0, 48.0);
        let p2 = Vec2::new(176.0, 48.0);

        let mut target = if self.trainer_dir.x < 0.0 {
            p1
        } else {
            p2
        };

        let mut difference = target.sub(self.trainer_pos);
        let distance = difference.norm();

        if distance < 2.0 {
            self.trainer_dir = if self.trainer_dir.x < 0.0 {
                Vec2::new(1.0, 0.0)
            } else {
                Vec2::new(-1.0, 0.0)
            };

            target = if self.trainer_dir.x < 0.0 {
                p1
            } else {
                p2
            };

            difference = target.sub(self.trainer_pos);
        }

        let direction = difference.normalize();

        self.trainer_dir = direction;

        let patrol_speed = 0.6;
        self.trainer_pos = self.trainer_pos.add(
            self.trainer_dir.scale(patrol_speed)
        );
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

fn draw_mochi(&mut self, x: i32, y: i32) {
        // 1=Outline coklat, 2=Putih mochi, 3=Pink pipi/telinga, 4=Mata/mulut, 5=Lonceng emas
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
        // 1=Outline, 2=Bulu oranye corgi, 3=Putih dada/moncong, 4=Mata/hidung, 5=Pink telinga/lidah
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
        // Palet warna pastel untuk kafe mochi
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [244, 162, 184, 255], // Dinding pink stroberi
                    2 => [189, 224, 254, 255], // Lantai es biru pastel
                    3 => [216, 187, 255, 255], // Zona spesial ungu lavender (jika ada)
                    _ => [255, 248, 231, 255], // Lantai kafe krem
                };
                self.draw_rect(tx as i32 * 16, ty as i32 * 16, 16, 16, c);
            }
        }

        // Gambar corgi penjaga & garis vektor arah hadap
        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        self.draw_corgi(tx, ty);
        let c_center = Vec2::new(self.trainer_pos.x + 8.0, self.trainer_pos.y + 8.0);
        let los_vec = self.trainer_dir.normalize().scale(22.0);
        let los_color = if self.spotted {
            [253, 64, 82, 255]
        } else {
            [255, 183, 3, 255]
        };
        self.draw_vector_line(c_center, los_vec, los_color);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [235, 64, 82, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [235, 64, 82, 255]);
        }

        // Gambar kucing mochi & garis vektor kecepatan gerak
        self.draw_mochi(self.player_pos.x as i32, self.player_pos.y as i32);
        if self.player_vel.norm() > 0.05 {
            let p_center = Vec2::new(self.player_pos.x + 8.0, self.player_pos.y + 8.0);
            self.draw_vector_line(p_center, self.player_vel.scale(8.0), [235, 90, 145, 255]);
        }
    }
} 