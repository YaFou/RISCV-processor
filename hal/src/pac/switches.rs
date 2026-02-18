use super::GPIO;

pub struct Switches;

impl Switches {
    const OFFSET: u32 = 8;

    pub fn take() -> Option<Switches> {
        Some(Switches {})
    }

    pub fn read_raw(&self) -> u16 {
        GPIO::read_raw(Switches::OFFSET)
    }

    #[cfg(feature = "writable-inputs")]
    pub fn write_raw(&mut self, value: u16) {
        GPIO::write_raw(Switches::OFFSET, value);
    }

    pub fn read(&self) -> SwitchesState {
        SwitchesState::from(self.read_raw())
    }

    #[cfg(feature = "writable-inputs")]
    pub fn write(&mut self, value: SwitchesState) {
        self.write_raw(value.raw);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SwitchesState {
    raw: u16
}

impl SwitchesState {
    pub const ALL_OFF: SwitchesState = SwitchesState {
        raw: 0x0000
    };
    pub const ALL_ON: SwitchesState = SwitchesState {
        raw: 0x03ff
    };

    pub fn new() -> SwitchesState {
        SwitchesState {
            raw: 0
        }
    }

    #[inline]
    pub fn clear(&mut self) {
        self.raw = 0;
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

    pub fn diff(&self, other: &SwitchesState) -> SwitchesState {
        SwitchesState::from(self.raw ^ other.raw)
    }
}

impl Default for SwitchesState {
    fn default() -> Self {
        SwitchesState::new()
    }
}

impl From<u16> for SwitchesState {
    fn from(value: u16) -> Self {
        SwitchesState {
            raw: value
        }
    }
}

impl From<super::LedsState> for SwitchesState {
    fn from(value: super::LedsState) -> Self {
        SwitchesState::from(u16::from(value))
    }
}

impl From<SwitchesState> for u16 {
    fn from(value: SwitchesState) -> u16 {
        value.raw
    }
}

#[cfg(feature = "std")]
#[cfg(test)]
mod test {
    use super::SwitchesState;

    #[test]
    fn inverse() {
        let mut state = SwitchesState::new();
        state.inverse();
        assert_eq!(state.raw, 0b1111111111);
        let mut state = SwitchesState { raw: 0b1001101010 };
        state.inverse();
        assert_eq!(state.raw, 0b0110010101);
        state.inverse();
        assert_eq!(state.raw, 0b1001101010);
    }

    #[test]
    fn get() {
        let state = SwitchesState { raw: 0b1001101010 };
        assert_eq!(state.get(0), false);
        assert_eq!(state.get(1), true);
        assert_eq!(state.get(2), false);
        assert_eq!(state.get(5), true);
        assert_eq!(state.get(8), false);
        assert_eq!(state.get(9), true);
    }

    #[test]
    fn set() {
        let mut state = SwitchesState { raw: 0b0000011111 };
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
        let mut state = SwitchesState::new();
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

    #[test]
    fn diff() {
        let state1 = SwitchesState { raw: 0b1001110101};
        let state2 = SwitchesState { raw: 0b1110111001};
        assert_eq!(state2.diff(&state1).raw, 0b0111001100);
    }
}
