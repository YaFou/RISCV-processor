use embedded_graphics::{prelude::Point, primitives::Rectangle};

pub struct Clip {
    rect: Rectangle,
}

impl Clip {
    pub fn new(rect: Rectangle) -> Clip {
        Clip {
            rect,
        }
    }

    #[inline(always)]
    pub fn clip(&self, point: Point) -> bool {
        self.rect.contains(point)
    }
}
