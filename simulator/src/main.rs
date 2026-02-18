use std::{env::args, io, thread::sleep, time::{Duration, Instant}};

use emulator::start_interface;
use hal::pac::screen::SCREEN_HEIGHT;
use modelsim::ModelSim;
#[cfg(feature = "screen")]
use screen::Screen;
use update::{update_gpio, update_sim};
#[cfg(feature = "screen")]
use update::update_screen;

mod modelsim;
#[cfg(feature = "screen")]
mod screen;
mod update;

fn main() -> io::Result<()> {
    let mut modelsim = ModelSim::new()?;
    modelsim.init()?;
    let join_handle = start_interface();

    let refreshes_per_second: usize = args().nth(2).unwrap_or("".to_string()).parse().unwrap_or(20);
    let instructions_per_second: usize = args().nth(1).unwrap_or("".to_string()).parse().unwrap_or(1000);
    let instructions_per_refresh: usize = instructions_per_second / refreshes_per_second;
    let ns_per_instruction: usize = 100;
    let refresh_duration: Duration = Duration::from_millis(1000 / refreshes_per_second as u64);

    // let frames_per_second = 1;
    // let lines_per_second = frames_per_second * SCREEN_HEIGHT;
    // let lines_per_refresh = (lines_per_second / refreshes_per_second as u32).min(SCREEN_HEIGHT).max(1);
    let lines_per_refresh = 120;

    let mut lines: Vec<u32> = (0..lines_per_refresh).collect();
    #[cfg(feature = "screen")]
    let mut screen = Screen::new();

    loop {
        let start = Instant::now();
        update_gpio(&mut modelsim)?;
        #[cfg(feature = "screen")]
        update_screen(&mut modelsim, &mut screen, &lines)?;
        update_sim(&mut modelsim)?;
        modelsim.step(instructions_per_refresh * ns_per_instruction)?;

        for l in &mut lines {
            *l = (*l + lines_per_refresh) % SCREEN_HEIGHT;
        }

        if join_handle.is_finished() {
            return join_handle.join().unwrap();
        }
        let elapsed = start.elapsed();
        if elapsed < refresh_duration {
            sleep(refresh_duration - elapsed);
        }
    }
}
