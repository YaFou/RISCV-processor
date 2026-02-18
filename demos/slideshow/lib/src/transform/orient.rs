use embedded_graphics::prelude::Point;

pub enum Orientation {
    Rotate0,
    Rotate90,
    Rotate180,
    Rotate270,
}

impl Orientation {
    pub(super) fn new(angle: i32) -> Orientation {
        let angle = angle & 0xff;
        if angle < 128 / 4 {
            Orientation::Rotate0
        } else if angle < 3 * 128 / 4 {
            Orientation::Rotate270
        } else if angle < 5 * 128 / 4 {
            Orientation::Rotate180
        } else if angle < 7 * 128 / 4 {
            Orientation::Rotate90
        } else {
            Orientation::Rotate0
        }
    }

    #[inline(always)]
    pub(super) fn angle(&self) -> i32 {
        (match self {
            Orientation::Rotate0 => 0,
            Orientation::Rotate90 => 3,
            Orientation::Rotate180 => 2,
            Orientation::Rotate270 => 1,
        }) * 128 / 2
    }

    #[inline(always)]
    pub fn orient(&self, point: Point, center: Point) -> Point {
        let rel = center - point;

        center + match self {
            Self::Rotate0 => rel,
            Self::Rotate270 => Point::new(rel.y, - rel.x),
            Self::Rotate180 => - rel,
            Self::Rotate90 => Point::new(- rel.y, rel.x),
        }
    }
}
