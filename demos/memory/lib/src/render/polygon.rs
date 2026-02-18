use embedded_graphics::{prelude::*, primitives::Line};
use hal::pac::{screen::Color, Screen};

use crate::transform::Transform;

pub struct Polygon<const N: usize> {
    points: [Point; N],
    color: Color,
    pub anchor: Point,
}

impl<const N: usize> Polygon<N> {
    pub fn new(points: [Point; N], color: Color, anchor: Point) -> Polygon<N> {
        Polygon {
            points,
            color,
            anchor,
        }
    }
    
}

impl<const N: usize> Polygon<N> {
    pub fn render(&self, screen: &mut Screen, transform: Transform) {
        if N < 2 {
            return;
        }

        let mut start;
        let mut end = transform.transform(self.points[0], self.anchor);
        for i in 1..N {
            start = end;
            end = transform.transform(self.points[i], self.anchor);
            for point in Line::new(start, end).points() {
                screen.write_point(point, self.color);
            }
        }
    }
}
