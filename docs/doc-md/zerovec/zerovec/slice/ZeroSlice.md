**zerovec > zerovec > slice > ZeroSlice**

# Module: zerovec::slice::ZeroSlice

## Contents

**Functions**

- [`as_bytes`](#as_bytes) - Returns this slice as its underlying `&[u8]` byte buffer representation.
- [`cast`](#cast) - Casts a `ZeroSlice<T>` to a compatible `ZeroSlice<P>`.
- [`from_ule_slice`](#from_ule_slice) - Construct a `&ZeroSlice<T>` from a slice of ULEs.
- [`get`](#get) - Gets the element at the specified index. Returns `None` if out of range.
- [`parse_bytes`](#parse_bytes) - Attempt to construct a `&ZeroSlice<T>` from a byte slice, returning an error
- [`try_as_converted`](#try_as_converted) - Converts a `&ZeroSlice<T>` into a `&ZeroSlice<P>`.

---

## zerovec::zerovec::slice::ZeroSlice::as_bytes

*Function*

Returns this slice as its underlying `&[u8]` byte buffer representation.

Useful for serialization.

# Example

```
use zerovec::ZeroVec;

// The little-endian bytes correspond to the numbers on the following line.
let bytes: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x80];
let nums: &[u16] = &[211, 281, 421, 32973];

let zerovec = ZeroVec::alloc_from_slice(nums);

assert_eq!(bytes, zerovec.as_bytes());
```

```rust
fn as_bytes(self: &Self) -> &[u8]
```



## zerovec::zerovec::slice::ZeroSlice::cast

*Function*

Casts a `ZeroSlice<T>` to a compatible `ZeroSlice<P>`.

`T` and `P` are compatible if they have the same `ULE` representation.

If the `ULE`s of `T` and `P` are different, use [`Self::try_as_converted()`].

# Examples

```
use zerovec::ZeroSlice;

const BYTES: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x80];
const ZS_U16: &ZeroSlice<u16> = {
    match ZeroSlice::<u16>::try_from_bytes(BYTES) {
        Ok(s) => s,
        Err(_) => unreachable!(),
    }
};

let zs_i16: &ZeroSlice<i16> = ZS_U16.cast();

assert_eq!(ZS_U16.get(3), Some(32973));
assert_eq!(zs_i16.get(3), Some(-32563));
```

```rust
fn cast<P>(self: &Self) -> &ZeroSlice<P>
```



## zerovec::zerovec::slice::ZeroSlice::from_ule_slice

*Function*

Construct a `&ZeroSlice<T>` from a slice of ULEs.

This function can be used for constructing [`ZeroVec`]s in a const context, avoiding
parsing checks.

See [`ZeroSlice`] for an example.

```rust
fn from_ule_slice(slice: &[<T as >::ULE]) -> &Self
```



## zerovec::zerovec::slice::ZeroSlice::get

*Function*

Gets the element at the specified index. Returns `None` if out of range.

# Example

```
use zerovec::ZeroVec;

let bytes: &[u8] = &[0xD3, 0x00, 0x19, 0x01, 0xA5, 0x01, 0xCD, 0x80];
let zerovec: ZeroVec<u16> =
    ZeroVec::parse_bytes(bytes).expect("infallible");

assert_eq!(zerovec.get(2), Some(421));
assert_eq!(zerovec.get(4), None);
```

```rust
fn get(self: &Self, index: usize) -> Option<T>
```



## zerovec::zerovec::slice::ZeroSlice::parse_bytes

*Function*

Attempt to construct a `&ZeroSlice<T>` from a byte slice, returning an error
if it's not a valid byte sequence

```rust
fn parse_bytes(bytes: &[u8]) -> Result<&Self, UleError>
```



## zerovec::zerovec::slice::ZeroSlice::try_as_converted

*Function*

Converts a `&ZeroSlice<T>` into a `&ZeroSlice<P>`.

The resulting slice will have the same length as the original slice
if and only if `T::ULE` and `P::ULE` are the same size.

If `T` and `P` have the exact same `ULE`, use [`Self::cast()`].

# Examples

```
use zerovec::ZeroSlice;

const BYTES: &[u8] = &[0x7F, 0xF3, 0x01, 0x00, 0x49, 0xF6, 0x01, 0x00];
const ZS_U32: &ZeroSlice<u32> = {
    match ZeroSlice::<u32>::try_from_bytes(BYTES) {
        Ok(s) => s,
        Err(_) => unreachable!(),
    }
};

let zs_u8_4: &ZeroSlice<[u8; 4]> =
    ZS_U32.try_as_converted().expect("valid code points");

assert_eq!(ZS_U32.get(0), Some(127871));
assert_eq!(zs_u8_4.get(0), Some([0x7F, 0xF3, 0x01, 0x00]));
```

```rust
fn try_as_converted<P>(self: &Self) -> Result<&ZeroSlice<P>, UleError>
```



