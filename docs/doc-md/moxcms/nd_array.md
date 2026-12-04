**moxcms > nd_array**

# Module: nd_array

## Contents

**Structs**

- [`Cube`](#cube) - 3D CLUT helper
- [`Hypercube`](#hypercube) - 4D CLUT helper.

---

## moxcms::nd_array::Cube

*Struct*

3D CLUT helper

Represents hexahedron.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(array: &[f32], grid_size: usize, channels: usize) -> Result<Cube, CmsError>`
- `fn new_cube(array: &[f32], grid_size: [u8; 3], channels: usize) -> Result<Cube, CmsError>`
- `fn trilinear_vec3(self: &Self, lin_x: f32, lin_y: f32, lin_z: f32) -> Vector3f`
- `fn trilinear_vec4(self: &Self, lin_x: f32, lin_y: f32, lin_z: f32) -> Vector4f`



## moxcms::nd_array::Hypercube

*Struct*

4D CLUT helper.

Represents hypercube.

**Generic Parameters:**
- 'a

**Methods:**

- `fn quadlinear_vec3(self: &Self, lin_x: f32, lin_y: f32, lin_z: f32, lin_w: f32) -> Vector3f`
- `fn quadlinear_vec4(self: &Self, lin_x: f32, lin_y: f32, lin_z: f32, lin_w: f32) -> Vector4f`
- `fn new(array: &[f32], grid_size: usize, channels: usize) -> Result<Hypercube, CmsError>`
- `fn new_hypercube(array: &[f32], grid_size: [u8; 4], channels: usize) -> Result<Hypercube, CmsError>`



