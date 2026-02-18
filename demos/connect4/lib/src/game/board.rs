use super::cell::Cell;
use super::player::Player;

#[derive(Debug, Clone)]
pub struct Board {
    grid: [[Option<Player>; 6]; 7],
}

impl Board {
    pub const fn new() -> Board {
        Board {
            grid: [[const { None }; 6]; 7],
        }
    }

    pub const fn next(&self, col: i32) -> Option<Cell> {
        let mut i = 0;
        while i < 6 {
            if let None = self.grid[col as usize][i] {
                return Some(Cell::new(col, i as i32));
            }
            i += 1;
        }

        None
    }
    
    pub const fn push(&mut self, p: Player, col: i32) -> Option<Cell> {
        if let Some(cell) = self.next(col) {
            self.grid[cell.x as usize][cell.y as usize] = Some(p);
            return Some(cell);
        }
        None
    }

    pub const fn get(&self, cell: &Cell) -> Option<Player> {
        if 0 <= cell.y && cell.y < 6 {
            if 0 <= cell.x && cell.x < 7 {
                return self.grid[cell.x as usize][cell.y as usize];
            }
        }

        None
    }

    pub fn full(&self) -> bool {
        for x in 0..7 {
            if self.grid[x][5].is_none() {
                return false;
            }
        }

        true
    }
}
