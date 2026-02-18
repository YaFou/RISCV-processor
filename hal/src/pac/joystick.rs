use super::GPIO;

pub struct Joystick;

impl Joystick {
    const OFFSET: u32 = 16;
    
    pub fn take() -> Option<Joystick> {
        Some(Joystick {}) 
    }

    #[inline(always)]
    pub fn read_raw(&self, n: u32) -> u16 {
        GPIO::read_raw(Joystick::OFFSET + 2 * n)
    }

    #[cfg(feature = "writable-inputs")]
    #[inline(always)]
    pub fn write_raw(&mut self, n: u32, value: u16) {
        GPIO::write_raw(Joystick::OFFSET + 2 * n, value);
    }

    pub fn read(&self, n: u32) -> JoystickState {
        JoystickState::from(self.read_raw(n))
    }

    #[cfg(feature = "writable-inputs")]
    pub fn write(&mut self, n: u32, value: JoystickState) {
        self.write_raw(n, value.state);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoystickButton {
    B = 0,
    Y = 1,
    SELECT = 2,
    START = 3,
    NORTH = 4,
    SOUTH = 5,
    WEST = 6,
    EAST = 7,
    A = 8,
    X = 9,
    LEFT = 10,
    RIGHT = 11,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JoystickState {
    state: u16,
}

impl From<u16> for JoystickState {
    fn from(value: u16) -> Self {
        JoystickState { state: value }
    }
}

impl From<JoystickState> for u16 {
    fn from(value: JoystickState) -> Self {
        value.state
    }
}

impl JoystickState {
    #[inline]
    pub fn get(&self, button: JoystickButton) -> bool {
        self.state & (1 << button as usize) == 0
    }

    #[inline(always)]
    pub fn b(&self) -> bool {
        self.get(JoystickButton::B)
    }

    #[inline(always)]
    pub fn y(&self) -> bool {
        self.get(JoystickButton::Y)
    }

    #[inline(always)]
    pub fn select(&self) -> bool {
        self.get(JoystickButton::SELECT)
    }

    #[inline(always)]
    pub fn start(&self) -> bool {
        self.get(JoystickButton::START)
    }

    #[inline(always)]
    pub fn north(&self) -> bool {
        self.get(JoystickButton::NORTH)
    }

    #[inline(always)]
    pub fn south(&self) -> bool {
        self.get(JoystickButton::SOUTH)
    }

    #[inline(always)]
    pub fn west(&self) -> bool {
        self.get(JoystickButton::WEST)
    }

    #[inline(always)]
    pub fn east(&self) -> bool {
        self.get(JoystickButton::EAST)
    }

    #[inline(always)]
    pub fn a(&self) -> bool {
        self.get(JoystickButton::A)
    }

    #[inline(always)]
    pub fn x(&self) -> bool {
        self.get(JoystickButton::X)
    }

    #[inline(always)]
    pub fn left(&self) -> bool {
        self.get(JoystickButton::LEFT)
    }
    
    #[inline(always)]
    pub fn right(&self) -> bool {
        self.get(JoystickButton::RIGHT)
    }
}
