**zerovec > ule > tuplevar**

# Module: ule::tuplevar

## Contents

**Structs**

- [`Tuple2VarULE`](#tuple2varule) - VarULE type for tuples with 2 elements. See module docs for more information
- [`Tuple3VarULE`](#tuple3varule) - VarULE type for tuples with 3 elements. See module docs for more information
- [`Tuple4VarULE`](#tuple4varule) - VarULE type for tuples with 4 elements. See module docs for more information
- [`Tuple5VarULE`](#tuple5varule) - VarULE type for tuples with 5 elements. See module docs for more information
- [`Tuple6VarULE`](#tuple6varule) - VarULE type for tuples with 6 elements. See module docs for more information

---

## zerovec::ule::tuplevar::Tuple2VarULE

*Struct*

VarULE type for tuples with 2 elements. See module docs for more information

**Generic Parameters:**
- A
- B
- Format

**Methods:**

- `fn a(self: &Self) -> &A` - Get field 0of this tuple
- `fn b(self: &Self) -> &B` - Get field 1of this tuple

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **VarULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## zerovec::ule::tuplevar::Tuple3VarULE

*Struct*

VarULE type for tuples with 3 elements. See module docs for more information

**Generic Parameters:**
- A
- B
- C
- Format

**Methods:**

- `fn a(self: &Self) -> &A` - Get field 0of this tuple
- `fn b(self: &Self) -> &B` - Get field 1of this tuple
- `fn c(self: &Self) -> &C` - Get field 2of this tuple

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **VarULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`



## zerovec::ule::tuplevar::Tuple4VarULE

*Struct*

VarULE type for tuples with 4 elements. See module docs for more information

**Generic Parameters:**
- A
- B
- C
- D
- Format

**Methods:**

- `fn a(self: &Self) -> &A` - Get field 0of this tuple
- `fn b(self: &Self) -> &B` - Get field 1of this tuple
- `fn c(self: &Self) -> &C` - Get field 2of this tuple
- `fn d(self: &Self) -> &D` - Get field 3of this tuple

**Traits:** Eq

**Trait Implementations:**

- **VarULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`



## zerovec::ule::tuplevar::Tuple5VarULE

*Struct*

VarULE type for tuples with 5 elements. See module docs for more information

**Generic Parameters:**
- A
- B
- C
- D
- E
- Format

**Methods:**

- `fn a(self: &Self) -> &A` - Get field 0of this tuple
- `fn b(self: &Self) -> &B` - Get field 1of this tuple
- `fn c(self: &Self) -> &C` - Get field 2of this tuple
- `fn d(self: &Self) -> &D` - Get field 3of this tuple
- `fn e(self: &Self) -> &E` - Get field 4of this tuple

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **VarULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`



## zerovec::ule::tuplevar::Tuple6VarULE

*Struct*

VarULE type for tuples with 6 elements. See module docs for more information

**Generic Parameters:**
- A
- B
- C
- D
- E
- F
- Format

**Methods:**

- `fn a(self: &Self) -> &A` - Get field 0of this tuple
- `fn b(self: &Self) -> &B` - Get field 1of this tuple
- `fn c(self: &Self) -> &C` - Get field 2of this tuple
- `fn d(self: &Self) -> &D` - Get field 3of this tuple
- `fn e(self: &Self) -> &E` - Get field 4of this tuple
- `fn f(self: &Self) -> &F` - Get field 5of this tuple

**Traits:** Eq

**Trait Implementations:**

- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **VarULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
  - `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`



