#![no_std]

#[cfg(feature = "std")]
extern crate std;

pub mod random;
pub mod pac;
pub mod time;

#[cfg(feature = "std")]
pub fn reset() {
    use std::process::exit;

    exit(0)
}

#[cfg(not(feature = "std"))]
pub fn reset() {
    use core::arch::asm;
    unsafe {
        asm!("jalr zero, zero")
    }
}

#[cfg(not(feature = "std"))]
mod boot { // init sp and call main
    use core::arch::global_asm;
    global_asm!("
        .section .text._start
        .globl _start
        _start:
            li sp, 0x1fffc
            j main
    ");
}
