**zerovec > varzerovec > slice > VarZeroSlice**

# Module: varzerovec::slice::VarZeroSlice

## Contents

**Functions**

- [`as_bytes`](#as_bytes) - Get a reference to the entire encoded backing buffer of this slice
- [`parse_bytes`](#parse_bytes) - Parse a [`VarZeroSlice`] from a slice of the appropriate format

---

## zerovec::varzerovec::slice::VarZeroSlice::as_bytes

*Function*

Get a reference to the entire encoded backing buffer of this slice

The bytes can be passed back to [`Self::parse_bytes()`].

To take the bytes as a vector, see [`VarZeroVec::into_bytes()`].

# Example

```rust
# use zerovec::VarZeroVec;

let strings = vec!["foo", "bar", "baz"];
let vzv = VarZeroVec::<str>::from(&strings);

assert_eq!(vzv, VarZeroVec::parse_bytes(vzv.as_bytes()).unwrap());
```

```rust
fn as_bytes(self: &Self) -> &[u8]
```



## zerovec::varzerovec::slice::VarZeroSlice::parse_bytes

*Function*

Parse a [`VarZeroSlice`] from a slice of the appropriate format

Slices of the right format can be obtained via [`VarZeroSlice::as_bytes()`]

```rust
fn parse_bytes<'a>(slice: &'a [u8]) -> Result<&'a Self, UleError>
```



