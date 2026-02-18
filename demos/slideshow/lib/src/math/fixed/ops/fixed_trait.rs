use core::ops::{Add, Div, Mul, Neg, Rem, Sub};
use core::ops::{AddAssign, DivAssign, MulAssign, SubAssign};

use crate::math::fixed::Fixed;

impl Add for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn add(self, rhs: Self) -> Self::Output {
        self.wrapping_add(rhs)
    }
}

impl Neg for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn neg(self) -> Self::Output {
        self.wrapping_neg()
    }
}

impl Sub for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output {
        self.wrapping_sub(rhs)
    }
}

impl Mul for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn mul(self, rhs: Self) -> Self::Output {
        self.wrapping_mul(rhs)
    }
}

impl Div for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn div(self, rhs: Self) -> Self::Output {
        self.wrapping_div(rhs)
    }
}

impl Rem for Fixed {
    type Output = Fixed;

    #[inline(always)]
    fn rem(self, rhs: Self) -> Self::Output {
        self.wrapping_rem(rhs)
    }
}

impl AddAssign for Fixed {
    #[inline(always)]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Fixed {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl MulAssign for Fixed {
    #[inline(always)]
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl DivAssign for Fixed {
    #[inline(always)]
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

#[cfg(feature = "std")]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul() {
        assert_eq!(Fixed::new(1) * Fixed::new(2), Fixed::new(2));
        assert_eq!(Fixed::new(60) * Fixed::new(3), Fixed::new(180));
        assert_eq!(Fixed::new(1 << 6) * Fixed::new(10), Fixed::new(10 << 6));
        assert_eq!(Fixed(1 << Fixed::PRECISION - 1) * Fixed(1 << Fixed::PRECISION + 1), Fixed::new(1));
        assert_eq!(Fixed(1 << Fixed::PRECISION - 5) * Fixed(1 << Fixed::PRECISION + 5), Fixed::new(1));
    }
}
