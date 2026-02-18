use core::ops::{Div, Mul};

use crate::math::fixed::Fixed;

impl Mul<i32> for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn mul(self, rhs: i32) -> Self::Output {
        Fixed(self.0 * rhs)
    }
}

impl Mul<Fixed> for i32 {
    type Output = Fixed;

    #[inline(always)]
    fn mul(self, rhs: Fixed) -> Self::Output {
        Fixed(self * rhs.0)
    }
}

impl Div<i32> for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn div(self, rhs: i32) -> Self::Output {
        Fixed(self.0 / rhs)
    }
}
