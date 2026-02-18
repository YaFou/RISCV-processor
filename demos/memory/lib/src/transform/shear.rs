use embedded_graphics::prelude::*;

use super::Direction;

const TABLE_SIZE: usize = 128;

pub struct Shear {
    table: [i32; TABLE_SIZE], // TODO: change to i8 when LB or SB is fixed
    direction: Direction,
}

impl Shear {
    pub fn new(direction: Direction, skew: i32) -> Shear {
        let mut table = [0; TABLE_SIZE];
        let mut d = skew;
        for i in 1..TABLE_SIZE {
            table[i] = d.wrapping_shr(7)
                .wrapping_add(1)
                .wrapping_shr(1);
            d += skew;
        }
        Self {
            table,
            direction,
        }
    }

    pub fn table(&self) -> &[i32; TABLE_SIZE] {
        &self.table
    }

    #[inline(always)]
    pub fn shear(&self, mut point: Point, center: Point) -> Point {
        let row = self.direction.get_row(&point);
        let center = self.direction.get_row(&center);
        
        *self.direction.get_line_mut(&mut point) += {
            if center > row {
                *self.table.get(center.wrapping_sub(row) as usize).unwrap_or(&self.table[TABLE_SIZE - 1])
            } else {
                - self.table.get(row.wrapping_sub(center) as usize).unwrap_or(&self.table[TABLE_SIZE - 1])
            }
        };

        point
    }
}
