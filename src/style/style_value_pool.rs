//! Mirrors `yoga/style/StyleValuePool.h` and `yoga/style/StyleValueHandle.h`.

use crate::numeric::FloatOptional;
use crate::style::length::{StyleLength, StyleSizeLength};
use crate::style::small_value_buffer::SmallValueBuffer;

const HANDLE_TYPE_MASK: u16 = 0b0000_0000_0000_0111;
const HANDLE_INDEXED_MASK: u16 = 0b0000_0000_0000_1000;
const HANDLE_VALUE_MASK: u16 = 0b1111_1111_1111_0000;

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum HandleType {
    Undefined = 0,
    Point = 1,
    Percent = 2,
    Number = 3,
    Auto = 4,
    Keyword = 5,
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum HandleKeyword {
    MaxContent = 0,
    FitContent = 1,
    Stretch = 2,
}

#[derive(Debug, Default, Copy, Clone)]
pub struct StyleValueHandle {
    repr: u16,
}

impl StyleValueHandle {
    pub fn of_auto() -> Self {
        let mut h = Self::default();
        h.set_type(HandleType::Auto);
        h
    }

    pub fn is_undefined(self) -> bool {
        self.type_() == HandleType::Undefined
    }

    pub fn is_defined(self) -> bool {
        !self.is_undefined()
    }

    pub fn is_auto(self) -> bool {
        self.type_() == HandleType::Auto
    }

    pub fn is_percent(self) -> bool {
        self.type_() == HandleType::Percent
    }

    pub fn is_point(self) -> bool {
        self.type_() == HandleType::Point
    }

    fn type_(self) -> HandleType {
        match self.repr & HANDLE_TYPE_MASK {
            0 => HandleType::Undefined,
            1 => HandleType::Point,
            2 => HandleType::Percent,
            3 => HandleType::Number,
            4 => HandleType::Auto,
            _ => HandleType::Keyword,
        }
    }

    fn set_type(&mut self, t: HandleType) {
        self.repr = (self.repr & !HANDLE_TYPE_MASK) | (t as u8 as u16);
    }

    fn value(self) -> u16 {
        self.repr >> 4
    }

    fn set_value(&mut self, value: u16) {
        self.repr = (self.repr & !HANDLE_VALUE_MASK) | (value << 4);
    }

    fn is_value_indexed(self) -> bool {
        (self.repr & HANDLE_INDEXED_MASK) != 0
    }

    fn set_value_is_indexed(&mut self) {
        self.repr |= HANDLE_INDEXED_MASK;
    }

    fn is_keyword(self, kw: HandleKeyword) -> bool {
        self.type_() == HandleType::Keyword && self.value() == kw as u8 as u16
    }
}

#[derive(Debug, Clone)]
pub struct StyleValuePool {
    buffer: SmallValueBuffer,
}

impl Default for StyleValuePool {
    fn default() -> Self {
        Self::new()
    }
}

impl StyleValuePool {
    pub fn new() -> Self {
        Self {
            buffer: SmallValueBuffer::new(4),
        }
    }

    pub fn store_length(&mut self, handle: &mut StyleValueHandle, length: StyleLength) {
        if length.is_undefined() {
            handle.set_type(HandleType::Undefined);
        } else if length.is_auto() {
            handle.set_type(HandleType::Auto);
        } else {
            let t = if length.is_points() { HandleType::Point } else { HandleType::Percent };
            self.store_value(handle, length.value().unwrap(), t);
        }
    }

    pub fn store_size(&mut self, handle: &mut StyleValueHandle, sv: StyleSizeLength) {
        if sv.is_undefined() {
            handle.set_type(HandleType::Undefined);
        } else if sv.is_auto() {
            handle.set_type(HandleType::Auto);
        } else if sv.is_max_content() {
            self.store_keyword(handle, HandleKeyword::MaxContent);
        } else if sv.is_stretch() {
            self.store_keyword(handle, HandleKeyword::Stretch);
        } else if sv.is_fit_content() {
            self.store_keyword(handle, HandleKeyword::FitContent);
        } else {
            let t = if sv.is_points() { HandleType::Point } else { HandleType::Percent };
            self.store_value(handle, sv.value().unwrap(), t);
        }
    }

    pub fn store_number(&mut self, handle: &mut StyleValueHandle, number: FloatOptional) {
        if number.is_undefined() {
            handle.set_type(HandleType::Undefined);
        } else {
            self.store_value(handle, number.unwrap(), HandleType::Number);
        }
    }

    pub fn get_length(&self, handle: StyleValueHandle) -> StyleLength {
        if handle.is_undefined() {
            return StyleLength::undefined();
        }
        if handle.is_auto() {
            return StyleLength::of_auto();
        }
        debug_assert!(handle.type_() == HandleType::Point || handle.type_() == HandleType::Percent);
        let v = if handle.is_value_indexed() {
            f32::from_bits(self.buffer.get32(handle.value()).unwrap())
        } else {
            unpack_inline_integer(handle.value())
        };
        if handle.type_() == HandleType::Point {
            StyleLength::points(v)
        } else {
            StyleLength::percent(v)
        }
    }

    pub fn get_size(&self, handle: StyleValueHandle) -> StyleSizeLength {
        if handle.is_undefined() {
            return StyleSizeLength::undefined();
        }
        if handle.is_auto() {
            return StyleSizeLength::of_auto();
        }
        if handle.is_keyword(HandleKeyword::MaxContent) {
            return StyleSizeLength::of_max_content();
        }
        if handle.is_keyword(HandleKeyword::FitContent) {
            return StyleSizeLength::of_fit_content();
        }
        if handle.is_keyword(HandleKeyword::Stretch) {
            return StyleSizeLength::of_stretch();
        }
        let v = if handle.is_value_indexed() {
            f32::from_bits(self.buffer.get32(handle.value()).unwrap())
        } else {
            unpack_inline_integer(handle.value())
        };
        if handle.type_() == HandleType::Point {
            StyleSizeLength::points(v)
        } else {
            StyleSizeLength::percent(v)
        }
    }

    pub fn get_number(&self, handle: StyleValueHandle) -> FloatOptional {
        if handle.is_undefined() {
            return FloatOptional::undefined();
        }
        debug_assert!(handle.type_() == HandleType::Number);
        let v = if handle.is_value_indexed() {
            f32::from_bits(self.buffer.get32(handle.value()).unwrap())
        } else {
            unpack_inline_integer(handle.value())
        };
        FloatOptional::new(v)
    }

    fn store_value(&mut self, handle: &mut StyleValueHandle, value: f32, t: HandleType) {
        handle.set_type(t);
        if handle.is_value_indexed() {
            let new_index = self.buffer.replace32(handle.value(), value.to_bits());
            handle.set_value(new_index);
        } else if is_integer_packable(value) {
            handle.set_value(pack_inline_integer(value));
        } else {
            let new_index = self.buffer.push32(value.to_bits());
            handle.set_value(new_index);
            handle.set_value_is_indexed();
        }
    }

    fn store_keyword(&mut self, handle: &mut StyleValueHandle, kw: HandleKeyword) {
        handle.set_type(HandleType::Keyword);
        if handle.is_value_indexed() {
            let new_index = self.buffer.replace32(handle.value(), kw as u8 as u32);
            handle.set_value(new_index);
        } else {
            handle.set_value(kw as u8 as u16);
        }
    }
}

const MAX_INLINE_ABS_VALUE: i32 = (1 << 11) - 1;

fn is_integer_packable(f: f32) -> bool {
    let i = f as i32;
    (i as f32) == f && (-MAX_INLINE_ABS_VALUE..=MAX_INLINE_ABS_VALUE).contains(&i)
}

fn pack_inline_integer(value: f32) -> u16 {
    let is_negative = if value < 0.0 { 1u16 } else { 0u16 };
    let mag = ((value as i32) * if is_negative != 0 { -1 } else { 1 }) as u16;
    (is_negative << 11) | mag
}

fn unpack_inline_integer(value: u16) -> f32 {
    const SIGN_MASK: u16 = 0b0000_1000_0000_0000;
    const MAG_MASK: u16 = 0b0000_0111_1111_1111;
    let is_negative = (value & SIGN_MASK) != 0;
    let mag = (value & MAG_MASK) as f32;
    if is_negative { -mag } else { mag }
}
