use embedded_graphics::prelude::Drawable;

use hal::pac::screen::Color;
use hal::pac::Screen;

use crate::game::cell::Cell;
use crate::game::player::Player;
use crate::images::ImageManager;

type Pixel = Cell;

#[derive(Debug)]
pub struct Animation {
    buffer: [Color; 8 * 9],
    position: Pixel,
    speed: Pixel,
}

fn cell_to_pixel(cell: Cell) -> Pixel {
    Cell::new(
        cell.x * 17,
        (cell.y * 17).min(98),
    )
}

fn update_speed(distance: i32, speed: i32, acceleration: i32, max_speed: i32, deceleration: i32) -> i32 {
    let deceleration_distance = max_speed.pow(2) / (2 * deceleration);

    if distance.abs() < deceleration_distance {
        return distance.abs() / 2 * distance.signum();
    }

    (speed.abs() + acceleration).min(max_speed) * distance.signum()
}

fn update_position(position: i32, target: i32, speed: i32) -> i32 {
    if (target - position).abs() <= speed.abs() {
        return target;
    }
    if (target - position).abs() <= 2 && speed.abs() <= 1 {
        return target;
    }

    position + speed
}

fn inbound(x: i32, y: i32) -> bool {
    (-25 <= x && x < 160 - 25) && (106 >= y && y > 106 - 120)
}

fn real_x(x: i32) -> u32 {
    (25 + x) as u32
}

fn real_y(y: i32) -> u32 {
    (106 - y) as u32
}

impl Animation {
    pub fn new() -> Animation {
        Animation {
            buffer: [Color::default(); 8 * 9],
            position: Pixel::new(0, 0),
            speed: Pixel::new(0, 0),
        }
    }

    fn write_buf(&mut self, screen: &mut Screen) {
        for i in 0..8 {
            for j in 0..9 {
                let x = self.position.x + i;
                let y = self.position.y + j;
                if inbound(x, y) {
                    self.buffer[(8 * j + i) as usize] = screen.read(real_x(x), real_y(y));
                }
            }
        }
    }

    pub fn clear(&self, screen: &mut Screen) {
        for i in 0..8 {
            for j in 0..9 {
                let x = self.position.x + i;
                let y = self.position.y + j;
                if inbound(x, y) {
                    screen.write(real_x(x), real_y(y), self.buffer[(8 * j + i) as usize]);
                    // assert_eq!(self.buffer[(8 * j + i) as usize], screen.read(real_x(x), real_y(y)));
                }
            }
        }
    }

    fn draw(&mut self, screen: &mut Screen, images: &ImageManager, player: Player) {
        const ALPHA: [(i32, i32); 10] = [
            (0, 0), (0, 2), (0, 4), (0, 6), (0, 8),
            (7, 0), (7, 2), (7, 4), (7, 6), (7, 8),
        ];

        self.write_buf(screen);
        match player {
            Player::R => images.player_r(0, 0, self.position.x, self.position.y).draw(screen).unwrap(),
            Player::V => images.player_v(0, 0, self.position.x, self.position.y).draw(screen).unwrap(),
        }
        for (i, j) in ALPHA {
            let x = self.position.x + i;
            let y = self.position.y + j;
            if inbound(x, y) {
                screen.write(real_x(x), real_y(y), self.buffer[(8 * j + i) as usize]);
            }
        }
    }

    pub fn init_position(&mut self, target: Cell, screen: &mut Screen, images: &ImageManager, player: Player) {
        self.position = cell_to_pixel(target);
        self.draw(screen, images, player);
    }
    
    pub fn update(&mut self, target: Cell, player: Player, screen: &mut Screen, images: &ImageManager) -> bool {
        let target = cell_to_pixel(target);
        
        if self.position != target {
            self.clear(screen);
            let diff = target - self.position;

            self.speed.x = update_speed(diff.x, self.speed.x, 2, 4, 2);
            self.speed.y = update_speed(diff.y, self.speed.y, 4, 10, 10);

            self.position.x = update_position(self.position.x, target.x, self.speed.x);
            self.position.y = update_position(self.position.y, target.y, self.speed.y);

            self.draw(screen, images, player);
        }

        self.position == target
    }
}
