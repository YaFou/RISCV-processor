pub enum Direction {
    Horizontal,
    Vertical,
    FirstDiag,
    SecondDiag,
}

impl Direction {
    pub const MEMBERS: [Direction; 4] = [
        Direction::Horizontal,
        Direction::Vertical,
        Direction::FirstDiag,
        Direction::SecondDiag,
    ];
}

