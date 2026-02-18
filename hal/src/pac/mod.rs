pub mod buttons;
pub mod display;
pub mod gpio;
pub mod joystick;
pub mod keyboard;
pub mod leds;
#[cfg(feature = "std")]
pub mod mock_gpio;
#[cfg(all(feature = "std", feature = "screen"))]
pub mod mock_screen;
#[cfg(feature = "std")]
pub mod mock_timer;
#[cfg(feature = "screen")]
pub mod screen;
pub mod switches;
pub mod timer;

#[cfg(not(feature = "std"))]
pub use gpio::GPIO;
#[cfg(feature = "std")]
pub use mock_gpio::GPIO;

#[cfg(feature = "stdtimer")]
pub use mock_timer::Timer;
#[cfg(not(feature = "stdtimer"))]
pub use timer::Timer;

#[cfg(all(feature = "std", feature = "screen"))]
pub use mock_screen::Screen;
#[cfg(all(not(feature = "std"), feature = "screen"))]
pub use screen::Screen;

pub use buttons::Buttons;
pub use display::DigitState;
pub use display::Display;
pub use joystick::Joystick;
pub use keyboard::Keyboard;
pub use leds::Leds;
pub use leds::LedsState;
pub use switches::Switches;
pub use switches::SwitchesState;
