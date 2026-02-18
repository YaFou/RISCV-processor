use hal::random::Rng;

use super::{board::Board, player::Player, selection::Selection};

#[derive(Debug, Clone)]
pub struct CommonState {
    pub player: Player,
    pub selection: Option<Selection>,
    pub board: Board,
}

impl CommonState {
    fn new(rng: &mut Rng) -> CommonState {
        CommonState {
            player: Player::Player1,
            selection: None,
            board: Board::new(rng),
        }
    }
}

pub enum State {
    Returned0(CommonState),
    Returning1(CommonState, Selection, u32),
    Returned1(CommonState, Selection),
    Returning2(CommonState, Selection, Selection, u32),
    Matching2(CommonState, Selection, Selection, u32),
    Waiting2(CommonState, Selection, Selection, u32),
    Reseting2(CommonState, Selection, Selection, u32),
    Starting(CommonState),
}

impl State {
    pub fn new(rng: &mut Rng) -> State {
        State::Starting(CommonState::new(rng))
    }

    pub fn selecting(&self) -> bool {
        match self {
            Self::Returned0(_) => true,
            Self::Returned1(_, _) => true,
            _ => false,
        }
    }

    pub fn common(&self) -> &CommonState {
        match self {
            State::Returned0(c) => c,
            State::Returning1(c, _, _) => c,
            State::Returned1(c, _) => c,
            State::Returning2(c, _, _, _) => c,
            State::Matching2(c, _, _, _) => c,
            State::Waiting2(c, _, _, _) => c,
            State::Reseting2(c, _, _, _) => c,
            State::Starting(c) => c,
        }
    }
    
    pub fn common_mut(&mut self) -> &mut CommonState {
        match self {
            State::Returned0(c) => c,
            State::Returning1(c, _, _) => c,
            State::Returned1(c, _) => c,
            State::Returning2(c, _, _, _) => c,
            State::Matching2(c, _, _, _) => c,
            State::Waiting2(c, _, _, _) => c,
            State::Reseting2(c, _, _, _) => c,
            State::Starting(c) => c,
        }
    }
}
