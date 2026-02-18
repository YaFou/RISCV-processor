#![no_std]
#![no_main]

use core::panic::PanicInfo;

use hal::pac::Display;

#[unsafe(no_mangle)]
fn main() -> ! {
    lib::main();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut display = Display::take().unwrap();
    match info.message().as_str() {
        Some(string) => display.display_string(string),
        None => display.display_string("Panic"),
    }
    loop {}
}
