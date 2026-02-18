use core::convert::Infallible;
use std::sync::Mutex;

use embedded_graphics::{
    prelude::{Dimensions, DrawTarget, OriginDimensions, Point, RgbColor, Size},
    Pixel
};
use embedded_graphics_simulator::SimulatorDisplay;

use super::screen::Color;
use super::screen::SCREEN_WIDTH;
use super::screen::SCREEN_HEIGHT;

static SCREEN: Mutex<Option<SimulatorDisplay<Color>>> = Mutex::new(None);

pub struct Screen {
    meta: [[u8; 120]; 160],
}

fn init_screen() {
    let mut screen = SCREEN.lock().unwrap();
    if let Some(_screen) = screen.as_mut() {
    } else {
       *screen = Some(
            SimulatorDisplay::new(Size::new(SCREEN_WIDTH, SCREEN_HEIGHT))
        );
    }
}

impl Screen {
    pub fn take() -> Option<Screen> {
        init_screen();
        Some(Screen {
            meta: [[0; 120]; 160],
        })
    }

    pub fn screen(&self) -> SimulatorDisplay<Color> {
        SCREEN.lock().unwrap().clone().unwrap()
    }

    pub fn read(&mut self, x: u32, y: u32) -> Color {
        let mut screen = SCREEN.lock().unwrap();
        if let Some(screen) = screen.as_mut() {
            if x < SCREEN_WIDTH && y < SCREEN_HEIGHT {
                screen.get_pixel(Point::new(x as i32, y as i32))
            } else {
                Color::BLACK
            }
        } else {
            Color::BLACK
        }
    }

    pub fn write(&mut self, x: u32, y: u32, color: Color) {
        self.write_point(Point::new(x as i32, y as i32), color);
    }

    pub fn write_point(&mut self, point: Point, color: Color) {
        let mut screen = SCREEN.lock().unwrap();
        if let Some(screen) = screen.as_mut() {
            if screen.bounding_box().contains(point) {
                screen.draw_iter([Pixel(point, color)]).unwrap();
            }
        }
    }

    pub fn read_meta(&mut self, x: u32, y: u32) -> u8 {
        if x < SCREEN_WIDTH && y < SCREEN_HEIGHT {
            self.meta[x as usize][y as usize]
        } else {
            0
        }
    }

    pub fn write_meta(&mut self, x: u32, y: u32, d: u8) {
        if x < SCREEN_WIDTH && y < SCREEN_HEIGHT {
            self.meta[x as usize][y as usize] = d;
        }
    }
}

impl DrawTarget for Screen {
    type Color = Color;
    type Error = Infallible;

    fn clear(&mut self, color: Self::Color) -> Result<(), Self::Error> {
        let mut screen = SCREEN.lock().unwrap();
        if let Some(screen) = screen.as_mut() {
            screen.clear(color)
        } else {
            Ok(())
        }
    }

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
        where
            I: IntoIterator<Item = Pixel<Self::Color>> {
        let mut screen = SCREEN.lock().unwrap();
        if let Some(screen) = screen.as_mut() {
            screen.draw_iter(pixels)
        } else {
            Ok(())
        }
    }
}

impl OriginDimensions for Screen {
    fn size(&self) -> Size {
        Size::new(SCREEN_WIDTH, SCREEN_HEIGHT)
    }
}
