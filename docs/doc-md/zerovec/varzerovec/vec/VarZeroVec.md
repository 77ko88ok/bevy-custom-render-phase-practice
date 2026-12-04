**zerovec > varzerovec > vec > VarZeroVec**

# Module: varzerovec::vec::VarZeroVec

## Contents

**Functions**

- [`into_bytes`](#into_bytes) - Takes the byte vector representing the encoded data of this [`VarZeroVec`]. If borrowed,
- [`into_owned`](#into_owned) - Converts a borrowed [`VarZeroVec`] to an owned [`VarZeroVec`]. No-op if already owned.
- [`make_mut`](#make_mut) - Convert this into a mutable vector of the owned `T` type, cloning if necessary.
- [`parse_bytes`](#parse_bytes) - Parse a [`VarZeroVec`] from a slice of the appropriate format

---

## zerovec::varzerovec::vec::VarZeroVec::into_bytes

*Function*

Takes the byte vector representing the encoded data of this [`VarZeroVec`]. If borrowed,
this function allocates a byte vector and copies the borrowed bytes into it.

The bytes can be passed back to [`Self::parse_bytes()`].

To get a reference to the bytes without moving, see [`VarZeroSlice::as_bytes()`].

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```rust
# use zerovec::VarZeroVec;

let strings = vec!["foo", "bar", "baz"];
let bytes = VarZeroVec::<str>::from(&strings).into_bytes();

let mut borrowed: VarZeroVec<str> =
    VarZeroVec::parse_bytes(&bytes).unwrap();
assert_eq!(borrowed, &*strings);
```

```rust
fn into_bytes(self: Self) -> Vec<u8>
```



## zerovec::varzerovec::vec::VarZeroVec::into_owned

*Function*

Converts a borrowed [`VarZeroVec`] to an owned [`VarZeroVec`]. No-op if already owned.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```
# use zerovec::VarZeroVec;

let strings = vec!["foo", "bar", "baz", "quux"];
let vec = VarZeroVec::<str>::from(&strings);

assert_eq!(vec.len(), 4);
// has 'static lifetime
let owned = vec.into_owned();
```

```rust
fn into_owned(self: Self) -> VarZeroVec<'static, T, F>
```



## zerovec::varzerovec::vec::VarZeroVec::make_mut

*Function*

Convert this into a mutable vector of the owned `T` type, cloning if necessary.

✨ *Enabled with the `alloc` Cargo feature.*

# Example

```rust,ignore
# use zerovec::VarZeroVec;
let strings = vec!["foo", "bar", "baz", "quux"];
let mut vec = VarZeroVec::<str>::from(&strings);

assert_eq!(vec.len(), 4);
let mutvec = vec.make_mut();
mutvec.push("lorem ipsum".into());
mutvec[2] = "dolor sit".into();
assert_eq!(&vec[0], "foo");
assert_eq!(&vec[1], "bar");
assert_eq!(&vec[2], "dolor sit");
assert_eq!(&vec[3], "quux");
assert_eq!(&vec[4], "lorem ipsum");
```

```rust
fn make_mut(self: & mut Self) -> & mut VarZeroVecOwned<T, F>
```



## zerovec::varzerovec::vec::VarZeroVec::parse_bytes

*Function*

Parse a [`VarZeroVec`] from a slice of the appropriate format

Slices of the right format can be obtained via [`VarZeroSlice::as_bytes()`].

# Example

```rust
# use zerovec::VarZeroVec;

let strings = vec!["foo", "bar", "baz", "quux"];
let vec = VarZeroVec::<str>::from(&strings);

assert_eq!(&vec[0], "foo");
assert_eq!(&vec[1], "bar");
assert_eq!(&vec[2], "baz");
assert_eq!(&vec[3], "quux");
```

```rust
fn parse_bytes(slice: &'a [u8]) -> Result<Self, UleError>
```



