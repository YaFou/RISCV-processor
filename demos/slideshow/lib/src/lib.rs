#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod animation;
mod math;
mod render;
mod transform;

use core::time::Duration;

use embedded_graphics::prelude::*;
use hal::{pac::{screen::Color, Display, Screen, Switches, Timer}, time::delay};
use render::image::Image;
use transform::{scale::Scale, Transform};

const IMAGE: &[u8] = include_bytes!("../assets/fpga.qoi");

#[inline(always)]
pub fn main() -> ! {
    let mut screen = Screen::take().unwrap();
    let mut display = Display::take().unwrap();
    let switches = Switches::take().unwrap();
    let time = Timer::take().unwrap();

    // let image = Image::new(IMAGE).unwrap();
    let mut angle = 12;
    let mut size = 1;
    let point = Point::new(80, 60);
    let image = Polygon::new(
        [
            Point::new(0, 0),
            Point::new(0, 40),
            Point::new(0, 80),
            Point::new(40, 80),
            Point::new(80, 80),
            Point::new(80, 40),
            Point::new(80, 0),
            Point::new(40, 0),
            Point::new(0, 0),
        ],
        Color::BLACK,
        Point::new(40, 40),
    );



    loop {
        let sw = switches.read();
        let start = time.now();
        if !sw.get(0) {
            let _ = screen.clear(Color::CSS_PALE_GOLDENROD);
        }
        
        if !sw.get(1) {
            let transform = Transform::rotate(point, angle);
            let scale = Scale::new(size);
            image.render_scaled(&mut screen, &transform, &scale, &scale);
            angle += 1;
            size += 1;
        } else if sw.get(2) {
            let transform = Transform::orient(point, transform::orient::Orientation::Rotate90);
            image.render(&mut screen, &transform);
        } else if sw.get(3) {
            let transform = Transform::shear2(point, 0.into(), 127);
            image.render(&mut screen, &transform);
        }
        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);
        delay(Duration::from_millis(50).saturating_sub(elapsed));
    }
}
