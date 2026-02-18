use core::ops::{Div, Mul};

use embedded_graphics::prelude::Point;

use crate::math::fixed::Fixed;

impl Mul<Fixed> for Point {
    type Output = Point;

    fn mul(self, rhs: Fixed) -> Self::Output {
        self * rhs.0
    }
}

impl Div<Fixed> for Point {
    type Output = Point;

    fn div(self, rhs: Fixed) -> Self::Output {
        self / rhs.0
    }
}
