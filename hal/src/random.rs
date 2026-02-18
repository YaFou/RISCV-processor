#[cfg(not(feature = "std"))]
use super::pac::Timer;

pub struct Rng {
    #[allow(dead_code)]
    seed: u32
}

impl Rng {
    #[cfg(not(feature = "std"))]
    pub fn new() -> Rng {
        Rng {
            seed: Timer::take().unwrap().read_raw()
        }
    }
    
    #[cfg(feature = "std")]
    pub fn new() -> Rng {
        Rng {
            seed: rand::random()
        }
    }

    #[cfg(not(feature = "std"))]
    pub fn random(&mut self) -> u32 {
        self.seed = self.seed
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);

        self.seed.wrapping_shr(16)
    }
    
    #[cfg(feature = "std")]
    pub fn random(&mut self) -> u32 {
        rand::random()
    }
    
    pub fn shuffle<const N: usize, U: Clone>(&mut self, array: &mut [U; N]) {
        for i in 0..N - 1 {
            let j = self.random() as usize % (N - i);

            (array[i], array[j]) = (array[j].clone(), array[i].clone());
        }
    }
}

impl Default for Rng {
    fn default() -> Self {
        Rng::new()
    }
}
