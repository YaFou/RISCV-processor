use embedded_graphics::prelude::DrawTarget;
use embedded_graphics::prelude::Point;
use embedded_graphics::Pixel;
use hal::pac::Screen;

use super::constantes::{SIZE_PIXEL, WHITE};
use super::cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Food {
    pub cell : Cell
}

impl Food {
    pub const fn new(x: i32, y: i32) -> Food {
        let c : Cell = Cell::new(x,y);
        Food {
            cell:c,
        }
    }

    pub fn show(&self,target: &mut Screen){
        let cell = &self.cell;
        for i in 0..SIZE_PIXEL {
            for j in 0..SIZE_PIXEL{
                let p = Pixel(
                    Point::new(cell.x*SIZE_PIXEL + i, cell.y*SIZE_PIXEL + j),
                    WHITE
                );
                target.draw_iter([p]).unwrap();
            }
        }
    }
}

