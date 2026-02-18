use super::board::Board;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Selection {
    pub x: usize,
    pub y: usize,
}

impl Selection {
    pub fn new(board: &Board) -> Selection {
        Selection::default()
            .next_right(board)
            .next_left(board)
    }

    fn next_valid_v(&self, board: &Board, dir: bool) -> Selection {
        let p = self.y + self.x * 4;

        for i in 1..24 {
            let o = if dir {i} else {24 - i};
            let x = ((p + o) / 4) % 6;
            let y = (p + o) % 4;
            if board.cards[x][y].is_some() {
                return Selection { x, y };
            }
        }

        return self.clone();
    }
    
    fn next_valid_h(&self, board: &Board, dir: bool) -> Selection {
        let p = self.x + self.y * 6;

        for i in 1..24 {
            let o = if dir {i} else {24 - i};
            let y = ((p + o) / 6) % 4;
            let x = (p + o) % 6;
            if board.cards[x][y].is_some() {
                return Selection { x, y };
            }
        }

        return self.clone();
    }

    pub fn next_up(&self, board: &Board) -> Selection {
        self.next_valid_v(board, false)
    }
    
    pub fn next_down(&self, board: &Board) -> Selection {
        self.next_valid_v(board, true)
    }

    pub fn next_left(&self, board: &Board) -> Selection {
        self.next_valid_h(board, false)
    }
    
    pub fn next_right(&self, board: &Board) -> Selection {
        self.next_valid_h(board, true)
    }
}
