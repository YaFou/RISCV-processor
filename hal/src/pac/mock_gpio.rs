static mut MEMORY: [u8; 64] = [
    0x7f, 0x7f, 0x7f, 0x7f,
    0x7f, 0x7f, 0x00, 0x00,
    0x00, 0x00, 0x0f, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0xff, 0x0f, 0xff, 0x0f,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00,
];

pub struct GPIO;

impl GPIO {
    pub fn read_raw<T>(address: u32) -> T where T: TryFrom<u128> {
        match mock_read(size_of::<T>(), address as usize).expect("Bad address").try_into() {
            Ok(value) => value,
            Err(_) => panic!("Unable to read"),
        }
    }

    pub fn write_raw<T>(address: u32, value: T) where u128: From<T> {
        assert!(
            mock_write(size_of::<T>(), address as usize, value.into())
        );
    }
}

fn mock_read(size: usize, addr: usize) -> Option<u128> {
    if addr % size.min(4) != 0 {
        return None
    }

    let mut ret = 0;
    for i in 0..size {
        unsafe {
            ret += (MEMORY[addr + i] as u128) << (i * 8);
        }
    }

    Some(ret)
}

fn mock_write(size: usize, addr: usize, value: u128) -> bool {
    if addr % size.min(4) != 0 {
        return false
    }
    
    for i in 0..size {
        unsafe {
            MEMORY[addr + i] = value.to_le_bytes()[i];
        }
    }

    true
}

#[test]
fn test_mock_read_sizes() {
    let _: u8 = GPIO::read_raw(0);
    let _: u16 = GPIO::read_raw(0);
    let _: u32 = GPIO::read_raw(0);
    let _: u64 = GPIO::read_raw(0);
    let _: u128 = GPIO::read_raw(0);
}

#[test]
fn test_mock_write_sizes() {
    GPIO::write_raw(0, 0u8);
    GPIO::write_raw(0, 0u16);
    GPIO::write_raw(0, 0u32);
    GPIO::write_raw(0, 0u64);
    GPIO::write_raw(0, 0u128);
}

#[test]
fn test_mock_write_read() {
    let v = 0x0f125430u32;
    GPIO::write_raw(0, v);
    assert_eq!(GPIO::read_raw::<u32>(0), v);

    let v = 0x126242adu32;
    GPIO::write_raw(4, v);
    assert_eq!(GPIO::read_raw::<u32>(4), v);

    assert_eq!(GPIO::read_raw::<u8>(1), 0x54u8);
    assert_eq!(GPIO::read_raw::<u16>(2), 0x0f12u16);
    assert_eq!(GPIO::read_raw::<u16>(4), 0x42adu16);
    assert_eq!(GPIO::read_raw::<u16>(6), 0x1262u16);
    assert_eq!(GPIO::read_raw::<u64>(0), 0x126242ad_0f125430u64);
    
    let v = 0x126242adu32;
    GPIO::write_raw(0, 0xadu8);
    GPIO::write_raw(1, 0x42u8);
    GPIO::write_raw(2, 0x62u8);
    GPIO::write_raw(3, 0x12u8);
    assert_eq!(GPIO::read_raw::<u32>(0), v);
}

#[test]
fn test_mock_write_valid() {
    assert!(mock_write(1, 0, 0));
    assert!(mock_write(1, 1, 0));
    assert!(mock_write(1, 2, 0));
    assert!(mock_write(1, 3, 0));
    assert!(mock_write(1, 4, 0));
    assert!(mock_write(1, 5, 0));
    assert!(mock_write(1, 6, 0));
    assert!(mock_write(1, 7, 0));

    assert!(mock_write(2, 0, 0));
    assert!(!mock_write(2, 1, 0));
    assert!(mock_write(2, 2, 0));
    assert!(!mock_write(2, 3, 0));
    assert!(mock_write(2, 4, 0));
    assert!(!mock_write(2, 5, 0));
    assert!(mock_write(2, 6, 0));
    assert!(!mock_write(2, 7, 0));
    
    assert!(mock_write(4, 0, 0));
    assert!(!mock_write(4, 1, 0));
    assert!(!mock_write(4, 2, 0));
    assert!(!mock_write(4, 3, 0));
    assert!(mock_write(4, 4, 0));
    assert!(!mock_write(4, 5, 0));
    assert!(!mock_write(4, 6, 0));
    assert!(!mock_write(4, 7, 0));
    
    assert!(mock_write(8, 0, 0));
    assert!(!mock_write(8, 1, 0));
    assert!(!mock_write(8, 2, 0));
    assert!(!mock_write(8, 3, 0));
    assert!(mock_write(8, 4, 0));
    assert!(!mock_write(8, 5, 0));
    assert!(!mock_write(8, 6, 0));
    assert!(!mock_write(8, 7, 0));
    
    assert!(mock_write(16, 0, 0));
    assert!(!mock_write(16, 1, 0));
    assert!(!mock_write(16, 2, 0));
    assert!(!mock_write(16, 3, 0));
    assert!(mock_write(16, 4, 0));
    assert!(!mock_write(16, 5, 0));
    assert!(!mock_write(16, 6, 0));
    assert!(!mock_write(16, 7, 0));
}

#[test]
fn test_mock_read_valid() {
    assert!(mock_read(1, 0).is_some());
    assert!(mock_read(1, 1).is_some());
    assert!(mock_read(1, 2).is_some());
    assert!(mock_read(1, 3).is_some());
    assert!(mock_read(1, 4).is_some());
    assert!(mock_read(1, 5).is_some());
    assert!(mock_read(1, 6).is_some());
    assert!(mock_read(1, 7).is_some());

    assert!(mock_read(2, 0).is_some());
    assert!(!mock_read(2, 1).is_some());
    assert!(mock_read(2, 2).is_some());
    assert!(!mock_read(2, 3).is_some());
    assert!(mock_read(2, 4).is_some());
    assert!(!mock_read(2, 5).is_some());
    assert!(mock_read(2, 6).is_some());
    assert!(!mock_read(2, 7).is_some());
    
    assert!(mock_read(4, 0).is_some());
    assert!(!mock_read(4, 1).is_some());
    assert!(!mock_read(4, 2).is_some());
    assert!(!mock_read(4, 3).is_some());
    assert!(mock_read(4, 4).is_some());
    assert!(!mock_read(4, 5).is_some());
    assert!(!mock_read(4, 6).is_some());
    assert!(!mock_read(4, 7).is_some());
    
    assert!(mock_read(8, 0).is_some());
    assert!(!mock_read(8, 1).is_some());
    assert!(!mock_read(8, 2).is_some());
    assert!(!mock_read(8, 3).is_some());
    assert!(mock_read(8, 4).is_some());
    assert!(!mock_read(8, 5).is_some());
    assert!(!mock_read(8, 6).is_some());
    assert!(!mock_read(8, 7).is_some());
    
    assert!(mock_read(16, 0).is_some());
    assert!(!mock_read(16, 1).is_some());
    assert!(!mock_read(16, 2).is_some());
    assert!(!mock_read(16, 3).is_some());
    assert!(mock_read(16, 4).is_some());
    assert!(!mock_read(16, 5).is_some());
    assert!(!mock_read(16, 6).is_some());
    assert!(!mock_read(16, 7).is_some());
}
