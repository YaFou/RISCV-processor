use core::time::Duration;

use super::GPIO;

pub struct Timer;

impl Timer {
    const OFFSET: u32 = 12;

    pub const fn new() -> Timer {
        Timer {}
    }

    pub fn take() -> Option<Timer> {
        Some(Timer {})
    }

    pub fn read_raw(&self) -> u32 {
        GPIO::read_raw(Timer::OFFSET)
    }

    pub fn now(&self) -> Duration {
        Duration::from_micros(self.read_raw() as u64 * 10)
    }
}
