**zerovec > ule > niche**

# Module: ule::niche

## Contents

**Structs**

- [`NichedOption`](#nichedoption) - Optional type which uses [`NichedOptionULE<U,N>`] as ULE type.

**Unions**

- [`NichedOptionULE`](#nichedoptionule) - [`ULE`] type for [`NichedOption<U,N>`] where U implements [`NicheBytes`].

**Traits**

- [`NicheBytes`](#nichebytes) - The [`ULE`] types implementing this trait guarantee that [`NicheBytes::NICHE_BIT_PATTERN`]

---

## zerovec::ule::niche::NicheBytes

*Trait*

The [`ULE`] types implementing this trait guarantee that [`NicheBytes::NICHE_BIT_PATTERN`]
can never occur as a valid byte representation of the type.

Guarantees for a valid implementation.
1. N must be equal to `core::mem::sizeo_of::<Self>()` or else it will
   cause panics.
2. The bit pattern [`NicheBytes::NICHE_BIT_PATTERN`] must not be incorrect as it would lead to
   weird behaviour.
3. The abstractions built on top of this trait must panic on an invalid N.
4. The abstractions built on this trait that use type punning must ensure that type being
   punned is [`ULE`].

**Methods:**

- `NICHE_BIT_PATTERN`



## zerovec::ule::niche::NichedOption

*Struct*

Optional type which uses [`NichedOptionULE<U,N>`] as ULE type.

The implementors guarantee that `N == size_of::<Self>()`
`#[repr(transparent)]` guarantees that the layout is same as [`Option<U>`]

**Generic Parameters:**
- U
- const N

**Tuple Struct**: `(Option<U>)`

**Traits:** Copy, Eq, ZeroMapKV

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zerovec::ule::niche::NichedOptionULE

*Union*

[`ULE`] type for [`NichedOption<U,N>`] where U implements [`NicheBytes`].
The invalid bit pattern is used as the niche.

This uses 1 byte less than [`crate::ule::OptionULE<U>`] to represent [`NichedOption<U,N>`].

# Example

```
use core::num::NonZeroI8;
use zerovec::ule::NichedOption;
use zerovec::ZeroVec;

let bytes = &[0x00, 0x01, 0x02, 0x00];
let zv_no: ZeroVec<NichedOption<NonZeroI8, 1>> =
    ZeroVec::parse_bytes(bytes).expect("Unable to parse as NichedOption.");

assert_eq!(zv_no.get(0).map(|e| e.0), Some(None));
assert_eq!(zv_no.get(1).map(|e| e.0), Some(NonZeroI8::new(1)));
assert_eq!(zv_no.get(2).map(|e| e.0), Some(NonZeroI8::new(2)));
assert_eq!(zv_no.get(3).map(|e| e.0), Some(None));
```

**Generic Parameters:**
- U
- const N

**Methods:**

- `fn new(opt: Option<U>) -> Self` - New `NichedOptionULE<U, N>` from `Option<U>`
- `fn get(self: Self) -> Option<U>` - Convert to an `Option<U>`
- `fn as_ref(self: &Self) -> Option<&U>` - Borrows as an `Option<&U>`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), crate::ule::UleError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



