use std::io;

#[cfg(feature = "dashboard")]
use std::io::Write;

#[cfg(feature = "dashboard")]
use crossterm::{
    cursor,
    event::{KeyboardEnhancementFlags, PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags},
    execute, queue, style,
    terminal::{self, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
#[cfg(feature = "dashboard")]
use display::display_peripherals;
#[cfg(feature = "dashboard")]
use event::Inputs;

#[cfg(feature = "dashboard")]
mod display;
#[cfg(feature = "dashboard")]
mod event;

pub fn start_interface() -> std::thread::JoinHandle<Result<(), io::Error>> {
    std::thread::spawn(main)
}

#[cfg(not(feature = "dashboard"))]
pub fn main() -> io::Result<()> {
    #[cfg(feature = "screen")]
    main_screen();
    Ok(())
}

#[cfg(feature = "dashboard")]
pub fn main() -> io::Result<()> {
    #[cfg(feature = "screen")]
    std::thread::spawn(main_screen);
    let stdout = &mut io::stdout();
    let buttons = hal::pac::Buttons::take().unwrap();
    let switches = hal::pac::Switches::take().unwrap();
    let mut inputs = Inputs::new(switches, buttons);

    execute!(
        stdout,
        EnterAlternateScreen,
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
    )?;

    terminal::enable_raw_mode()?;

    loop {
        queue!(
            stdout,
            style::ResetColor,
            terminal::Clear(ClearType::All),
            cursor::Hide,
        )?;

        if !inputs.update()? {
            break;
        }

        display_peripherals(stdout)?;

        stdout.flush()?;
    }

    execute!(
        stdout,
        style::ResetColor,
        LeaveAlternateScreen,
        PopKeyboardEnhancementFlags
    )?;

    terminal::disable_raw_mode()?;

    if cfg!(feature = "hardexit") {
        std::process::exit(0);
    }

    Ok(())
}

#[cfg(feature = "screen")]
pub fn main_screen() {
    use embedded_graphics_simulator::sdl2::Keycode;
    use embedded_graphics_simulator::{OutputSettingsBuilder, SimulatorEvent, Window};
    use hal::pac::Switches;
    use std::thread;
    use std::time::Duration;

    fn flip(switches: &mut Switches, i: usize) {
        let mut sw = switches.read();
        sw.flip(i);
        switches.write(sw);
    }

    let display = hal::pac::Screen::take().unwrap();
    let output_settings = OutputSettingsBuilder::new().scale(4).build();
    let mut window = Window::new("", &output_settings);

    let mut buttons = hal::pac::Buttons::take().unwrap();
    let mut switches = hal::pac::Switches::take().unwrap();
    let mut _keyboard = hal::pac::Keyboard::take().unwrap();
    let mut keyboard_enable = false;

    'main: loop {
        window.update(&display.screen());

        for e in window.events() {
            if keyboard_enable {
                match e {
                    SimulatorEvent::Quit => break 'main,
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::TAB,
                        ..
                    } => {
                        keyboard_enable = false;
                    }
                    _ => (),
                }
            } else {
                match e {
                    SimulatorEvent::Quit => break 'main,
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::Left,
                        ..
                    } => buttons.write(3, false),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::Down,
                        ..
                    } => buttons.write(2, false),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::Right,
                        ..
                    } => buttons.write(1, false),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::Up,
                        ..
                    } => buttons.write(0, false),
                    SimulatorEvent::KeyDown {
                        keycode: Keycode::Left,
                        ..
                    } => buttons.write(3, true),
                    SimulatorEvent::KeyDown {
                        keycode: Keycode::Down,
                        ..
                    } => buttons.write(2, true),
                    SimulatorEvent::KeyDown {
                        keycode: Keycode::Right,
                        ..
                    } => buttons.write(1, true),
                    SimulatorEvent::KeyDown {
                        keycode: Keycode::Up,
                        ..
                    } => buttons.write(0, true),

                    SimulatorEvent::KeyUp {
                        keycode: Keycode::A,
                        ..
                    } => buttons.write(3, false),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::Z,
                        ..
                    } => buttons.write(2, false),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::E,
                        ..
                    } => buttons.write(1, false),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::R,
                        ..
                    } => buttons.write(0, false),
                    SimulatorEvent::KeyDown {
                        keycode: Keycode::A,
                        ..
                    } => buttons.write(3, true),
                    SimulatorEvent::KeyDown {
                        keycode: Keycode::Z,
                        ..
                    } => buttons.write(2, true),
                    SimulatorEvent::KeyDown {
                        keycode: Keycode::E,
                        ..
                    } => buttons.write(1, true),
                    SimulatorEvent::KeyDown {
                        keycode: Keycode::R,
                        ..
                    } => buttons.write(0, true),

                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_0,
                        ..
                    } => flip(&mut switches, 0),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_1,
                        ..
                    } => flip(&mut switches, 1),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_2,
                        ..
                    } => flip(&mut switches, 2),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_3,
                        ..
                    } => flip(&mut switches, 3),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_4,
                        ..
                    } => flip(&mut switches, 4),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_5,
                        ..
                    } => flip(&mut switches, 5),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_6,
                        ..
                    } => flip(&mut switches, 6),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_7,
                        ..
                    } => flip(&mut switches, 7),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_8,
                        ..
                    } => flip(&mut switches, 8),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::NUM_9,
                        ..
                    } => flip(&mut switches, 9),

                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_0,
                        ..
                    } => flip(&mut switches, 0),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_1,
                        ..
                    } => flip(&mut switches, 1),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_2,
                        ..
                    } => flip(&mut switches, 2),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_3,
                        ..
                    } => flip(&mut switches, 3),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_4,
                        ..
                    } => flip(&mut switches, 4),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_5,
                        ..
                    } => flip(&mut switches, 5),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_6,
                        ..
                    } => flip(&mut switches, 6),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_7,
                        ..
                    } => flip(&mut switches, 7),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_8,
                        ..
                    } => flip(&mut switches, 8),
                    SimulatorEvent::KeyUp {
                        keycode: Keycode::KP_9,
                        ..
                    } => flip(&mut switches, 9),

                    SimulatorEvent::KeyUp {
                        keycode: Keycode::K,
                        ..
                    } => keyboard_enable = true,

                    _ => (),
                }
            }
        }

        thread::sleep(Duration::from_secs_f32(1. / 60.));
    }

    if cfg!(feature = "hardexit") {
        std::process::exit(0);
    }
}
