**gltf > skin > util**

# Module: skin::util

## Contents

**Structs**

- [`Reader`](#reader) - Skin reader.

**Type Aliases**

- [`ReadInverseBindMatrices`](#readinversebindmatrices) - Inverse Bind Matrices of type `[[f32; 4]; 4]`.

---

## gltf::skin::util::ReadInverseBindMatrices

*Type Alias*: `accessor::Iter<'a, [[f32; 4]; 4]>`

Inverse Bind Matrices of type `[[f32; 4]; 4]`.



## gltf::skin::util::Reader

*Struct*

Skin reader.

**Generic Parameters:**
- 'a
- 's
- F

**Methods:**

- `fn read_inverse_bind_matrices(self: &Self) -> Option<ReadInverseBindMatrices<'s>>` - Returns an `Iterator` that reads the inverse bind matrices of

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



