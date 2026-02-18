#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    R = 0,
    V = 1,
}

impl Player {
    pub const fn other(&self) -> Player {
        match self {
            Self::R => Self::V,
            Self::V => Self::R,
        }
    }

    pub const fn turn(&mut self) {
        *self = self.other();
    }
}
