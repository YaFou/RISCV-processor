use core::time::Duration;
use std::sync::LazyLock;
use std::time::Instant;

static START_TIME: LazyLock<Instant> = LazyLock::new(|| Instant::now());

pub struct Timer;

impl Timer {
    pub fn take() -> Option<Timer> {
        Some(Timer {})
    }

    pub fn read_raw(&self) -> u32 {
        (((*START_TIME).elapsed().as_micros() / 10) % 2u128.pow(32)) as u32
    }

    pub fn now(&self) -> Duration {
        Duration::from_micros(self.read_raw() as u64 * 10)
    }
}
