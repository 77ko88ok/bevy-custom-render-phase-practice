**zerotrie > byte_phf**

# Module: byte_phf

## Contents

**Structs**

- [`PerfectByteHashMap`](#perfectbytehashmap) - A constant-time map from bytes to unique indices.

**Functions**

- [`f1`](#f1) - Calculates the function `f1` for the PHF. For the exact formula, please read the code.
- [`f2`](#f2) - Calculates the function `f2` for the PHF. For the exact formula, please read the code.

---

## zerotrie::byte_phf::PerfectByteHashMap

*Struct*

A constant-time map from bytes to unique indices.

Uses a perfect hash function (see module-level documentation). Does not support mutation.

Standard layout: P, N bytes of Q, N bytes of expected keys

**Generic Parameters:**
- Store

**Tuple Struct**: `()`

**Methods:**

- `fn from_store(store: Store) -> Self` - Creates an instance from a pre-existing store. See [`Self::as_bytes`].
- `fn try_new(keys: &[u8]) -> Result<Self, ZeroTrieBuildError>` - Computes a new [`PerfectByteHashMap`].
- `fn as_borrowed(self: &Self) -> &PerfectByteHashMap<[u8]>` - Converts from `PerfectByteHashMap<AsRef<[u8]>>` to `&PerfectByteHashMap<[u8]>`
- `fn from_bytes(bytes: &[u8]) -> &Self` - Creates an instance from pre-existing bytes. See [`Self::as_bytes`].
- `fn get(self: &Self, key: u8) -> Option<usize>` - Gets the usize for the given byte, or `None` if it is not in the map.
- `fn num_items(self: &Self) -> usize` - This is called `num_items` because `len` is ambiguous: it could refer
- `fn keys(self: &Self) -> &[u8]` - Get an iterator over the keys in the order in which they are stored in the map.
- `fn as_bytes(self: &Self) -> &[u8]` - Returns the map as bytes. The map can be recovered with [`Self::from_store`]

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## zerotrie::byte_phf::f1

*Function*

Calculates the function `f1` for the PHF. For the exact formula, please read the code.

When `p == 0`, the operation is a simple modulus.

The argument `n` is used only for taking the modulus so that the return value is
in the range `[0, n)`.

# Examples

```
use zerotrie::_internal::f1;
const N: u8 = 10;

// With p = 0:
assert_eq!(0, f1(0, 0, N));
assert_eq!(1, f1(1, 0, N));
assert_eq!(2, f1(2, 0, N));
assert_eq!(9, f1(9, 0, N));
assert_eq!(0, f1(10, 0, N));
assert_eq!(1, f1(11, 0, N));
assert_eq!(2, f1(12, 0, N));
assert_eq!(9, f1(19, 0, N));

// With p = 1:
assert_eq!(1, f1(0, 1, N));
assert_eq!(0, f1(1, 1, N));
assert_eq!(2, f1(2, 1, N));
assert_eq!(2, f1(9, 1, N));
assert_eq!(4, f1(10, 1, N));
assert_eq!(5, f1(11, 1, N));
assert_eq!(1, f1(12, 1, N));
assert_eq!(7, f1(19, 1, N));
```

```rust
fn f1(byte: u8, p: u8, n: u8) -> u8
```



## zerotrie::byte_phf::f2

*Function*

Calculates the function `f2` for the PHF. For the exact formula, please read the code.

When `q == 0`, the operation is a simple modulus.

The argument `n` is used only for taking the modulus so that the return value is
in the range `[0, n)`.

# Examples

```
use zerotrie::_internal::f2;
const N: u8 = 10;

// With q = 0:
assert_eq!(0, f2(0, 0, N));
assert_eq!(1, f2(1, 0, N));
assert_eq!(2, f2(2, 0, N));
assert_eq!(9, f2(9, 0, N));
assert_eq!(0, f2(10, 0, N));
assert_eq!(1, f2(11, 0, N));
assert_eq!(2, f2(12, 0, N));
assert_eq!(9, f2(19, 0, N));

// With q = 1:
assert_eq!(1, f2(0, 1, N));
assert_eq!(0, f2(1, 1, N));
assert_eq!(3, f2(2, 1, N));
assert_eq!(8, f2(9, 1, N));
assert_eq!(1, f2(10, 1, N));
assert_eq!(0, f2(11, 1, N));
assert_eq!(3, f2(12, 1, N));
assert_eq!(8, f2(19, 1, N));
```

```rust
fn f2(byte: u8, q: u8, n: u8) -> u8
```



