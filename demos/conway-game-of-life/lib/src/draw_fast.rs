use embedded_graphics::prelude::RgbColor;
use hal::pac::screen::Color;
use hal::pac::Screen;

use crate::State;
use crate::util::u128_to_u32s;

impl State {
    pub fn draw_fast(&self, screen: &mut Screen) {
        for x in 0..160 {
            let w = u128_to_u32s(self.cells[x as usize]);
            for y in 0..32 {
                if w[0] & 1u32.wrapping_shl(y) > 0 {
                    screen.write(x, y, Color::BLACK);
                } else {
                    screen.write(x, y, Color::WHITE);
                }
                if w[1] & 1u32.wrapping_shl(y) > 0 {
                    screen.write(x, y + 32, Color::BLACK);
                } else {
                    screen.write(x, y + 32, Color::WHITE);
                }
                if w[2] & 1u32.wrapping_shl(y) > 0 {
                    screen.write(x, y + 64, Color::BLACK);
                } else {
                    screen.write(x, y + 64, Color::WHITE);
                }
                if w[3] & 1u32.wrapping_shl(y) > 0 {
                    screen.write(x, y + 96, Color::BLACK);
                } else {
                    screen.write(x, y + 96, Color::WHITE);
                }
            }
        }
    }
}
