use super::align::Align;
use super::board::Board;
use super::cell::Cell;
use super::player::Player;

pub struct State {
    pub player: Player,
    pub col: i32,
    board: Board,
}

impl State {
    pub fn new() -> State {
        State {
            player: Player::R,
            col: 3,
            board: Board::new(),
        }
    }

    pub fn left(&mut self) {
        self.col = (self.col - 1).clamp(0, 6);
    }

    pub fn right(&mut self) {
        self.col = (self.col + 1).clamp(0, 6);
    }

    pub fn play(&mut self) -> Option<Align> {
        if let Some(cell) = self.board.push(self.player, self.col) {
            self.player.turn();
            return Align::find(&self.board, &cell);
        }
        None 
    }

    pub fn full(&self) -> bool {
        self.board.full()
    }

    pub fn next(&self) -> Option<Cell> {
        self.board.next(self.col)
    }
}
