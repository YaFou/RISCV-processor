#![no_std]

#[cfg(feature = "std")]
extern crate std;

use core::time::Duration;

use hal::time::delay;
use hal::random::Rng;
use hal::pac::Buttons;
use hal::pac::Display;
use hal::pac::DigitState;
use hal::pac::Leds;
use hal::pac::LedsState;
use hal::pac::Switches;
use hal::pac::SwitchesState;

#[inline(always)]
pub fn main() -> ! {
    let buttons = hal::pac::Buttons::take().unwrap();
    let mut display = hal::pac::Display::take().unwrap();
    let mut leds = hal::pac::Leds::take().unwrap();
    let switches = hal::pac::Switches::take().unwrap();
    display.display_string("/ruSt/");
    loop {
        start_screen(&buttons, &mut display, &mut leds);
        let mut game = Game::new();
        game.gameloop(&mut display, &mut leds, &switches);
    }
}

fn flash_leds(leds: &mut Leds) {
    let mut state = LedsState::new();
    leds.write(state);
    delay(Duration::from_millis(200));
    state.inverse();
    leds.write(state);
    delay(Duration::from_millis(200));
    state.clear();
    leds.write(state);
    delay(Duration::from_millis(200));
}

pub fn start_screen(buttons: &Buttons, display: &mut Display, leds: &mut Leds) {
    let mut state = LedsState::from(0x001f);
    
    while buttons.read(3) {
        leds.write(state);
        state.rotate_left(1);
        delay(Duration::from_millis(100));
    }

    display.display_string("------");
    
    while !buttons.read(3) {
        leds.write(state);
        state.rotate_right(1);
        delay(Duration::from_millis(100));
    }
    
    display.display_string("      ");
}

pub struct Game {
    rng: Rng,
    score: usize,
    sequence: [u8; 64],
}

impl Game {
    pub fn new() -> Game {
        Game {
            rng: Rng::new(),
            score: 0,
            sequence: [0; 64],
        }
    }

    pub fn gameloop(&mut self, display: &mut Display, leds: &mut Leds, switches: &Switches) {
        loop {
            self.wait_reset(display, leds, switches);
            self.increment_sequence(display);
            self.show_sequence(leds);
            if !self.listen_sequence(leds, switches) {
                break;
            }
        }
    }

    fn wait_reset(&self, display: &mut Display, leds: &mut Leds, switches: &Switches) {
        display.display_string("RESEt");
        let up: DigitState = DigitState::from(0b0111_1110u8);
        let mut state = switches.read();
        while state != SwitchesState::ALL_OFF {
            leds.write(state.into());
            display.write(0, up);

            delay(Duration::from_millis(100));
            
            state.clear();
            display.write(0, DigitState::MINUS);
            
            delay(Duration::from_millis(100));
            
            leds.write(state.into());
            display.write(0, DigitState::UNDERSCORE);

            delay(Duration::from_millis(200));
            state = switches.read();
        }
    }

    fn increment_sequence(&mut self, display: &mut Display) {
        self.sequence[self.score] = (self.rng.random() % 10) as u8;
        self.score += 1;
        display.display_number(self.score as isize);
    }

    fn show_sequence(&self, leds: &mut Leds) {
        let mut state = LedsState::new();
        
        leds.write(state);
        delay(Duration::from_millis(300));
        for i in 0..self.score {
            state.flip(self.sequence[i] as usize);
            leds.write(state);
            delay(Duration::from_millis(700));
        }

        flash_leds(leds);
    }

    fn listen_sequence(&self, leds: &mut Leds, switches: &Switches) -> bool {
        let mut state = SwitchesState::new();

        for i in 0..self.score {
            state.flip(self.sequence[i] as usize);
            if !self.listen_one(switches, &state) {
                for _ in 0..6 {
                    leds.write(state.into());
                    state.flip(self.sequence[i] as usize);
                    delay(Duration::from_millis(150));
                }
                return false;
            }
            leds.write(state.into());
        }
        
        flash_leds(leds);

        true
    }

    fn listen_one(&self, switches: &Switches, expected: &SwitchesState) -> bool {
        let initial = switches.read();
        let mut state = initial;
        while state == initial {
            state = switches.read();
            delay(Duration::from_millis(50)); // for debounce purposes
        }

        &state == expected
    }
}
