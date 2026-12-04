**const_panic > panic_val**

# Module: panic_val

## Contents

**Structs**

- [`PanicVal`](#panicval) - An opaque enum of the values that this crate knows how to format,

---

## const_panic::panic_val::PanicVal

*Struct*

An opaque enum of the values that this crate knows how to format,
along with some formatting metadata.

This has constructor functions to make a `PanicVal` from:
- `bool`
- Integers
- `&str`
- Arrays/Slices of primitives (with the "non_basic" feature, enabled by default)
- [`ShortString`](crate::fmt::ShortString)
  (with the "non_basic" feature, enabled by default)


**Generic Parameters:**
- 'a

**Methods:**

- `fn from_u64(this: u64, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn with_leftpad(self: Self, fmtarg: FmtArg) -> Self` - Sets the amount of spaces printed before this to `fmtarg.indentation`.
- `fn with_rightpad(self: Self, fmtarg: FmtArg) -> Self` - Sets the amount of spaces printed after this to `fmtarg.indentation`.
- `fn write_str(string: &'a str) -> Self` - Constructs a PanicVal which outputs the contents of `string` verbatim.
- `fn write_short_str(string: ShortString) -> Self` - Constructs a PanicVal from a [`ShortString`], which outputs the string verbatim.
- `fn from_element_separator(separator: &str, is_last_field: IsLast, fmtarg: FmtArg) -> Self` - Constructs a `PanicVal` usable as a separator between fields or elements.
- `fn from_u16(this: u16, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_slice_u8(this: &'s [u8], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_u16(this: &'s [u16], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_u32(this: &'s [u32], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_u64(this: &'s [u64], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_u128(this: &'s [u128], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_usize(this: &'s [usize], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_i8(this: &'s [i8], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_i16(this: &'s [i16], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_i32(this: &'s [i32], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_i64(this: &'s [i64], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_i128(this: &'s [i128], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_isize(this: &'s [isize], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_bool(this: &'s [bool], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_char(this: &'s [char], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_slice_str(this: &'s [&'s str], fmtarg: FmtArg) -> PanicVal<'s>` - Constructs a `PanicVal` from a slice.
- `fn from_short_str(this: ShortString, f: FmtArg) -> PanicVal<'a>` - Constructs a `PanicVal` from a `ShortString`.
- `fn to_panicvals(self: &Self, _: FmtArg) -> [PanicVal<'a>; 1]` - Wraps this `PanicVal` in a single-element array.
- `fn to_panicval(self: &Self, _: FmtArg) -> PanicVal<'a>` - Returns a copy of this `PanicVal`.
- `fn from_bool(this: bool, _f: FmtArg) -> PanicVal<'static>` - Constructs a `PanicVal` from a `bool` .
- `fn from_i128(this: i128, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_i32(this: i32, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_i8(this: i8, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_u128(this: u128, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_u32(this: u32, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_u8(this: u8, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn leftpad(self: &Self) -> u8` - How many spaces are printed before this
- `fn rightpad(self: &Self) -> u8` - How many spaces are printed after this
- `fn from_char(c: char, fmtarg: FmtArg) -> Self` - Constructs a `PanicVal` from a `char`.
- `fn from_str(this: &'a str, f: FmtArg) -> PanicVal<'a>` - Constructs a `PanicVal` from a `&str`
- `fn from_isize(this: isize, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_i64(this: i64, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_i16(this: i16, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.
- `fn from_usize(this: usize, f: FmtArg) -> PanicVal<'static>` - Constructs this `PanicVal` from an integer.

**Traits:** PanicFmt, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



