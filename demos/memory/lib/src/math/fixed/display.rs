use std::fmt::Display;

use super::Fixed;

impl Display for Fixed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self >= &Fixed::ZERO {
            write!(
                f,
                "{}.{:04}",
                self.floor().0.wrapping_shr(Fixed::PRECISION),
                (10000 * (*self - self.floor()).0).wrapping_shr(Fixed::PRECISION),
            )
        } else {
            write!(
                f,
                "-{}.{:04}",
                self.abs().floor().0.wrapping_shr(Fixed::PRECISION),
                (10000 * (self.abs() - self.abs().floor()).0).wrapping_shr(Fixed::PRECISION),
            )
        }
    }
}
