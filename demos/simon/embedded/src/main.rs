#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
fn main() -> ! {
    lib::main();
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
