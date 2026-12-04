**bevy_shape > sampling > shape_sampling**

# Module: sampling::shape_sampling

## Contents

**Structs**

- [`BoundaryOf`](#boundaryof) - A wrapper struct that allows boundary sampling from a [`ShapeSample`] type directly as
- [`InteriorOf`](#interiorof) - A wrapper struct that allows interior sampling from a [`ShapeSample`] type directly as

**Traits**

- [`ShapeSample`](#shapesample) - Exposes methods to uniformly sample a variety of primitive shapes.

---

## bevy_shape::sampling::shape_sampling::BoundaryOf

*Struct*

A wrapper struct that allows boundary sampling from a [`ShapeSample`] type directly as
a [`Distribution`].

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> <T as ShapeSample>::Output`



## bevy_shape::sampling::shape_sampling::InteriorOf

*Struct*

A wrapper struct that allows interior sampling from a [`ShapeSample`] type directly as
a [`Distribution`].

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Traits:** Copy

**Trait Implementations:**

- **Distribution**
  - `fn sample<R>(self: &Self, rng: & mut R) -> <T as ShapeSample>::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_shape::sampling::shape_sampling::ShapeSample

*Trait*

Exposes methods to uniformly sample a variety of primitive shapes.

**Methods:**

- `Output`: The type of vector returned by the sample methods, [`Vec2`] for 2D shapes and [`Vec3`] for 3D shapes.
- `sample_interior`: Uniformly sample a point from inside the area/volume of this shape, centered on 0.
- `sample_boundary`: Uniformly sample a point from the surface of this shape, centered on 0.
- `interior_dist`: Extract a [`Distribution`] whose samples are points of this shape's interior, taken uniformly.
- `boundary_dist`: Extract a [`Distribution`] whose samples are points of this shape's boundary, taken uniformly.



