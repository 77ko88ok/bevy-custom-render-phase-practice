**glam > bool > sse2 > bvec3a**

# Module: bool::sse2::bvec3a

## Contents

**Structs**

- [`BVec3A`](#bvec3a) - A 3-dimensional SIMD vector mask.

**Functions**

- [`bvec3a`](#bvec3a) - Creates a 3-dimensional `bool` vector mask.

---

## glam::bool::sse2::bvec3a::BVec3A

*Struct*

A 3-dimensional SIMD vector mask.

This type is 16 byte aligned.

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: bool, y: bool, z: bool) -> Self` - Creates a new vector mask.
- `fn splat(v: bool) -> Self` - Creates a vector mask with all elements set to `v`.
- `fn from_array(a: [bool; 3]) -> Self` - Creates a new vector mask from a bool array.
- `fn bitmask(self: Self) -> u32` - Returns a bitmask with the lowest 3 bits set from the elements of `self`.
- `fn any(self: Self) -> bool` - Returns true if any of the elements are true, false otherwise.
- `fn all(self: Self) -> bool` - Returns true if all the elements are true, false otherwise.
- `fn test(self: Self, index: usize) -> bool` - Tests the value at `index`.
- `fn set(self: & mut Self, index: usize, value: bool)` - Sets the element at `index`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Self) -> Self`
- **Not**
  - `fn not(self: Self) -> Self`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **From**
  - `fn from(a: [bool; 3]) -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Self)`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &Self)`
- **BitXor**
  - `fn bitxor(self: Self, rhs: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **BitAnd**
  - `fn bitand(self: Self, rhs: &Self) -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Self)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &Self)`
- **BitXor**
  - `fn bitxor(self: Self, rhs: Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &Self)`
- **BitOr**
  - `fn bitor(self: Self, rhs: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: Self)`



## glam::bool::sse2::bvec3a::bvec3a

*Function*

Creates a 3-dimensional `bool` vector mask.

```rust
fn bvec3a(x: bool, y: bool, z: bool) -> BVec3A
```



