//! Mirrors `yoga/style/SmallValueBuffer.h`.
//!
//! A container which allows storing 32 or 64 bit integer values whose handle
//! never changes. Values are first stored in an inline buffer of `N` 32-bit
//! chunks before falling back to a heap-allocated overflow `Vec<u32>`.

#[derive(Debug, Default, Clone)]
pub struct SmallValueBuffer {
    buffer_size: usize,
    count: u16,
    buffer: Vec<u32>,
    wide_elements: Vec<bool>,
    overflow_buffer: Vec<u32>,
    overflow_wide: Vec<bool>,
}

#[derive(Debug)]
pub struct OutOfBounds;

impl SmallValueBuffer {
    pub fn new(buffer_size: usize) -> Self {
        Self {
            buffer_size,
            count: 0,
            buffer: vec![0; buffer_size],
            wide_elements: vec![false; buffer_size],
            overflow_buffer: Vec::new(),
            overflow_wide: Vec::new(),
        }
    }

    pub fn push32(&mut self, value: u32) -> u16 {
        let index = self.count;
        self.count += 1;
        debug_assert!(index < 4096, "SmallValueBuffer can only hold up to 4096 chunks");
        let idx = index as usize;
        if idx < self.buffer_size {
            self.buffer[idx] = value;
        } else {
            self.overflow_buffer.push(value);
            self.overflow_wide.push(false);
        }
        index
    }

    pub fn push64(&mut self, value: u64) -> u16 {
        let lsb = (value & 0xFFFFFFFF) as u32;
        let msb = (value >> 32) as u32;
        let lsb_index = self.push32(lsb);
        let _msb_index = self.push32(msb);
        let lsb_idx = lsb_index as usize;
        if lsb_idx < self.buffer_size {
            self.wide_elements[lsb_idx] = true;
        } else {
            self.overflow_wide[lsb_idx - self.buffer_size] = true;
        }
        lsb_index
    }

    pub fn replace32(&mut self, index: u16, value: u32) -> u16 {
        let idx = index as usize;
        if idx < self.buffer_size {
            self.buffer[idx] = value;
        } else {
            self.overflow_buffer[idx - self.buffer_size] = value;
        }
        index
    }

    pub fn replace64(&mut self, index: u16, value: u64) -> u16 {
        let idx = index as usize;
        let is_wide = if idx < self.wide_elements.len() {
            self.wide_elements[idx]
        } else {
            self.overflow_wide[idx - self.buffer_size]
        };
        if is_wide {
            let lsb = (value & 0xFFFFFFFF) as u32;
            let msb = (value >> 32) as u32;
            self.replace32(index, lsb);
            self.replace32(index + 1, msb);
            index
        } else {
            self.push64(value)
        }
    }

    pub fn get32(&self, index: u16) -> Result<u32, OutOfBounds> {
        let idx = index as usize;
        if idx < self.buffer_size && (idx as u16) < self.count {
            Ok(self.buffer[idx])
        } else if idx >= self.buffer_size {
            let i = idx - self.buffer_size;
            if i < self.overflow_buffer.len() {
                Ok(self.overflow_buffer[i])
            } else {
                Err(OutOfBounds)
            }
        } else {
            Err(OutOfBounds)
        }
    }

    pub fn get64(&self, index: u16) -> Result<u64, OutOfBounds> {
        let lsb = self.get32(index)? as u64;
        let msb = self.get32(index + 1)? as u64;
        Ok((msb << 32) | lsb)
    }
}
