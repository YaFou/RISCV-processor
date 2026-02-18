use embedded_graphics::prelude::Point;

pub struct Translation {
    pub vector: Point,
}

impl Translation {
    #[inline(always)]
    pub fn new(vector: Point) -> Translation {
        Translation {
            vector,
        }
    }

    #[inline(always)]
    pub fn translate(&self, point: Point, center: Point) -> Point {
        point + self.vector - center
    }
}
