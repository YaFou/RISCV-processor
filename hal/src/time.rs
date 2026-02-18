#[cfg(not(feature = "std"))]
use core::arch::asm;
#[cfg(not(feature = "std"))]
use core::time::Duration;

#[cfg(not(feature = "std"))]
use super::pac::Timer;

#[cfg(not(feature = "std"))]
pub fn delay(duration: Duration) {
    let timer = Timer::take().unwrap();
    let start = timer.now();
    while timer.now() - start < duration {
        unsafe {
            asm!("nop");
        }
    }
}

#[cfg(feature = "std")]
pub use std::thread::sleep as delay;
