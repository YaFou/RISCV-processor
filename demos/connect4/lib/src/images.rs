use embedded_graphics::{image::Image, prelude::Point};
use tinyqoi::Qoi;

pub const BACKGROUND: &[u8] = include_bytes!("../assets/background.qoi");
pub const CELL: &[u8] = include_bytes!("../assets/cell.qoi");
pub const CELL_WIN: &[u8] = include_bytes!("../assets/cell-win.qoi");
pub const PLAYER_R: &[u8] = include_bytes!("../assets/player-r.qoi");
pub const PLAYER_V: &[u8] = include_bytes!("../assets/player-v.qoi");

pub struct ImageManager {
    background: Qoi<'static>,
    cell: Qoi<'static>,
    cell_win: Qoi<'static>,
    player_r: Qoi<'static>,
    player_v: Qoi<'static>,
}

impl ImageManager {
    pub fn new() -> Result<ImageManager, tinyqoi::Error> {
        Ok(ImageManager {
            background: Qoi::new(BACKGROUND)?,
            cell: Qoi::new(CELL)?,
            cell_win: Qoi::new(CELL_WIN)?,
            player_r: Qoi::new(PLAYER_R)?,
            player_v: Qoi::new(PLAYER_V)?,
        })
    }

    pub const fn background(&self) -> Image<'_, Qoi<'static>> {
        Image::new(&self.background, Point::zero())
    }

    pub const fn cell(&self, x: i32, y: i32) -> Image<'_, Qoi<'static>> {
        Image::new(
            &self.cell,
            Point::new(22 + x * 17, 11 + (5 - y) * 17),
        )
    }

    pub const fn cell_win(&self, x: i32, y: i32) -> Image<'_, Qoi<'static>> {
        Image::new(
            &self.cell_win,
            Point::new(23 + x * 17, 12 + (5 - y) * 17),
        )
    }

    pub const fn player_r(&self, x: i32, y: i32, dx: i32, dy: i32) -> Image<'_, Qoi<'static>> {
        Image::new(
            &self.player_r,
            Point::new(25 + x * 17 + dx, 13 + (5 - y) * 17 - dy),
        )
    }

    pub const fn player_v(&self, x: i32, y: i32, dx: i32, dy: i32) -> Image<'_, Qoi<'static>> {
        Image::new(
            &self.player_v,
            Point::new(25 + x * 17 + dx, 13 + (5 - y) * 17 - dy),
        )
    }
}
