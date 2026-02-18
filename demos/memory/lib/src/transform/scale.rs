const TABLE_SIZE: usize = 128;

pub struct Scale {
    table: [i32; TABLE_SIZE], // TODO: change to i8 when LB or SB is fixed
}

impl Scale {
    pub fn new(scale: i32) -> Scale {
        let mut table = [0; TABLE_SIZE];
        let mut d = scale;
        for i in 1..TABLE_SIZE {
            table[i] = d.wrapping_shr(7)
                .wrapping_add(1)
                .wrapping_shr(1);
            d += scale;
        }
        Self {
            table,
        }
    }

    #[inline(always)]
    pub fn scale(&self, point: i32, center: i32) -> (i32, i32) {
        
        let (start, end) = if center > point {(
            *self.table.get(center.wrapping_sub(point) as usize - 1).unwrap_or(&self.table[TABLE_SIZE - 1]),
            *self.table.get(center.wrapping_sub(point) as usize).unwrap_or(&self.table[TABLE_SIZE - 1]),
        )} else {(
            - self.table.get(point.wrapping_sub(center) as usize + 1).unwrap_or(&self.table[TABLE_SIZE - 1]),
            - self.table.get(point.wrapping_sub(center) as usize).unwrap_or(&self.table[TABLE_SIZE - 1]),
        )};

        (center + start, center + end)
    }
}
