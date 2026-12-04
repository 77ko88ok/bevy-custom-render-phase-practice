**const_panic > wrapper**

# Module: wrapper

## Contents

**Structs**

- [`StdWrapper`](#stdwrapper) - A wrapper type used to define methods for std types.

---

## const_panic::wrapper::StdWrapper

*Struct*

A wrapper type used to define methods for std types.

Std types are coerced to this type through the approach used in the
[`coerce_fmt`] macro.

# Example

Formatting std types with this type's `to_panicvals` methods,
without using macros.

```rust
use const_panic::{ArrayString, FmtArg, StdWrapper};

assert_eq!(
    ArrayString::<99>::from_panicvals(
        &StdWrapper("hello").to_panicvals(FmtArg::DEBUG)
    ).unwrap(),
    r#""hello""#
);

assert_eq!(
    ArrayString::<99>::from_panicvals(
        &StdWrapper(&[3u8, 5, 8]).to_panicvals(FmtArg::ALT_DEBUG)
    ).unwrap(),
    "[\n    3,\n    5,\n    8,\n]"
);

```

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Methods:**

- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `char` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `char` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [bool]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<i16>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[&'s str; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroU32>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `i128` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `i128` to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonNull<T>` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonNull<T>` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `u16` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `u16` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[bool; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i8; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [usize]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroU16>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroU32` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroU32` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn deref_panic_vals(self: Self) -> &'b [PanicVal<'b>]` - Coerces a `&[PanicVal<'_>; N]` into a `&[PanicVal<'_>]`
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<i8>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[usize; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroU8>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `std::sync::atomic::Ordering` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `std::sync::atomic::Ordering` to a `PanicVal`.
- `fn deref_panic_vals(self: Self) -> &'b [PanicVal<'b>]` - Coerces a `&&[PanicVal<'_>]` into a `&[PanicVal<'_>]`
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u128; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [isize]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `i8` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `i8` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, _: FmtArg) -> &'s [PanicVal<'a>; N]` - Gets the `PanicVal`s of this value
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<u128>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[isize; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroI128` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroI128` to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `()` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `()` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroU8` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroU8` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: FmtArg) -> [PanicVal<'static>; 1]` - Converts this `RangeFull` to a single-element `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u64; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i128]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'static>; 2]` - Converts this `RangeToInclusive < usize >` to a single-element `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `isize` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `isize` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<u64>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[i128; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `u32` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `u32` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'static>; 2]` - Converts this `RangeFrom < usize >` to a single-element `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u32; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i64]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroI32` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroI32` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `std::convert::Infallible` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `std::convert::Infallible` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<u32>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[i64; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `i16` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `i16` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u16; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i32]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroIsize>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroUsize` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroUsize` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<u16>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[i32; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroI8` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroI8` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroI128>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u8; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i16]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroI64>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'static>; 1]` - Formats this `bool` into a single-`PanicVal` array
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'static>` - Formats this `bool` into a `PanicVal`
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `u64` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `u64` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<u8>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[i16; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [&'s str; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroI32>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroU64` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroU64` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonNull<T>>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [bool; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i8]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<&'s str>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroI16>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<bool>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[i8; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [usize; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroI8>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `i32` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `i32` to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `*const T` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `*const T` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn deref_panic_vals(self: Self) -> &'b [PanicVal<'b>]` - Coerces a `&&[PanicVal<'_>; N]` into a `&[PanicVal<'_>]`
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u128]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<usize>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroIsize` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroIsize` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroU16` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroU16` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, _: FmtArg) -> &'s [PanicVal<'a>]` - Gets the `PanicVal`s of this value
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[u128; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [isize; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<core::cmp::Ordering>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'a>; 1]` - Formats this `&str` into a single-`PanicVal` array
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'a>` - Formats this `&str` into a `PanicVal`
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u64]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<isize>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `u128` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `u128` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'static>; 3]` - Converts this `RangeInclusive < usize >` to a single-element `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[u64; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i128; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroI64` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroI64` to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `PhantomData<T>` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `PhantomData<T>` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'static>; 2]` - Converts this `RangeTo < usize >` to a single-element `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u32]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<i128>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'static>; 3]` - Converts this `Range < usize >` to a single-element `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `i64` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `i64` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[u32; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i64; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `*mut T` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `*mut T` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `u8` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `u8` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u16]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<i64>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroI16` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroI16` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `std::cmp::Ordering` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `std::cmp::Ordering` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[u16; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i32; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroUsize>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `usize` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: crate::FmtArg) -> PanicVal<'static>` - Converts this `usize` to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [u8]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<i32>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroU128>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `NonZeroU128` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, fmtarg: crate::FmtArg) -> PanicVal<'static>` - Converts this `NonZeroU128` to a `PanicVal`.
- `fn to_panicvals(self: Self, _f: crate::FmtArg) -> [PanicVal<'static>; 1]` - Converts this `PhantomPinned` to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, _f: crate::FmtArg) -> PanicVal<'static>` - Converts this `PhantomPinned` to a `PanicVal`.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the array to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the array to a `PanicVal`.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<[u8; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [i16; N]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'s>; 5]` - Converts this `Option<& 's [&'s str]>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, fmtarg: FmtArg) -> [PanicVal<'static>; 5]` - Converts this `Option<NonZeroU64>` to a `PanicVal` array.
- `fn to_panicvals(self: Self, f: FmtArg) -> [PanicVal<'s>; 1]` - Converts the slice to a single-element `PanicVal` array.
- `fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'s>` - Converts the slice to a `PanicVal`.

**Traits:** Copy, PanicFmt

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



