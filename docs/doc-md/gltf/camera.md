**gltf > camera**

# Module: camera

## Contents

**Structs**

- [`Camera`](#camera) - A camera's projection.  A node can reference a camera to apply a transform to
- [`Orthographic`](#orthographic) - Values for an orthographic camera projection.
- [`Perspective`](#perspective) - Values for a perspective camera projection.

**Enums**

- [`Projection`](#projection) - A camera's projection.

---

## gltf::camera::Camera

*Struct*

A camera's projection.  A node can reference a camera to apply a transform to
place the camera in the scene.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn projection(self: &Self) -> Projection` - Returns the camera's projection.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::camera::Orthographic

*Struct*

Values for an orthographic camera projection.

**Generic Parameters:**
- 'a

**Methods:**

- `fn xmag(self: &Self) -> f32` - The horizontal magnification of the view.
- `fn ymag(self: &Self) -> f32` - The vertical magnification of the view.
- `fn zfar(self: &Self) -> f32` - The distance to the far clipping plane.
- `fn znear(self: &Self) -> f32` - The distance to the near clipping plane.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::camera::Perspective

*Struct*

Values for a perspective camera projection.

**Generic Parameters:**
- 'a

**Methods:**

- `fn aspect_ratio(self: &Self) -> Option<f32>` - Aspect ratio of the field of view.
- `fn yfov(self: &Self) -> f32` - The vertical field of view in radians.
- `fn zfar(self: &Self) -> Option<f32>` - The distance to the far clipping plane.
- `fn znear(self: &Self) -> f32` - The distance to the near clipping plane.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::camera::Projection

*Enum*

A camera's projection.

**Generic Parameters:**
- 'a

**Variants:**
- `Orthographic(Orthographic<'a>)` - Describes an orthographic projection.
- `Perspective(Perspective<'a>)` - Describes a perspective projection.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



