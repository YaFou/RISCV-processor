#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    Player1 = 0,
    Player2 = 1,
}

impl Player {
    pub fn other(&self) -> Player {
        match self {
            Player::Player1 => Player::Player2,
            Player::Player2 => Player::Player1,
        }
    }
}

impl From<usize> for Player {
    fn from(value: usize) -> Self {
        if value > 0 {
            Player::Player1
        } else {
            Player::Player2
        }
    }
}
