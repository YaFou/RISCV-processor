use hal::random::Rng;

use super::{card::Card, selection::Selection};

const PAIRS: usize = crate::images::FRONT.len();
const CARDS: usize = Board::H * Board::W;

#[derive(Debug, Clone)]
pub struct Board {
    pub cards: [[Option<Card>; Board::H]; Board::W],
    pub selected: Option<Selection>,
    pub selection_size: u32,
}

fn random_pairs(rng: &mut Rng) -> [usize; CARDS / 2] {
    let mut pairs = [0; PAIRS];

    for i in 0..pairs.len() {
        pairs[i] = i;
    }
    
    rng.shuffle(&mut pairs);

    *pairs.first_chunk().unwrap()
}

fn random_cards(rng: &mut Rng) -> [usize; CARDS] {
    let pairs = random_pairs(rng);
    let mut cards = [0; CARDS];

    for i in 0..cards.len() {
        cards[i] = pairs[i / 2];
    }
    
    rng.shuffle(&mut cards);

    cards
}

impl Board {
    pub const H: usize = 4;
    pub const W: usize = 6;

    pub fn new(rng: &mut Rng) -> Board {
        let mut cards = [[const {None}; 4]; 6];
        for (i, c) in random_cards(rng).iter().enumerate() {
            let x = i % 6;
            let y = i / 6;
            cards[x][y] = Some(Card::new(x, y, *c));
        }

        Board {
            cards,
            selected: None,
            selection_size: 1 << 8,
        }
    }

    pub fn empty(&self) -> bool {
        for x in 0..Board::W {
            for y in 0..Board::H {
                if self.cards[x][y].is_some() {
                    return false;
                }
            }
        }

        true
    }

    pub fn get(&self, selection: Selection) -> Option<&Card> {
        self.cards.get(selection.x)?.get(selection.y)?.as_ref()
    }
    
    pub fn get_mut(&mut self, selection: Selection) -> Option<&mut Card> {
        self.cards.get_mut(selection.x)?.get_mut(selection.y)?.as_mut()
    }

    pub fn take(&mut self, selection: Selection) -> Option<Card> {
        self.cards.get_mut(selection.x)?.get_mut(selection.y)?.take()
    }
}
