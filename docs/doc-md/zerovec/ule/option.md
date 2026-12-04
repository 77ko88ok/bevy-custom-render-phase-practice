**zerovec > ule > option**

# Module: ule::option

## Contents

**Structs**

- [`OptionULE`](#optionule) - This type is the [`ULE`] type for `Option<U>` where `U` is a [`ULE`] type
- [`OptionVarULE`](#optionvarule) - A type allowing one to represent `Option<U>` for [`VarULE`] `U` types.

---

## zerovec::ule::option::OptionULE

*Struct*

This type is the [`ULE`] type for `Option<U>` where `U` is a [`ULE`] type

# Example

```rust
use zerovec::ZeroVec;

let z = ZeroVec::alloc_from_slice(&[
    Some('a'),
    Some('á'),
    Some('ø'),
    None,
    Some('ł'),
]);

assert_eq!(z.get(2), Some(Some('ø')));
assert_eq!(z.get(3), Some(None));
```

**Generic Parameters:**
- U

**Tuple Struct**: `()`

**Methods:**

- `fn get(self: Self) -> Option<U>` - Obtain this as an `Option<T>`
- `fn new(opt: Option<U>) -> Self` - Construct an `OptionULE<U>` from an equivalent `Option<T>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## zerovec::ule::option::OptionVarULE

*Struct*

A type allowing one to represent `Option<U>` for [`VarULE`] `U` types.

```rust
use zerovec::ule::OptionVarULE;
use zerovec::VarZeroVec;

let mut zv: VarZeroVec<OptionVarULE<str>> = VarZeroVec::new();

zv.make_mut().push(&None::<&str>);
zv.make_mut().push(&Some("hello"));
zv.make_mut().push(&Some("world"));
zv.make_mut().push(&None::<&str>);

assert_eq!(zv.get(0).unwrap().as_ref(), None);
assert_eq!(zv.get(1).unwrap().as_ref(), Some("hello"));
```

**Generic Parameters:**
- U

**Tuple Struct**: `()`

**Methods:**

- `fn as_ref(self: &Self) -> Option<&U>` - Obtain this as an `Option<&U>`

**Traits:** Eq, ZeroMapKV

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **VarULE**
  - `fn validate_bytes(slice: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`



