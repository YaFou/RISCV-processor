use tinyqoi::Qoi;

use crate::render::image::Image;

pub const BACK: &[u8] = include_bytes!("../assets/back-question.qoi");
pub const FRONT: [&[u8]; 24] = [
    include_bytes!("../assets/front-and.qoi"),
    include_bytes!("../assets/front-artichoke0.qoi"),
    include_bytes!("../assets/front-artichoke1.qoi"),
    include_bytes!("../assets/front-asm.qoi"),
    include_bytes!("../assets/front-button.qoi"),
    include_bytes!("../assets/front-display0.qoi"),
    include_bytes!("../assets/front-display1.qoi"),
    include_bytes!("../assets/front-display2.qoi"),
    include_bytes!("../assets/front-display3.qoi"),
    include_bytes!("../assets/front-ferris.qoi"),
    include_bytes!("../assets/front-fpga.qoi"),
    include_bytes!("../assets/front-gamepad.qoi"),
    include_bytes!("../assets/front-hex.qoi"),
    include_bytes!("../assets/front-keyboard.qoi"),
    include_bytes!("../assets/front-not.qoi"),
    include_bytes!("../assets/front-or.qoi"),
    include_bytes!("../assets/front-riscv.qoi"),
    include_bytes!("../assets/front-screen0.qoi"),
    include_bytes!("../assets/front-screen1.qoi"),
    include_bytes!("../assets/front-screen2.qoi"),
    include_bytes!("../assets/front-screen3.qoi"),
    include_bytes!("../assets/front-switch.qoi"),
    include_bytes!("../assets/front-systemverilog.qoi"),
    include_bytes!("../assets/front-xor.qoi"),
];

pub struct ImageManager {
    pub back: Qoi<'static>,
    pub front: [Qoi<'static>; 24],
}

impl ImageManager {
    pub fn new() -> Result<ImageManager, tinyqoi::Error> {
        Ok(ImageManager {
            back: Qoi::new(BACK)?,
            front: [
                Qoi::new(FRONT[0])?,
                Qoi::new(FRONT[1])?,
                Qoi::new(FRONT[2])?,
                Qoi::new(FRONT[3])?,
                Qoi::new(FRONT[4])?,
                Qoi::new(FRONT[5])?,
                Qoi::new(FRONT[6])?,
                Qoi::new(FRONT[7])?,
                Qoi::new(FRONT[8])?,
                Qoi::new(FRONT[9])?,
                Qoi::new(FRONT[10])?,
                Qoi::new(FRONT[11])?,
                Qoi::new(FRONT[12])?,
                Qoi::new(FRONT[13])?,
                Qoi::new(FRONT[14])?,
                Qoi::new(FRONT[15])?,
                Qoi::new(FRONT[16])?,
                Qoi::new(FRONT[17])?,
                Qoi::new(FRONT[18])?,
                Qoi::new(FRONT[19])?,
                Qoi::new(FRONT[20])?,
                Qoi::new(FRONT[21])?,
                Qoi::new(FRONT[22])?,
                Qoi::new(FRONT[23])?,
            ],
        })
    }

    pub fn back(&self) -> Image<'_> {
        Image::new(&self.back)
    }

    pub fn front(&self, i: usize) -> Image<'_> {
        Image::new(&self.front[i])
    }
}
