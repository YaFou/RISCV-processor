use core::ops::{Div, Mul};

use crate::math::fixed::Fixed;

impl Mul<isize> for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn mul(self, rhs: isize) -> Self::Output {
        Fixed(self.0 * rhs as i32)
    }
}

impl Mul<Fixed> for isize {
    type Output = isize;

    #[inline(always)]
    fn mul(self, rhs: Fixed) -> Self::Output {
        Fixed(self as i32 * rhs.0).to_i32() as isize
    }
}

impl Div<isize> for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn div(self, rhs: isize) -> Self::Output {
        Fixed(self.0 / rhs as i32)
    }
}

impl Div<Fixed> for isize {
    type Output = isize;

    #[inline(always)]
    fn div(self, rhs: Fixed) -> Self::Output {
        self / i32::from(rhs) as isize
    }
}
