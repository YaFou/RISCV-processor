use crate::math::fixed::Fixed;

impl Fixed {
    #[inline(always)]
    pub const fn wrapping_add(&self, rhs: Fixed) -> Fixed {
        Fixed(self.0.wrapping_add(rhs.0))
    }

    #[inline(always)]
    pub const fn wrapping_neg(&self) -> Fixed {
        Fixed(self.0.wrapping_neg())
    }

    #[inline(always)]
    pub const fn wrapping_sub(&self, rhs: Fixed) -> Fixed {
        Fixed(self.0.wrapping_sub(rhs.0))
    }

    #[inline(always)]
    pub const fn wrapping_mul(&self, rhs: Fixed) -> Fixed {
        Fixed(((self.0 as i64 * rhs.0 as i64).wrapping_shr(Fixed::PRECISION) & 0xffffffff) as i32)
    }

    #[inline(always)]
    pub const fn wrapping_div(&self, rhs: Fixed) -> Fixed {
        Fixed(((self.0 as i64).wrapping_shl(Fixed::PRECISION).wrapping_div(rhs.0 as i64) & 0xffffffff) as i32)
    }

    #[inline(always)]
    pub const fn wrapping_rem(&self, rhs: Fixed) -> Fixed {
        Fixed(self.0.wrapping_rem(rhs.0))
    }

    #[inline(always)]
    pub const fn wrapping_div_euclid(&self, rhs: Fixed) -> Fixed {
        Fixed(self.0.wrapping_div_euclid(rhs.0))
    }

    #[inline(always)]
    pub const fn wrapping_rem_euclid(&self, rhs: Fixed) -> Fixed {
        Fixed(self.0.wrapping_rem_euclid(rhs.0))
    }
}

#[cfg(feature = "std")]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul() {
        assert_eq!(Fixed::new(1).wrapping_mul(Fixed::new(2)), Fixed::new(2));
        assert_eq!(Fixed::new(60).wrapping_mul(Fixed::new(3)), Fixed::new(180));
        assert_eq!(Fixed(1 << Fixed::PRECISION - 1).wrapping_mul(Fixed(1 << Fixed::PRECISION + 1)), Fixed::new(1));
        assert_eq!(Fixed(1 << Fixed::PRECISION - 5).wrapping_mul(Fixed(1 << Fixed::PRECISION + 5)), Fixed::new(1));
    }
    
    #[test]
    fn div() {
        assert_eq!(Fixed::new(2).wrapping_div(Fixed::new(1)), Fixed::new(2));
        assert_eq!(Fixed::new(2).wrapping_div(Fixed::new(-1)), Fixed::new(-2));
        assert_eq!(Fixed::new(60).wrapping_div(Fixed::new(3)), Fixed::new(20));
        assert_eq!(Fixed::new(-60).wrapping_div(Fixed::new(3)), Fixed::new(-20));
    }
}
