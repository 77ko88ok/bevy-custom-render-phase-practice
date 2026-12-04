**gltf_json > camera**

# Module: camera

## Contents

**Structs**

- [`Camera`](#camera) - A camera's projection.
- [`Orthographic`](#orthographic) - Values for an orthographic camera.
- [`Perspective`](#perspective) - Values for a perspective camera.

**Enums**

- [`Type`](#type) - Specifies the camera type.

**Constants**

- [`VALID_CAMERA_TYPES`](#valid_camera_types) - All valid camera types.

---

## gltf_json::camera::Camera

*Struct*

A camera's projection.

A node can reference a camera to apply a transform to place the camera in the
scene.

**Fields:**
- `name: Option<String>` - Optional user-defined name for this object.
- `orthographic: Option<Orthographic>` - An orthographic camera containing properties to create an orthographic
- `perspective: Option<Perspective>` - A perspective camera containing properties to create a perspective
- `type_: crate::validation::Checked<Type>` - Specifies if the camera uses a perspective or orthographic projection.
- `extensions: Option<extensions::camera::Camera>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`



## gltf_json::camera::Orthographic

*Struct*

Values for an orthographic camera.

**Fields:**
- `xmag: f32` - The horizontal magnification of the view.
- `ymag: f32` - The vertical magnification of the view.
- `zfar: f32` - The distance to the far clipping plane.
- `znear: f32` - The distance to the near clipping plane.
- `extensions: Option<extensions::camera::Orthographic>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`



## gltf_json::camera::Perspective

*Struct*

Values for a perspective camera.

**Fields:**
- `aspect_ratio: Option<f32>` - Aspect ratio of the field of view.
- `yfov: f32` - The vertical field of view in radians.
- `zfar: Option<f32>` - The distance to the far clipping plane.
- `znear: f32` - The distance to the near clipping plane.
- `extensions: Option<extensions::camera::Perspective>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## gltf_json::camera::Type

*Enum*

Specifies the camera type.

**Variants:**
- `Perspective` - A perspective projection.
- `Orthographic` - An orthographic projection.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf_json::camera::VALID_CAMERA_TYPES

*Constant*: `&[&str]`

All valid camera types.



