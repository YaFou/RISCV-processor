use std::io;

use hal::pac::{screen::SCREEN_WIDTH, GPIO};

use crate::{modelsim::{Change, DisplayMem, Examine, ModelSim}};
#[cfg(feature = "screen")]
use crate::screen::Screen;

pub fn update_gpio(ms: &mut ModelSim) -> io::Result<()> {
    let hex0 = ms.execute(Examine("/DE1_SoC_tb/hex0"))? as u8;
    let hex1 = ms.execute(Examine("/DE1_SoC_tb/hex1"))? as u8;
    let hex2 = ms.execute(Examine("/DE1_SoC_tb/hex2"))? as u8;
    let hex3 = ms.execute(Examine("/DE1_SoC_tb/hex3"))? as u8;
    let hex4 = ms.execute(Examine("/DE1_SoC_tb/hex4"))? as u8;
    let hex5 = ms.execute(Examine("/DE1_SoC_tb/hex5"))? as u8;
    let ledr = ms.execute(Examine("/DE1_SoC_tb/ledr"))? as u16;
    let uptime = ms.execute(Examine("/DE1_SoC_tb/DE1_SoC/uptime"))?;

    GPIO::write_raw(0, hex0);
    GPIO::write_raw(1, hex1);
    GPIO::write_raw(2, hex2);
    GPIO::write_raw(3, hex3);
    GPIO::write_raw(4, hex4);
    GPIO::write_raw(5, hex5);
    GPIO::write_raw(6, ledr);
    GPIO::write_raw(12, uptime);

    Ok(())
}

#[cfg(feature = "screen")]
pub fn update_screen(ms: &mut ModelSim, screen: &mut Screen, lines: &Vec<u32>) -> io::Result<()> {
    for &l in lines {
        ms.execute(DisplayMem("/DE1_SoC_tb/DE1_SoC/framebuffer/red", l << 8, (l << 8) + SCREEN_WIDTH - 1))?;
        screen.red[l as usize] = ms.receive_mem::<{SCREEN_WIDTH as usize}>()?;
        ms.execute(DisplayMem("/DE1_SoC_tb/DE1_SoC/framebuffer/green", l << 8, (l << 8) + SCREEN_WIDTH - 1))?;
        screen.green[l as usize] = ms.receive_mem::<{SCREEN_WIDTH as usize}>()?;
        ms.execute(DisplayMem("/DE1_SoC_tb/DE1_SoC/framebuffer/blue", l << 8, (l << 8) + SCREEN_WIDTH - 1))?;
        screen.blue[l as usize] = ms.receive_mem::<{SCREEN_WIDTH as usize}>()?;
    }

    screen.update();
    Ok(())
}

pub fn update_sim(ms: &mut ModelSim) -> io::Result<()> {
    ms.execute(Change("/DE1_SoC_tb/sw", GPIO::read_raw::<u16>(8).into()))?;
    ms.execute(Change("/DE1_SoC_tb/key", GPIO::read_raw::<u8>(10).into()))?;

    Ok(())
}
