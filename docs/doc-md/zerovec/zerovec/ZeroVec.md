**zerovec > zerovec > ZeroVec**

# Module: zerovec::ZeroVec

## Contents

**Functions**

- [`alloc_from_slice`](#alloc_from_slice) - Creates a `ZeroVec<T>` from a `&[T]` by allocating memory.
- [`as_maybe_borrowed`](#as_maybe_borrowed) - If this is a borrowed [`ZeroVec`], return it as a slice that covers
- [`as_slice`](#as_slice) - Returns this [`ZeroVec`] as a [`ZeroSlice`].
- [`cast`](#cast) - Casts a `ZeroVec<T>` to a compatible `ZeroVec<P>`.
- [`for_each_mut`](#for_each_mut) - Mutates each element according to a given function, meant to be
- [`to_mut_slice`](#to_mut_slice) - Allows the [`ZeroVec`] to be mutated by converting it to an owned variant (if necessary)
- [`try_from_slice`](#try_from_slice) - Attempts to create a `ZeroVec<'a, T>` from a `&'a [T]` by borrowing the argument.
- [`try_into_converted`](#try_into_converted) - Converts a `ZeroVec<T>` into a `ZeroVec<P>`, retaining the current ownership model.
- [`with_mut`](#with_mut) - Allows the [`ZeroVec`] to be mutated by converting it to an owned variant, and producing

---

## zerovec::zerovec::ZeroVec::alloc_from_slice

*Function*

Creates a `ZeroVec<T>` from a `&[T]` by allocating memory.

This function results in an `Owned` instance of `ZeroVec<T>`.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```
use zerovec::ZeroVec;

// The little-endian bytes correspond to the numbers on the following line.
let bytes: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x01];
let nums: &[u16] = &[211, 281, 421, 461];

let zerovec = ZeroVec::alloc_from_slice(nums);

assert!(zerovec.is_owned());
assert_eq!(bytes, zerovec.as_bytes());
```

```rust
fn alloc_from_slice(other: &[T]) -> Self
```



## zerovec::zerovec::ZeroVec::as_maybe_borrowed

*Function*

If this is a borrowed [`ZeroVec`], return it as a slice that covers
its lifetime parameter.

To infallibly get a [`ZeroSlice`] with a shorter lifetime, use
[`ZeroVec::as_slice`].

```rust
fn as_maybe_borrowed(self: &Self) -> Option<&'a ZeroSlice<T>>
```



## zerovec::zerovec::ZeroVec::as_slice

*Function*

Returns this [`ZeroVec`] as a [`ZeroSlice`].

To get a reference with a longer lifetime from a borrowed [`ZeroVec`],
use [`ZeroVec::as_maybe_borrowed`].

```rust
fn as_slice(self: &Self) -> &ZeroSlice<T>
```



## zerovec::zerovec::ZeroVec::cast

*Function*

Casts a `ZeroVec<T>` to a compatible `ZeroVec<P>`.

`T` and `P` are compatible if they have the same `ULE` representation.

If the `ULE`s of `T` and `P` are different types but have the same size,
use [`Self::try_into_converted()`].

✨ *Enabled with the `alloc` Cargo feature.*

# Examples

```
use zerovec::ZeroVec;

let bytes: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x80];

let zerovec_u16: ZeroVec<u16> =
    ZeroVec::parse_bytes(bytes).expect("infallible");
assert_eq!(zerovec_u16.get(3), Some(32973));

let zerovec_i16: ZeroVec<i16> = zerovec_u16.cast();
assert_eq!(zerovec_i16.get(3), Some(-32563));
```

```rust
fn cast<P>(self: Self) -> ZeroVec<'a, P>
```



## zerovec::zerovec::ZeroVec::for_each_mut

*Function*

Mutates each element according to a given function, meant to be
a more convenient version of calling `.iter_mut()` with
[`ZeroVec::with_mut()`] which serves fewer use cases.

This will convert the [`ZeroVec`] into an owned [`ZeroVec`] if not already the case.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```
use zerovec::ZeroVec;

let bytes: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x01];
let mut zerovec: ZeroVec<u16> =
    ZeroVec::parse_bytes(bytes).expect("infallible");

zerovec.for_each_mut(|item| *item += 1);

assert_eq!(zerovec.to_vec(), &[212, 282, 422, 462]);
assert!(zerovec.is_owned());
```

```rust
fn for_each_mut<impl FnMut(&mut T)>(self: & mut Self, f: impl Trait)
```



## zerovec::zerovec::ZeroVec::to_mut_slice

*Function*

Allows the [`ZeroVec`] to be mutated by converting it to an owned variant (if necessary)
and returning a slice to its backing buffer. [`Self::with_mut()`] allows for mutation
of the vector itself.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```rust
# use crate::zerovec::ule::AsULE;
use zerovec::ZeroVec;

let bytes: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x01];
let mut zerovec: ZeroVec<u16> =
    ZeroVec::parse_bytes(bytes).expect("infallible");
assert!(!zerovec.is_owned());

zerovec.to_mut_slice()[1] = 5u16.to_unaligned();
assert!(zerovec.is_owned());
```

```rust
fn to_mut_slice(self: & mut Self) -> & mut [<T as >::ULE]
```



## zerovec::zerovec::ZeroVec::try_from_slice

*Function*

Attempts to create a `ZeroVec<'a, T>` from a `&'a [T]` by borrowing the argument.

If this is not possible, such as on a big-endian platform, `None` is returned.

# Example

```
use zerovec::ZeroVec;

// The little-endian bytes correspond to the numbers on the following line.
let bytes: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x01];
let nums: &[u16] = &[211, 281, 421, 461];

if let Some(zerovec) = ZeroVec::try_from_slice(nums) {
    assert!(!zerovec.is_owned());
    assert_eq!(bytes, zerovec.as_bytes());
}
```

```rust
fn try_from_slice(slice: &'a [T]) -> Option<Self>
```



## zerovec::zerovec::ZeroVec::try_into_converted

*Function*

Converts a `ZeroVec<T>` into a `ZeroVec<P>`, retaining the current ownership model.

If `T` and `P` have the exact same `ULE`, use [`Self::cast()`].

✨ *Enabled with the `alloc` Cargo feature.*

# Panics

Panics if `T::ULE` and `P::ULE` are not the same size.

# Examples

Convert a borrowed [`ZeroVec`]:

```
use zerovec::ZeroVec;

let bytes: &[u8] = &[0x7F, 0xF3, 0x01, 0x49, 0xF6, 0x01];
let zv_char: ZeroVec<char> =
    ZeroVec::parse_bytes(bytes).expect("valid code points");
let zv_u8_3: ZeroVec<[u8; 3]> =
    zv_char.try_into_converted().expect("infallible conversion");

assert!(!zv_u8_3.is_owned());
assert_eq!(zv_u8_3.get(0), Some([0x7F, 0xF3, 0x01]));
```

Convert an owned [`ZeroVec`]:

```
use zerovec::ZeroVec;

let chars: &[char] = &['🍿', '🙉'];
let zv_char = ZeroVec::alloc_from_slice(chars);
let zv_u8_3: ZeroVec<[u8; 3]> =
    zv_char.try_into_converted().expect("length is divisible");

assert!(zv_u8_3.is_owned());
assert_eq!(zv_u8_3.get(0), Some([0x7F, 0xF3, 0x01]));
```

If the types are not the same size, we refuse to convert:

```should_panic
use zerovec::ZeroVec;

let bytes: &[u8] = &[0x7F, 0xF3, 0x01, 0x49, 0xF6, 0x01];
let zv_char: ZeroVec<char> =
    ZeroVec::parse_bytes(bytes).expect("valid code points");

// Panics! size_of::<char::ULE> != size_of::<u16::ULE>
zv_char.try_into_converted::<u16>();
```

Instead, convert to bytes and then parse:

```
use zerovec::ZeroVec;

let bytes: &[u8] = &[0x7F, 0xF3, 0x01, 0x49, 0xF6, 0x01];
let zv_char: ZeroVec<char> =
    ZeroVec::parse_bytes(bytes).expect("valid code points");
let zv_u16: ZeroVec<u16> =
    zv_char.into_bytes().try_into_parsed().expect("infallible");

assert!(!zv_u16.is_owned());
assert_eq!(zv_u16.get(0), Some(0xF37F));
```

```rust
fn try_into_converted<P>(self: Self) -> Result<ZeroVec<'a, P>, UleError>
```



## zerovec::zerovec::ZeroVec::with_mut

*Function*

Allows the [`ZeroVec`] to be mutated by converting it to an owned variant, and producing
a mutable vector of ULEs. If you only need a mutable slice, consider using [`Self::to_mut_slice()`]
instead.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```rust
# use crate::zerovec::ule::AsULE;
use zerovec::ZeroVec;

let bytes: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x01];
let mut zerovec: ZeroVec<u16> =
    ZeroVec::parse_bytes(bytes).expect("infallible");
assert!(!zerovec.is_owned());

zerovec.with_mut(|v| v.push(12_u16.to_unaligned()));
assert!(zerovec.is_owned());
```

```rust
fn with_mut<R, impl FnOnce(&mut Vec<T::ULE>) -> R>(self: & mut Self, f: impl Trait) -> R
```



