use super::fixed::Fixed;

type SinValue = u8;
const SIN_SIZE: usize = 64;
const SIN_LUT: [SinValue; SIN_SIZE + 1] = {
    let mut sin = [0; SIN_SIZE + 1];

    let mut i = 0;
    while i < SIN_SIZE + 1 {
        let x = Fixed::new(i as i32)
            .wrapping_div(Fixed::new(SIN_SIZE as i32))
            .wrapping_mul(Fixed::PI)
            .wrapping_div(Fixed::new(2));
        let y = x.sin()
            .wrapping_mul(Fixed::new(SinValue::MAX as i32))
            .round()
            .to_i32();
        
        sin[i] = if y < SinValue::MIN as i32 {
            SinValue::MIN
        } else if y > SinValue::MAX as i32 {
            SinValue::MAX
        } else {
            y as SinValue
        };

        i += 1;
    }

    sin
};

pub const fn sin(x: i32) -> i32 {
    if x < 0 {
        return - sin(-x);
    }
    let x = (x as usize) % (4 * SIN_SIZE);
    
    if x >= 3 * SIN_SIZE {
        return - (SIN_LUT[4 * SIN_SIZE - x] as i32);
    }

    if x >= 2 * SIN_SIZE {
        return - (SIN_LUT[x - 2 * SIN_SIZE] as i32);
    }

    if x >= SIN_SIZE {
        return SIN_LUT[2 * SIN_SIZE - x] as i32;
    }

    SIN_LUT[x] as i32
}

pub const fn cos(x: i32) -> i32 {
    sin(x + SIN_SIZE as i32)
}
