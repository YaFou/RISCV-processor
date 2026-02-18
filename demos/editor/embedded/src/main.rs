#![no_std]
#![no_main]

use core::panic::PanicInfo;

use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::FONT_5X7;
use embedded_graphics::prelude::DrawTarget;
use embedded_graphics::prelude::Drawable;
use embedded_graphics::prelude::Point;
use embedded_graphics::prelude::RgbColor;
use embedded_graphics::text::Text;
use hal::pac::Display;
use hal::pac::{Screen, screen::Color};

#[unsafe(no_mangle)]
fn main() -> ! {
    lib::main();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut screen = Screen::take().unwrap();
    let mut display = Display::take().unwrap();
    screen.clear(Color::BLUE).unwrap();

    let style = MonoTextStyle::new(&FONT_5X7, Color::WHITE);
    Text::new(
        info.location().unwrap().file().get(..32).unwrap(),
        Point::new(0, 7),
        style,
    )
    .draw(&mut screen)
    .unwrap();
    Text::new(
        info.location().unwrap().file().get(32..).unwrap(),
        Point::new(0, 15),
        style,
    )
    .draw(&mut screen)
    .unwrap();
    Text::new(
        info.message().as_str().unwrap_or_default(),
        Point::new(0, 23),
        style,
    )
    .draw(&mut screen)
    .unwrap();

    display.display_number(info.location().unwrap().line() as isize);

    loop {}
}
