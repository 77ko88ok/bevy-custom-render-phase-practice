**glam > bool > bvec4**

# Module: bool::bvec4

## Contents

**Structs**

- [`BVec4`](#bvec4) - A 4-dimensional `bool` vector mask.

**Functions**

- [`bvec4`](#bvec4) - Creates a 4-dimensional `bool` vector mask.

---

## glam::bool::bvec4::BVec4

*Struct*

A 4-dimensional `bool` vector mask.

**Fields:**
- `x: bool`
- `y: bool`
- `z: bool`
- `w: bool`

**Methods:**

- `fn new(x: bool, y: bool, z: bool, w: bool) -> Self` - Creates a new vector mask.
- `fn splat(v: bool) -> Self` - Creates a vector mask with all elements set to `v`.
- `fn from_array(a: [bool; 4]) -> Self` - Creates a new vector mask from a bool array.
- `fn bitmask(self: Self) -> u32` - Returns a bitmask with the lowest 4 bits set from the elements of `self`.
- `fn any(self: Self) -> bool` - Returns true if any of the elements are true, false otherwise.
- `fn all(self: Self) -> bool` - Returns true if all the elements are true, false otherwise.
- `fn test(self: Self, index: usize) -> bool` - Tests the value at `index`.
- `fn set(self: & mut Self, index: usize, value: bool)` - Sets the element at `index`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Self)`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &Self)`
- **BitXor**
  - `fn bitxor(self: Self, rhs: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **BitAnd**
  - `fn bitand(self: Self, rhs: &Self) -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Self)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &Self)`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **From**
  - `fn from(a: [bool; 4]) -> Self`
- **BitXor**
  - `fn bitxor(self: Self, rhs: Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &Self)`
- **BitOr**
  - `fn bitor(self: Self, rhs: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: Self)`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Self) -> Self`
- **Not**
  - `fn not(self: Self) -> Self`



## glam::bool::bvec4::bvec4

*Function*

Creates a 4-dimensional `bool` vector mask.

```rust
fn bvec4(x: bool, y: bool, z: bool, w: bool) -> BVec4
```



