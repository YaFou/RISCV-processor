use core::ops::{Add, Mul, Neg, Sub};

use super::direction::Direction;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    pub const fn new(x: i32, y: i32) -> Cell {
        Cell {
            x,
            y,
        }
    }

    pub const fn unit(direction: Direction) -> Cell {
        match direction {
            Direction::Horizontal => Cell::new(1, 0),
            Direction::Vertical => Cell::new(0, 1),
            Direction::FirstDiag => Cell::new(1, 1),
            Direction::SecondDiag => Cell::new(1, -1),
        }
    }
}

impl Add<Cell> for Cell {
    type Output = Cell;

    fn add(self, rhs: Cell) -> Self::Output {
        Cell::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Neg for Cell {
    type Output = Cell;

    fn neg(self) -> Self::Output {
        Cell::new(-self.x, -self.y)
    }
}

impl Sub<Cell> for Cell {
    type Output = Cell;
    
    fn sub(self, rhs: Cell) -> Self::Output {
        self + -rhs
    }
}

impl Mul<i32> for Cell {
    type Output = Cell;

    fn mul(self, rhs: i32) -> Self::Output {
        Cell::new(rhs * self.x, rhs * self.y)
    }
}

impl Mul<Cell> for i32 {
    type Output = Cell;

    fn mul(self, rhs: Cell) -> Self::Output {
        rhs * self
    }
}
