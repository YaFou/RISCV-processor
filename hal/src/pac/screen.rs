use core::convert::Infallible;

use embedded_graphics::{pixelcolor::Rgb888, prelude::{DrawTarget, OriginDimensions, Point, Size}, Pixel};

pub type Color = Rgb888;
pub const SCREEN_WIDTH: u32 = 160;
pub const SCREEN_HEIGHT: u32 = 120;

pub struct Screen;

impl Screen {
    const OFFSET: u32 = 0x200000;

    pub fn take() -> Option<Screen> {
        Some(Screen {})
    }

    #[inline]
    pub fn read(&mut self, x: u32, y: u32) -> Color {
        unsafe {
            core::ptr::read_volatile(
                (Screen::OFFSET + (x << 2) + (y << 10)) as *const Color
            )
        }
    }

    #[inline]
    pub fn write(&mut self, x: u32, y: u32, color: Color) {
        if x < SCREEN_WIDTH && y < SCREEN_HEIGHT {
            unsafe {
                core::ptr::write_volatile(
                    (Screen::OFFSET + (x << 2) + (y << 10)) as *mut Color,
                    color,
                );
            }
        }
    }

    #[inline(always)]
    fn meta_addr(&self, x: u32, y: u32) -> u32 {
        Screen::OFFSET + 120 << 2 + ((x / 2) << 2) + (x % 2) + (y << 10)
    }
    
    #[inline]
    pub fn read_meta(&mut self, x: u32, y: u32) -> u8 {
        unsafe {
            if x < SCREEN_WIDTH && y < SCREEN_HEIGHT {
                core::ptr::read_volatile(
                    self.meta_addr(x, y) as *const u8
                )
            } else {
                0
            }
        }
    }

    #[inline]
    pub fn write_meta(&mut self, x: u32, y: u32, d: u8) {
        unsafe {
            if x < SCREEN_WIDTH && y < SCREEN_HEIGHT {
                core::ptr::write_volatile(
                    self.meta_addr(x, y) as *mut u8,
                    d
                );
            }
        }
    }

    pub fn write_point(&mut self, point: Point, color: Color) {
        self.write(point.x as u32, point.y as u32, color);
    }
}

impl DrawTarget for Screen {
    type Color = Color;
    type Error = Infallible;

    fn clear(&mut self, color: Self::Color) -> Result<(), Self::Error> {
        for x in 0..SCREEN_WIDTH {
            for y in 0..SCREEN_HEIGHT {
                self.write(x, y, color);
            }
        }
        Ok(())
    }

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
        where
            I: IntoIterator<Item = Pixel<Self::Color>> {
        for p in pixels {
            self.write(p.0.x as u32, p.0.y as u32, p.1);
        }
        Ok(())
    }
}

impl OriginDimensions for Screen {
    fn size(&self) -> Size {
        Size::new(SCREEN_WIDTH, SCREEN_HEIGHT)
    }
}
