pub struct GPIO;

impl GPIO {
    const OFFSET: u32 = 0x100000;
    
    #[inline]
    pub fn read_raw<T>(address: u32) -> T {
        unsafe {
            core::ptr::read_volatile((GPIO::OFFSET + address) as *mut T)
        }
    }

    #[inline]
    pub fn write_raw<T>(address: u32, value: T) {
        unsafe {
            core::ptr::write_volatile((GPIO::OFFSET + address) as *mut T, value);
        }
    }
}
