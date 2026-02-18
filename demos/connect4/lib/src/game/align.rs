use embedded_graphics::Drawable;
use hal::pac::Screen;

use crate::animation::Animation;
use crate::images::ImageManager;

use super::board::Board;
use super::cell::Cell;
use super::direction::Direction;
use super::player::Player;

#[derive(Debug)]
pub struct Align {
    cells: [Cell; 4],
}

impl Align {
    pub fn find(board: &Board, cell: &Cell) -> Option<Align> {
        let player = board.get(cell);
        if player.is_none() {
            return None;
        }

        for d in Direction::MEMBERS {
            let mut cells = [*cell; 4];
            let mut l = 1;
            let d = Cell::unit(d);

            for i in 1..4 {
                let c = *cell + i * d;
                if board.get(&c) == player && l < 4{
                    cells[l] = c;
                    l += 1;
                } else {
                    break;
                }
            }

            for i in 1..4 {
                let c = *cell - i * d;
                if board.get(&c) == player && l < 4 {
                    cells[l] = c;
                    l += 1;
                } else {
                    break;
                }
            }

            if l >= 4 {
                return Some(Align { cells });
            }
        }

        None
    }
    
    pub fn draw(&self, player: Player, screen: &mut Screen, images: &ImageManager) {
        for i in 0..4 {
            images.cell_win(self.cells[i].x, self.cells[i].y).draw(screen).unwrap();
            Animation::new().init_position(self.cells[i], screen, images, player);
        }
    }
}
