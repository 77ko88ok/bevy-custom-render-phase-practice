**bevy_gizmos > primitives > dim3**

# Module: primitives::dim3

## Contents

**Structs**

- [`Capsule3dBuilder`](#capsule3dbuilder) - Builder for configuring the drawing options of [`Capsule3d`].
- [`Cone3dBuilder`](#cone3dbuilder) - Builder for configuring the drawing options of [`Cone`].
- [`ConicalFrustum3dBuilder`](#conicalfrustum3dbuilder) - Builder for configuring the drawing options of [`ConicalFrustum`].
- [`Cylinder3dBuilder`](#cylinder3dbuilder) - Builder for configuring the drawing options of [`Cylinder`].
- [`Plane3dBuilder`](#plane3dbuilder) - Builder for configuring the drawing options of [`Plane3d`].
- [`Torus3dBuilder`](#torus3dbuilder) - Builder for configuring the drawing options of [`Torus`].

**Traits**

- [`GizmoPrimitive3d`](#gizmoprimitive3d) - A trait for rendering 3D geometric primitives (`P`) with [`GizmoBuffer`].

---

## bevy_gizmos::primitives::dim3::Capsule3dBuilder

*Struct*

Builder for configuring the drawing options of [`Capsule3d`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of lines used to approximate the capsule geometry.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::primitives::dim3::Cone3dBuilder

*Struct*

Builder for configuring the drawing options of [`Cone`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of lines used to approximate the cone geometry for its base and height.
- `fn base_resolution(self: Self, resolution: u32) -> Self` - Set the number of lines used to approximate the height of the cone geometry.
- `fn height_resolution(self: Self, resolution: u32) -> Self` - Set the number of lines used to approximate the height of the cone geometry.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::primitives::dim3::ConicalFrustum3dBuilder

*Struct*

Builder for configuring the drawing options of [`ConicalFrustum`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of lines used to approximate the curved surfaces.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::primitives::dim3::Cylinder3dBuilder

*Struct*

Builder for configuring the drawing options of [`Cylinder`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn resolution(self: Self, resolution: u32) -> Self` - Set the number of lines used to approximate the top and bottom of the cylinder geometry.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::primitives::dim3::GizmoPrimitive3d

*Trait*

A trait for rendering 3D geometric primitives (`P`) with [`GizmoBuffer`].

**Methods:**

- `Output`: The output of `primitive_3d`. This is a builder to set non-default values.
- `primitive_3d`: Renders a 3D primitive with its associated details.



## bevy_gizmos::primitives::dim3::Plane3dBuilder

*Struct*

Builder for configuring the drawing options of [`Plane3d`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn cell_count(self: Self, cell_count: UVec2) -> Self` - Set the number of cells in the x and y axes direction.
- `fn spacing(self: Self, spacing: Vec2) -> Self` - Set the distance between cells along the x and y axes.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_gizmos::primitives::dim3::Torus3dBuilder

*Struct*

Builder for configuring the drawing options of [`Torus`].

**Generic Parameters:**
- 'a
- Config
- Clear

**Methods:**

- `fn minor_resolution(self: Self, minor_resolution: u32) -> Self` - Set the number of lines in the minor (tube) direction.
- `fn major_resolution(self: Self, major_resolution: u32) -> Self` - Set the number of lines in the major (ring) direction.

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`



