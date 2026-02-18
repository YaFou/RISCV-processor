use std::{io, time::{Duration, Instant}};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use hal::pac::{Buttons, Switches};

enum Kind {
    Pressed(char),
    Released(char),
    None,
}

pub struct Inputs {
    switches: Switches,
    buttons: Buttons,
    button_delays: [Option<Instant>; 4]
}

impl Inputs {
    pub fn new(switches: Switches, buttons: Buttons) -> Inputs {
        Inputs {
            switches,
            buttons,
            button_delays: [None; 4]
        }
    }

    pub fn update(&mut self) -> io::Result<bool> {
        if event::poll(Duration::from_millis(50))? {
            match read_event()? {
                Kind::Pressed(c) => match c {
                    '0'..='9' => self.flip_switche(c as usize - '0' as usize),
                    'à' => self.flip_switche(0),
                    'ç' => self.flip_switche(1),
                    '_' => self.flip_switche(2),
                    'è' => self.flip_switche(3),
                    '-' => self.flip_switche(4),
                    '(' => self.flip_switche(5),
                    '\'' => self.flip_switche(6),
                    '"' => self.flip_switche(7),
                    'é' => self.flip_switche(8),
                    '&' => self.flip_switche(9),
                    'a' => self.write_button(3, true),
                    'z' => self.write_button(2, true),
                    'e' => self.write_button(1, true),
                    'r' => self.write_button(0, true),
                    'q' => return Ok(false),
                    _ => (),
                },
                Kind::Released(c) => match c {  
                    'a' => self.write_button(3, false),
                    'z' => self.write_button(2, false),
                    'e' => self.write_button(1, false),
                    'r' => self.write_button(0, false),
                    _ => (),
                },
                _ => (),
            }
        }
        self.fade_buttons();
        Ok(true)
    }

    fn flip_switche(&mut self, i: usize) {
        let mut state = self.switches.read();
        state.flip(i);
        self.switches.write(state);
    }

    fn fade_buttons(&mut self) {
        for i in 0..4 {
            if let Some(t) = self.button_delays[i as usize] {
                if t.elapsed() > Duration::from_millis(500) {
                    self.write_button(i, true);
                }
            }
        }
    }
    
    fn write_button(&mut self, i: u8, state: bool) {
        if !state {
            self.button_delays[i as usize] = Some(Instant::now());
            self.buttons.write(i as usize, state);
        } else {
            self.button_delays[i as usize] = None;
            self.buttons.write(i as usize, state);
        }
    }
}

fn read_event() -> io::Result<Kind> {
    if let Ok(Event::Key(KeyEvent {
        code: KeyCode::Char(c),
        kind,
        modifiers: _,
        state: _,
    })) = event::read() {
        match kind {
            KeyEventKind::Press => Ok(Kind::Pressed(c)),
            KeyEventKind::Release => Ok(Kind::Released(c)),
            _ => Ok(Kind::None),
        }
    } else {
        Ok(Kind::None)
    }
}
