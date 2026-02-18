use super::GPIO;

pub struct Display {
    hex0: Digit<0>,
    hex1: Digit<1>,
    hex2: Digit<2>,
    hex3: Digit<3>,
    hex4: Digit<4>,
    hex5: Digit<5>,
}

impl Display {
    pub fn take() -> Option<Display> {
        Some(Display {
            hex0: Digit::<0>::take()?,
            hex1: Digit::<1>::take()?,
            hex2: Digit::<2>::take()?,
            hex3: Digit::<3>::take()?,
            hex4: Digit::<4>::take()?,
            hex5: Digit::<5>::take()?,
        })
    }

    pub fn read(&self, i: usize) -> DigitState {
        match i {
            0 => DigitState::from(self.hex0.read_raw()),
            1 => DigitState::from(self.hex1.read_raw()),
            2 => DigitState::from(self.hex2.read_raw()),
            3 => DigitState::from(self.hex3.read_raw()),
            4 => DigitState::from(self.hex4.read_raw()),
            5 => DigitState::from(self.hex5.read_raw()),
            _ => panic!("Read out of the display"),
        }
    }

    pub fn write(&mut self, i: usize, value: DigitState) {
        match i {
            0 => self.hex0.write(value),
            1 => self.hex1.write(value),
            2 => self.hex2.write(value),
            3 => self.hex3.write(value),
            4 => self.hex4.write(value),
            5 => self.hex5.write(value),
            _ => panic!("Write out of the display"),
        }
    }

    pub fn display_number(&mut self, value: isize) {
        let mut i = 0;
        let mut positive = value.unsigned_abs();
        // Digits
        while i < 6 {
            self.write(i, DigitState::from(positive));
            positive /= 10;
            i += 1;
            if positive == 0 {
                break;
            }
        }
        // Sign
        if value < 0 && i < 6 {
            self.write(i, DigitState::MINUS);
            i += 1;
        }
        // Space before the number
        while i < 6 {
            self.write(i, DigitState::SPACE);
            i += 1;
        }
    }

    pub fn display_string(&mut self, string: &str) {
        let mut string = string.chars();
        self.write(5, DigitState::from(string.next().unwrap_or(' ')));
        self.write(4, DigitState::from(string.next().unwrap_or(' ')));
        self.write(3, DigitState::from(string.next().unwrap_or(' ')));
        self.write(2, DigitState::from(string.next().unwrap_or(' ')));
        self.write(1, DigitState::from(string.next().unwrap_or(' ')));
        self.write(0, DigitState::from(string.next().unwrap_or(' ')));
    }
}

pub struct Digit<const OFFSET: u32>;

impl<const OFFSET: u32> Digit<OFFSET> {
    pub fn take() -> Option<Digit<OFFSET>> {
        assert!(OFFSET < 6);
        Some(Digit::<OFFSET> {}) 
    }

    #[inline(always)]
    pub fn read_raw(&self) -> u8 {
        GPIO::read_raw(OFFSET)
    }

    #[inline(always)]
    pub fn write_raw(&mut self, value: u8) {
        GPIO::write_raw(OFFSET, value);
    }

    pub fn read(&self) -> DigitState {
        DigitState::from(self.read_raw())
    }

    pub fn write(&mut self, value: DigitState) {
        self.write_raw(value.raw);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DigitState {
    raw: u8
}

impl DigitState {
    pub const SPACE: DigitState = DigitState { raw: 0b0111_1111 };
    pub const MINUS: DigitState = DigitState { raw: 0b0011_1111 };
    pub const UNDERSCORE: DigitState = DigitState { raw: 0b0111_0111 };
    pub const EQUAL: DigitState = DigitState { raw: 0b0011_0111 };
    pub const SLASH: DigitState = DigitState { raw: 0b0010_1101 };
    pub const BACKSLASH: DigitState = DigitState { raw: 0b0001_1011 };
    pub const QUOTE: DigitState = DigitState { raw: 0b0101_1111 };
    pub const DOUBLEQUOTE: DigitState = DigitState { raw: 0b0101_1101 };
    // TODO: LBRACE, RBRACE, LPARENT, RPARENT
    pub const OTHER: DigitState = DigitState { raw: 0b0010_1100 };
    pub const DIGITS: [DigitState; 10] = [
        DigitState { raw: 0b0100_0000 }, // 0
        DigitState { raw: 0b0111_1001 }, // 1
        DigitState { raw: 0b0010_0100 }, // 2
        DigitState { raw: 0b0011_0000 }, // 3
        DigitState { raw: 0b0001_1001 }, // 4
        DigitState { raw: 0b0001_0010 }, // 5
        DigitState { raw: 0b0000_0010 }, // 6
        DigitState { raw: 0b0111_1000 }, // 7
        DigitState { raw: 0b0000_0000 }, // 8
        DigitState { raw: 0b0001_0000 }, // 9
    ];
    pub const LETTERS: [DigitState; 26] = [
        DigitState { raw: 0b0000_1000 }, // A
        DigitState { raw: 0b0000_0011 }, // B
        DigitState { raw: 0b0100_0110 }, // C
        DigitState { raw: 0b0010_0001 }, // D
        DigitState { raw: 0b0000_0110 }, // E
        DigitState { raw: 0b0000_1110 }, // F
        DigitState { raw: 0b0100_0010 }, // G
        DigitState { raw: 0b0000_1001 }, // H
        DigitState { raw: 0b0100_1111 }, // I
        DigitState { raw: 0b0110_0001 }, // J
        DigitState { raw: 0b0000_1011 }, // K
        DigitState { raw: 0b0100_0111 }, // L
        DigitState { raw: 0b0011_0111 }, // M
        DigitState { raw: 0b0010_1011 }, // N
        DigitState { raw: 0b0010_0011 }, // O
        DigitState { raw: 0b0000_1100 }, // P
        DigitState { raw: 0b0001_1000 }, // Q
        DigitState { raw: 0b0010_1111 }, // R
        DigitState { raw: 0b0001_0010 }, // S
        DigitState { raw: 0b0000_0111 }, // T
        DigitState { raw: 0b0100_0001 }, // U
        DigitState { raw: 0b0110_0011 }, // V
        DigitState { raw: 0b0000_0001 }, // W
        DigitState { raw: 0b0011_0011 }, // X
        DigitState { raw: 0b0000_1101 }, // Y
        DigitState { raw: 0b0010_0100 }, // Z
    ];

    pub fn get(&self, i: usize) -> bool {
        self.raw & (1 << i) > 0
    }
}

impl Default for DigitState {
    fn default() -> Self {
        DigitState::SPACE
    }
}

impl From<u8> for DigitState {
    fn from(value: u8) -> Self {
        DigitState {
            raw: value
        }
    }
}

impl From<usize> for DigitState {
    fn from(value: usize) -> Self {
        DigitState::DIGITS[value % 10]
    }
}

impl From<isize> for DigitState {
    fn from(value: isize) -> Self {
        DigitState::from(value.unsigned_abs())
    }
}

impl From<char> for DigitState {
    fn from(value: char) -> Self {
        match value {
            '0'..='9' => DigitState::DIGITS[value as usize - '0' as usize],
            'a'..='z' => DigitState::LETTERS[value as usize - 'a' as usize],
            'A'..='Z' => DigitState::LETTERS[value as usize - 'A' as usize],
            '-' => DigitState::MINUS,
            '_' => DigitState::UNDERSCORE,
            '=' => DigitState::EQUAL,
            '/' => DigitState::SLASH,
            '\\' => DigitState::BACKSLASH,
            ' ' => DigitState::SPACE,
            '\'' => DigitState::QUOTE,
            '"' => DigitState::DOUBLEQUOTE,
            _ => DigitState::OTHER,
        }
    }
}
