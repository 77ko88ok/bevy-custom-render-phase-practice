**zerovec > ule > vartuple**

# Module: ule::vartuple

## Contents

**Structs**

- [`VarTuple`](#vartuple) - A sized type that can be converted to a [`VarTupleULE`].
- [`VarTupleULE`](#vartupleule) - A dynamically-sized type combining a sized and an unsized type.

---

## zerovec::ule::vartuple::VarTuple

*Struct*

A sized type that can be converted to a [`VarTupleULE`].

See the module for examples.

**Generic Parameters:**
- A
- B

**Fields:**
- `sized: A`
- `variable: B`

**Traits:** Eq

**Trait Implementations:**

- **ZeroFrom**
  - `fn zero_from(other: &'a VarTupleULE<A, V>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **EncodeAsVarULE**
  - `fn encode_var_ule_as_slices<R, impl FnOnce(&[&[u8]]) -> R>(self: &Self, _: impl Trait) -> R`
  - `fn encode_var_ule_len(self: &Self) -> usize`
  - `fn encode_var_ule_write(self: &Self, dst: & mut [u8])`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## zerovec::ule::vartuple::VarTupleULE

*Struct*

A dynamically-sized type combining a sized and an unsized type.

See the module for examples.

**Generic Parameters:**
- A
- V

**Fields:**
- `sized: <A as >::ULE`
- `variable: V`

**Traits:** Eq, ZeroMapKV

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **VarULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



