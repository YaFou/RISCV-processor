#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod draw_fast;
mod draw_naive;
mod update_lookup1;
mod update_lookup2h;
mod update_lookup2v;
mod update_naive;
mod util;

use core::time::Duration;

use hal::pac::Display;
use hal::pac::Screen;
use hal::pac::Switches;
use hal::pac::Timer;
use hal::time::delay;

#[derive(Clone, PartialEq, Eq)]
struct State {
    cells: [u128; 160],
}

impl State {
    const GOSPER_GLIDER_GUN: State = State {
        cells: [
            0b000110000,
            0b000110000,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0b001110000,
            0b010001000,
            0b100000100,
            0b100000100,
            0b000100000,
            0b010001000,
            0b001110000,
            0b000100000,
            0,
            0,
            0b000011100,
            0b000011100,
            0b000100010,
            0,
            0b001100011,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0b000001100,
            0b000001100,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
    };

    fn new() -> State {
        State { cells: [0; 160] }
    }
}

#[inline(always)]
pub fn main() -> ! {
    let mut screen = Screen::take().unwrap();
    let mut display = Display::take().unwrap();
    let switches = Switches::take().unwrap();
    let time = Timer::take().unwrap();

    let mut state = State::GOSPER_GLIDER_GUN;
    state.cells[30] += 0x0000ffffffffffff_0000000000000000;
    state.cells[124] += 0x0000800000010000_00007ffffffe0000;
    state.cells[125] += 0x00007ffffffe0000_0000800000010000;
    state.cells[126] += 0x0000800000010000_00007ffffffe0000;
    loop {
        let sw = switches.read();
        let start = time.now();

        if sw.get(9) {
            state.draw_naive(&mut screen);
        } else {
            state.draw_fast(&mut screen);
        }

        if sw.get(0) {
            state.update_naive();
        } else if sw.get(1) {
            state.update_lookup1();
        } else if sw.get(2) {
            state.update_lookup2v();
        } else if sw.get(3) {
            state.update_lookup2h();
        }

        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(20).saturating_sub(elapsed));
    }
}
