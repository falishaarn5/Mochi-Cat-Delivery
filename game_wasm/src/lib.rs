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

    
    fn render(&mut self) {
        // Menggambar lantai dan objek MAP
        for ty in 0..10 {
            for tx in 0..15 {
                let c = match MAP[ty][tx] {
                    1 => [212, 163, 115, 255], // Cokelat kayu
                    2 => [189, 224, 254, 255], // Biru es
                    3 => [200, 247, 220, 255], // Mint Wind Zone
                    _ => [255, 243, 226, 255], // Cream
                };

                self.draw_rect(
                    tx as i32 * 16,
                    ty as i32 * 16,
                    16,
                    16,
                    c,
                );
            }
        }
        
        // Dekorasi kipas pada setiap Wind Zone     
        let fan_color = [120, 190, 220, 255];
        let hub_color = [212, 163, 115, 255];

        // Posisi tengah setiap kelompok Wind Zone
        let fan_positions = [
            (48, 40),   // Wind Zone pertama
            (144, 72),  // Wind Zone kedua
            (112, 104), // Wind Zone ketiga
        ];

        for (fx, fy) in fan_positions {
            // Baling-baling kipas
            self.draw_rect(fx - 1, fy - 5, 2, 4, fan_color);
            self.draw_rect(fx - 5, fy - 1, 4, 2, fan_color);
            self.draw_rect(fx + 1, fy + 1, 4, 2, fan_color);
            self.draw_rect(fx - 1, fy + 1, 2, 4, fan_color);

            // Bagian tengah kipas
            self.draw_rect(fx - 1, fy - 1, 2, 2, hub_color);
        }

        // Menggambar Corgi
        let (tx, ty) = (
            self.trainer_pos.x as i32,
            self.trainer_pos.y as i32,
        );

        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);

        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;

        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        // Indikator ketika Corgi mendeteksi Mochi
        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }

        // Menggambar Mochi
        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );
    }
}
