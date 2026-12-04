**zerovec > ule > tuple**

# Module: ule::tuple

## Contents

**Structs**

- [`Tuple2ULE`](#tuple2ule) - ULE type for tuples with 2 elements.
- [`Tuple3ULE`](#tuple3ule) - ULE type for tuples with 3 elements.
- [`Tuple4ULE`](#tuple4ule) - ULE type for tuples with 4 elements.
- [`Tuple5ULE`](#tuple5ule) - ULE type for tuples with 5 elements.
- [`Tuple6ULE`](#tuple6ule) - ULE type for tuples with 6 elements.

---

## zerovec::ule::tuple::Tuple2ULE

*Struct*

ULE type for tuples with 2 elements.

**Generic Parameters:**
- A
- B

**Tuple Struct**: `(A, B)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`



## zerovec::ule::tuple::Tuple3ULE

*Struct*

ULE type for tuples with 3 elements.

**Generic Parameters:**
- A
- B
- C

**Tuple Struct**: `(A, B, C)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zerovec::ule::tuple::Tuple4ULE

*Struct*

ULE type for tuples with 4 elements.

**Generic Parameters:**
- A
- B
- C
- D

**Tuple Struct**: `(A, B, C, D)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`



## zerovec::ule::tuple::Tuple5ULE

*Struct*

ULE type for tuples with 5 elements.

**Generic Parameters:**
- A
- B
- C
- D
- E

**Tuple Struct**: `(A, B, C, D, E)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`



## zerovec::ule::tuple::Tuple6ULE

*Struct*

ULE type for tuples with 6 elements.

**Generic Parameters:**
- A
- B
- C
- D
- E
- F

**Tuple Struct**: `(A, B, C, D, E, F)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **ULE**
  - `fn validate_bytes(bytes: &[u8]) -> Result<(), UleError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`



