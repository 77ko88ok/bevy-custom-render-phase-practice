**glam > bool > bvec2**

# Module: bool::bvec2

## Contents

**Structs**

- [`BVec2`](#bvec2) - A 2-dimensional `bool` vector mask.

**Functions**

- [`bvec2`](#bvec2) - Creates a 2-dimensional `bool` vector mask.

---

## glam::bool::bvec2::BVec2

*Struct*

A 2-dimensional `bool` vector mask.

**Fields:**
- `x: bool`
- `y: bool`

**Methods:**

- `fn new(x: bool, y: bool) -> Self` - Creates a new vector mask.
- `fn splat(v: bool) -> Self` - Creates a vector mask with all elements set to `v`.
- `fn from_array(a: [bool; 2]) -> Self` - Creates a new vector mask from a bool array.
- `fn bitmask(self: Self) -> u32` - Returns a bitmask with the lowest 2 bits set from the elements of `self`.
- `fn any(self: Self) -> bool` - Returns true if any of the elements are true, false otherwise.
- `fn all(self: Self) -> bool` - Returns true if all the elements are true, false otherwise.
- `fn test(self: Self, index: usize) -> bool` - Tests the value at `index`.
- `fn set(self: & mut Self, index: usize, value: bool)` - Sets the element at `index`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Self) -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: Self)`
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: Self)`
- **BitXor**
  - `fn bitxor(self: Self, rhs: Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: Self)`
- **Not**
  - `fn not(self: Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **BitAnd**
  - `fn bitand(self: Self, rhs: &Self) -> Self`
- **BitOr**
  - `fn bitor(self: Self, rhs: &Self) -> Self`
- **BitXor**
  - `fn bitxor(self: Self, rhs: &Self) -> Self`
- **From**
  - `fn from(a: [bool; 2]) -> Self`
- **Default**
  - `fn default() -> Self`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, rhs: &Self)`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, rhs: &Self)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, rhs: &Self)`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`



## glam::bool::bvec2::bvec2

*Function*

Creates a 2-dimensional `bool` vector mask.

```rust
fn bvec2(x: bool, y: bool) -> BVec2
```



