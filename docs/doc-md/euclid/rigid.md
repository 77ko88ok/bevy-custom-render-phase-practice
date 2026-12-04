**euclid > rigid**

# Module: rigid

## Contents

**Structs**

- [`RigidTransform3D`](#rigidtransform3d) - A rigid transformation. All lengths are preserved under such a transformation.

---

## euclid::rigid::RigidTransform3D

*Struct*

A rigid transformation. All lengths are preserved under such a transformation.


Internally, this is a rotation and a translation, with the rotation
applied first (i.e. `Rotation * Translation`, in row-vector notation)

This can be more efficient to use over full matrices, especially if you
have to deal with the decomposed quantities often.

**Generic Parameters:**
- T
- Src
- Dst

**Fields:**
- `rotation: crate::Rotation3D<T, Src, Dst>`
- `translation: crate::Vector3D<T, Dst>`

**Methods:**

- `fn cast_unit<Src2, Dst2>(self: &Self) -> RigidTransform3D<T, Src2, Dst2>`
- `fn new(rotation: Rotation3D<T, Src, Dst>, translation: Vector3D<T, Dst>) -> Self` - Construct a new rigid transformation, where the `rotation` applies first

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



