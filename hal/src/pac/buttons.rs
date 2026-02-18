use super::GPIO;

pub struct Buttons;

impl Buttons {
    const OFFSET: u32 = 10;

    pub fn take() -> Option<Buttons> {
        Some(Buttons {})
    }

    pub fn read_raw(&self) -> u8 {
        GPIO::read_raw(Buttons::OFFSET)
    }

    #[cfg(feature = "writable-inputs")]
    pub fn write_raw(&mut self, value: u8) {
        GPIO::write_raw(Buttons::OFFSET, value);
    }

    pub fn read(&self, i: usize) -> bool {
        self.read_raw() & (1 << i) == 0
    }

    #[cfg(feature = "writable-inputs")]
    pub fn write(&mut self, i: usize, value: bool) {
        let state = self.read_raw();
        self.write_raw(
            (state & !(1 << i))
            | (((!value) as u8) << i)
        );
    }
}
