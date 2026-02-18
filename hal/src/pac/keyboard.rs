use crate::pac::GPIO;

pub struct Keyboard {
    ascii_table: u128,
    old_ascii_table: u128,
    diff: u128,
}

impl Keyboard {
    const OFFSET: u32 = 20;

    pub fn take() -> Option<Keyboard> {
        Some(Keyboard {
            ascii_table: 0,
            old_ascii_table: 0,
            diff: 0,
        })
    }

    pub fn fetch_ascii_table(&mut self) {
        let part0: u32 = GPIO::read_raw(Keyboard::OFFSET);
        let part1: u32 = GPIO::read_raw(Keyboard::OFFSET + 4);
        let part2: u32 = GPIO::read_raw(Keyboard::OFFSET + 8);
        let part3: u32 = GPIO::read_raw(Keyboard::OFFSET + 12);
        self.old_ascii_table = self.ascii_table;
        self.ascii_table = (part0 as u128)
            + ((part1 as u128) << 32)
            + ((part2 as u128) << 64)
            + ((part3 as u128) << 96);
        self.diff = (self.ascii_table ^ self.old_ascii_table) & self.ascii_table;
    }

    pub fn key_pressed(&self, c: u8) -> bool {
        (self.ascii_table >> c) & 1 == 1
    }

    pub fn key_just_pressed(&self, c: u8) -> bool {
        (self.diff >> c) & 1 == 1
    }
}
