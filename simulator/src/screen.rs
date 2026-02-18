use embedded_graphics::{prelude::{DrawTarget, Point}, Drawable, Pixel};
use hal::pac::{screen::{Color, SCREEN_HEIGHT, SCREEN_WIDTH}, Screen as Screen_};

pub struct Screen {
    pub red: [[u8; SCREEN_WIDTH as usize]; SCREEN_HEIGHT as usize],
    pub green: [[u8; SCREEN_WIDTH as usize]; SCREEN_HEIGHT as usize],
    pub blue: [[u8; SCREEN_WIDTH as usize]; SCREEN_HEIGHT as usize],
}

impl Screen {
    pub fn new() -> Screen {
        Screen {
            red: [[0; SCREEN_WIDTH as usize]; SCREEN_HEIGHT as usize],
            green: [[0; SCREEN_WIDTH as usize]; SCREEN_HEIGHT as usize],
            blue: [[0; SCREEN_WIDTH as usize]; SCREEN_HEIGHT as usize],
        }
    }

    pub fn update(&mut self) {
        self.draw(&mut Screen_::take().unwrap()).unwrap()
    }
}

impl Drawable for Screen {
    type Color = Color;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
        where
            D: DrawTarget<Color = Self::Color> {
        target.draw_iter(
            (0..(SCREEN_WIDTH * SCREEN_HEIGHT)).map(|i| {
                let x = (i % SCREEN_WIDTH) as usize;
                let y = (i / SCREEN_WIDTH) as usize;
                Pixel(
                    Point::new(x as i32, y as i32),
                    Color::new(self.red[y][x], self.green[y][x], self.blue[y][x]),
                )
            })
        )
    }
}
