use hal::pac::{joystick::{JoystickButton, JoystickState}, Buttons, Joystick};

type EventState = u16;

pub fn anything_pressed(js: &Joystick, btns: &Buttons) -> bool {
    js.read_raw(0) != 0xfff
    || js.read_raw(1) != 0xfff
    || btns.read(0)
    || btns.read(1)
    || btns.read(2)
    || btns.read(3)
}

fn eventstate(js: &Joystick, btns: &Buttons, n: u32) -> EventState {
    !js.read_raw(n)
    | ((btns.read(0) as u16) << (JoystickButton::NORTH as usize))
    | ((btns.read(1) as u16) << (JoystickButton::EAST as usize))
    | ((btns.read(2) as u16) << (JoystickButton::SOUTH as usize))
    | ((btns.read(3) as u16) << (JoystickButton::A as usize))
}

pub struct EventManager {
    prev: [EventState; 2],
}

impl EventManager {
    pub fn new() -> EventManager {
        EventManager {
            prev: [0; 2]
        }
    }

    pub fn just_pressed(&mut self, n: usize, js: &Joystick, btns: &Buttons) -> JoystickState {
        let next = [
            eventstate(js, btns, 0),
            eventstate(js, btns, 1),
        ];

        let state = next[n] & (self.prev[n] ^ next[n]);

        self.prev[n] = next[n];

        (!state).into()
    }
}

impl Default for EventManager {
    fn default() -> Self {
        EventManager::new()
    }
}
