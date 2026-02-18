use embedded_graphics::{prelude::*, primitives::Rectangle};
use hal::pac::{screen::Color, Screen};
use tinyqoi::Qoi;

use crate::transform::{scale::Scale, Transform};

const ALPHA: Color = Color::GREEN;

pub struct MultiImage<'a, const N: usize> {
    qoi: &'a Qoi<'static>,
    pub anchor: Point,
    transforms: &'a [Transform; N],
}

impl<'a, const N: usize> MultiImage<'a, N> {
    pub fn new<'b: 'a, 'c: 'a>(qoi: &'b Qoi<'static>, transforms: &'c [Transform; N]) -> MultiImage<'a, N> {
        MultiImage {
            anchor: qoi.bounding_box().center(),
            qoi,
            transforms,
        }
    }
    
}

impl<const N: usize> MultiImage<'_, N> {
    pub fn render(&self, screen: &mut Screen, transform: &Transform) {
        for (point, color) in self.qoi.bounding_box().points().zip(self.qoi.pixels()) {
            if color == ALPHA {
                continue;
            }
            let point = transform.transform(point, self.anchor);
            for t in self.transforms {
                screen.write_point(t.transform(point, Point::zero()), color);
            }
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
                    let point = transform.transform(Point::new(x, y), self.anchor);
                    for t in self.transforms {
                        screen.write_point(t.transform(point, Point::zero()), color);
                    }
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
                    for t in self.transforms {
                        if aera.contains(point) {
                            screen.write_point(t.transform(point, Point::zero()), color);
                        }
                    }
                }
            }
        }
    }
}
