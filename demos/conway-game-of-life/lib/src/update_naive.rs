use crate::State;

impl State {
    fn neighbours(&self, x: isize, y: isize) -> usize {
        self.get_cell(x - 1, y - 1) as usize
        + self.get_cell(x, y - 1) as usize
        + self.get_cell(x + 1, y - 1) as usize
        + self.get_cell(x - 1, y) as usize
        + self.get_cell(x + 1, y) as usize
        + self.get_cell(x - 1, y + 1) as usize
        + self.get_cell(x, y + 1) as usize
        + self.get_cell(x + 1, y + 1) as usize
    }

    pub fn get_cell(&self, x: isize, y: isize) -> bool {
        self.cells[((160 + x) % 160) as usize] & 1 << ((120 + y) % 120) > 0
    }

    fn set_cell(&mut self, x: isize, y: isize, alive: bool) {
        if alive {
            self.cells[((160 + x) % 160) as usize] |= 1 << ((120 + y) % 120);
        } else {
            self.cells[((160 + x) % 160) as usize] &= !(1 << ((120 + y) % 120));
        }
    }

    fn next(&self) -> State {
        let mut next = State::new();

        for x in 0..160 {
            for y in 0..120 {
                match (self.get_cell(x, y), self.neighbours(x, y)) {
                    (true, 2..4) => next.set_cell(x, y, true),
                    (false, 3) => next.set_cell(x, y, true),
                    _ => next.set_cell(x, y, false),
                }
            }
        }

        next
    }
    
    pub fn update_naive(&mut self) {
        *self = self.next();
    }
}
