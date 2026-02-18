use embedded_graphics::{prelude::*, primitives::Rectangle};
use hal::pac::{screen::Color, Screen};
use tinyqoi::Qoi;

use crate::transform::{scale::Scale, Transform};

const ALPHA: Color = Color::GREEN;

pub struct Image<'a> {
    qoi: &'a Qoi<'static>,
    pub anchor: Point,
}

impl<'a> Image<'a> {
    pub fn new<'b: 'a>(qoi: &'b Qoi<'static>) -> Image<'a> {
        Image {
            anchor: qoi.bounding_box().center() + Point::new(1, 1),
            qoi,
        }
    }
    
}

impl Image<'_> {
    pub fn render(&self, screen: &mut Screen, transform: &Transform) {
        for (point, color) in self.qoi.bounding_box().points().zip(self.qoi.pixels()) {
            if color == ALPHA {
                continue;
            }
            screen.write_point(transform.transform(point, self.anchor), color);
        }
    }
    
    pub fn render_scaled(&self, screen: &mut Screen, transform: &Transform, hscale: &Scale, vscale: &Scale) {
        for (point, color) in self.qoi.bounding_box().points().zip(self.qoi.pixels()) {
            if color == ALPHA {
                continue;
            }
            let (x1, x2) = hscale.scale(point.x, self.anchor.x);
            let (y1, y2) = vscale.scale(point.y, self.anchor.y);

            for x in x1..x2 {
                for y in y1..y2 {
                    screen.write_point(transform.transform(Point::new(x, y), self.anchor), color);
                }
            }
        }
    }

    pub fn render_scaled_clipped(&self, screen: &mut Screen, transform: &Transform, hscale: &Scale, vscale: &Scale, aera: &Rectangle) {
        for (point, color) in self.qoi.bounding_box().points().zip(self.qoi.pixels()) {
            if color == ALPHA {
                continue;
            }
            let (x1, x2) = hscale.scale(point.x, self.anchor.x);
            let (y1, y2) = vscale.scale(point.y, self.anchor.y);

            for x in x1..x2 {
                for y in y1..y2 {
                    let point = transform.transform(Point::new(x, y), self.anchor);
                    if aera.contains(point) {
                        screen.write_point(point, color);
                    }
                }
            }
        }
    }
}
