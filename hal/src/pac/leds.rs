use super::GPIO;

pub struct Leds;

impl Leds {
    const OFFSET: u32 = 6;
    
    pub fn take() -> Option<Leds> {
        Some(Leds {}) 
    }

    #[inline(always)]
    pub fn read_raw(&self) -> u16 {
        GPIO::read_raw(Leds::OFFSET)
    }

    #[inline(always)]
    pub fn write_raw(&mut self, value: u16) {
        GPIO::write_raw(Leds::OFFSET, value);
    }

    pub fn read(&self) -> LedsState {
        LedsState::from(self.read_raw())
    }

    pub fn write(&mut self, value: LedsState) {
        self.write_raw(value.raw);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LedsState {
    raw: u16
}

impl LedsState {
    pub fn new() -> LedsState {
        LedsState {
            raw: 0
        }
    }

    #[inline]
    pub fn clear(&mut self) {
        self.raw = 0;
    }

    #[inline]
    pub fn rotate_left(&mut self, n: usize) {
        let r1 = self.raw.wrapping_shl(n as u32);
        let r2 = self.raw.wrapping_shr(10 - n as u32);
        self.raw = (r1 + r2) & 0x03ff;
    }

    #[inline]
    pub fn rotate_right(&mut self, n: usize) {
        self.rotate_left(10 - n);
    }

    #[inline]
    pub fn inverse(&mut self) {
        self.raw ^= 0x03ff;
    }

    #[inline]
    pub fn get(&self, i: usize) -> bool {
        self.raw & (1 << i) > 0
    }

    #[inline]
    pub fn set(&mut self, i: usize, state: bool) {
        if state {
            self.raw |= 1 << i;
        } else {
            self.raw &= !(1 << i);
        }
    }

    #[inline]
    pub fn flip(&mut self, i: usize) {
        self.raw ^= 1 << i;
    }

    pub fn apply<F>(&mut self, func: F) where F: Fn(usize, bool) -> bool {
        for i in 0..10 {
            self.set(i, func(i, self.get(i)));
        }
    }
}

impl From<u16> for LedsState {
    fn from(value: u16) -> Self {
        LedsState {
            raw: value
        }
    }
}

impl Default for LedsState {
    fn default() -> Self {
        LedsState::new()
    }
}

impl From<super::SwitchesState> for LedsState {
    fn from(value: super::SwitchesState) -> Self {
        LedsState::from(u16::from(value))
    }
}

impl From<LedsState> for u16 {
    fn from(value: LedsState) -> u16 {
        value.raw
    }
}

#[cfg(feature = "std")]
#[cfg(test)]
mod test {
    use super::LedsState;

    #[test]
    fn rotate() {
        let mut state = LedsState { raw: 0b1111111110 };
        state.rotate_left(0);
        assert_eq!(state.raw, 0b1111111110);
        state.rotate_left(1);
        assert_eq!(state.raw, 0b1111111101);
        state.rotate_left(2);
        assert_eq!(state.raw, 0b1111110111);
        state.rotate_left(9);
        assert_eq!(state.raw, 0b1111111011);
        state.rotate_left(10);
        assert_eq!(state.raw, 0b1111111011);
        state.rotate_right(0);
        assert_eq!(state.raw, 0b1111111011);
        state.rotate_right(5);
        assert_eq!(state.raw, 0b1101111111);
        state.rotate_right(1);
        assert_eq!(state.raw, 0b1110111111);
        state.rotate_right(3);
        assert_eq!(state.raw, 0b1111110111);
        state.rotate_right(4);
        assert_eq!(state.raw, 0b0111111111);
    }

    #[test]
    fn inverse() {
        let mut state = LedsState::new();
        state.inverse();
        assert_eq!(state.raw, 0b1111111111);
        let mut state = LedsState { raw: 0b1001101010 };
        state.inverse();
        assert_eq!(state.raw, 0b0110010101);
        state.inverse();
        assert_eq!(state.raw, 0b1001101010);
    }

    #[test]
    fn get() {
        let state = LedsState { raw: 0b1001101010 };
        assert_eq!(state.get(0), false);
        assert_eq!(state.get(1), true);
        assert_eq!(state.get(2), false);
        assert_eq!(state.get(5), true);
        assert_eq!(state.get(8), false);
        assert_eq!(state.get(9), true);
    }

    #[test]
    fn set() {
        let mut state = LedsState { raw: 0b0000011111 };
        state.set(0, false);
        assert_eq!(state.raw, 0b0000011110);
        state.set(0, true);
        assert_eq!(state.raw, 0b0000011111);
        state.set(6, false);
        assert_eq!(state.raw, 0b0000011111);
        state.set(6, true);
        assert_eq!(state.raw, 0b0001011111);
        state.set(0, true);
        state.set(1, false);
        state.set(2, true);
        state.set(3, false);
        state.set(4, true);
        state.set(5, false);
        state.set(6, true);
        state.set(7, false);
        state.set(8, true);
        state.set(9, false);
        assert_eq!(state.raw, 0b0101010101);
    }

    #[test]
    fn flip() {
        let mut state = LedsState::new();
        assert_eq!(state.raw, 0b0000000000);
        state.flip(1);
        assert_eq!(state.raw, 0b0000000010);
        state.flip(5);
        assert_eq!(state.raw, 0b0000100010);
        state.flip(6);
        assert_eq!(state.raw, 0b0001100010);
        state.flip(9);
        assert_eq!(state.raw, 0b1001100010);
        state.flip(0);
        assert_eq!(state.raw, 0b1001100011);
        state.flip(0);
        assert_eq!(state.raw, 0b1001100010);
        state.flip(9);
        assert_eq!(state.raw, 0b0001100010);
        state.flip(6);
        assert_eq!(state.raw, 0b0000100010);
    }
}
