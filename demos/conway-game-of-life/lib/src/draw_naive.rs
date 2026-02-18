use embedded_graphics::prelude::DrawTarget;
use embedded_graphics::prelude::RgbColor;
use embedded_graphics::prelude::Point;
use embedded_graphics::Pixel;
use hal::pac::Screen;
use hal::pac::screen::Color;

use crate::State;

impl State {
    pub fn draw_naive(&self, target: &mut Screen) {
        const OFF: Color = Color::WHITE;
        const ON: Color = Color::BLACK;
        for x in 0..160 {
            for y in 0..120 {
                let p = Pixel(
                    Point::new(x as i32, y as i32),
                    if self.get_cell(x, y) { ON } else { OFF }
                );
                target.draw_iter([p]).unwrap();
            }
        }
    }
}
