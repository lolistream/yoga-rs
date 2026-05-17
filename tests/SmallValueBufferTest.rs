//! Ported from `tests/SmallValueBufferTest.cpp` (upstream).

mod common;

use yoga::style::SmallValueBuffer;

const BUFFER_SIZE: usize = 4;

#[test]
fn copy_assignment_with_overflow() {
    let mut buffer1 = SmallValueBuffer::new(BUFFER_SIZE);
    let mut handles = Vec::new();
    for i in 0..(BUFFER_SIZE + 1) {
        handles.push(buffer1.push32(i as u32));
    }

    let buffer2 = buffer1.clone();
    for (i, h) in handles.iter().enumerate().take(BUFFER_SIZE + 1) {
        assert_eq!(buffer2.get32(*h).unwrap(), i as u32);
    }

    let handle = buffer1.push32(42);
    assert_eq!(buffer1.get32(handle).unwrap(), 42);
    assert!(buffer2.get32(handle).is_err());
}

#[test]
fn push_32() {
    let magic: u32 = 88567114;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let handle = buffer.push32(magic);
    assert_eq!(buffer.get32(handle).unwrap(), magic);
}

#[test]
fn push_overflow() {
    let magics: [u32; 5] = [88567114, 351012214, 146122128, 2171092154, 2269016953];
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    for m in magics.iter() {
        let h = buffer.push32(*m);
        assert_eq!(buffer.get32(h).unwrap(), *m);
    }
}

#[test]
fn push_64() {
    let magic: u64 = 118138934255546108;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let handle = buffer.push64(magic);
    assert_eq!(buffer.get64(handle).unwrap(), magic);
}

#[test]
fn push_64_overflow() {
    let magics: [u64; 5] = [
        1401612388342512,
        118712305386210,
        752431801563359011,
        118138934255546108,
        237115443124116111,
    ];
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    for m in magics.iter() {
        let h = buffer.push64(*m);
        assert_eq!(buffer.get64(h).unwrap(), *m);
    }
}

#[test]
fn push_64_after_32() {
    let magic32: u32 = 88567114;
    let magic64: u64 = 118712305386210;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let h32 = buffer.push32(magic32);
    assert_eq!(buffer.get32(h32).unwrap(), magic32);
    let h64 = buffer.push64(magic64);
    assert_eq!(buffer.get64(h64).unwrap(), magic64);
}

#[test]
fn push_32_after_64() {
    let magic32: u32 = 88567114;
    let magic64: u64 = 118712305386210;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let h64 = buffer.push64(magic64);
    assert_eq!(buffer.get64(h64).unwrap(), magic64);
    let h32 = buffer.push32(magic32);
    assert_eq!(buffer.get32(h32).unwrap(), magic32);
}

#[test]
fn replace_32_with_32() {
    let magic1: u32 = 88567114;
    let magic2: u32 = 351012214;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let h = buffer.push32(magic1);
    let h2 = buffer.replace32(h, magic2);
    assert_eq!(buffer.get32(h2).unwrap(), magic2);
}

#[test]
fn replace_32_with_64() {
    let magic32: u32 = 88567114;
    let magic64: u64 = 118712305386210;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let h = buffer.push32(magic32);
    let h64 = buffer.replace64(h, magic64);
    assert_eq!(buffer.get64(h64).unwrap(), magic64);
}

#[test]
fn replace_32_with_64_causes_overflow() {
    let magic1: u32 = 88567114;
    let magic2: u32 = 351012214;
    let magic3: u32 = 146122128;
    let magic4: u32 = 2171092154;
    let magic64: u64 = 118712305386210;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let h1 = buffer.push32(magic1);
    buffer.push32(magic2);
    buffer.push32(magic3);
    buffer.push32(magic4);
    let h64 = buffer.replace64(h1, magic64);
    assert_eq!(buffer.get64(h64).unwrap(), magic64);
}

#[test]
fn replace_64_with_32() {
    let magic32: u32 = 88567114;
    let magic64: u64 = 118712305386210;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let h = buffer.push64(magic64);
    let h32 = buffer.replace32(h, magic32);
    assert_eq!(buffer.get32(h32).unwrap(), magic32);
}

#[test]
fn replace_64_with_64() {
    let magic1: u64 = 1401612388342512;
    let magic2: u64 = 118712305386210;
    let mut buffer = SmallValueBuffer::new(BUFFER_SIZE);
    let h = buffer.push64(magic1);
    let h2 = buffer.replace64(h, magic2);
    assert_eq!(buffer.get64(h2).unwrap(), magic2);
}
