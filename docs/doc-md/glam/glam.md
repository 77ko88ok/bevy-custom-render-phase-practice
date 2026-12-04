**glam**

# Module: glam

## Contents

**Modules**

- [`bool`](#bool) - `bool` vector mask types. 
- [`camera`](#camera) - View and projection transform helpers.
- [`dcamera`](#dcamera) - View and projection transform helpers.
- [`f32`](#f32) - `f32` vector, quaternion and matrix types. 
- [`f64`](#f64) - `f64` vector, quaternion and matrix types. 
- [`i16`](#i16) - `i16` vector types. 
- [`i32`](#i32) - `i32` vector types. 
- [`i64`](#i64) - `i64` vector types. 
- [`i8`](#i8) - `i8` vector types. 
- [`prelude`](#prelude) - The glam prelude, including all common types but excluding camera modules. 
- [`swizzles`](#swizzles) - Traits adding swizzle methods to all vector types. 
- [`u16`](#u16) - `u16` vector types. 
- [`u32`](#u32) - `u32` vector types. 
- [`u64`](#u64) - `u64` vector types. 
- [`u8`](#u8) - `u8` vector types. 

---

## Module: bool

`bool` vector mask types. 



## Module: camera

View and projection transform helpers.

This module provides view matrix (`look_at`, `look_to`) and projection matrix (`perspective`,
`orthographic`, `frustum`) constructors.

## Choosing a sub-module

Pick [`lh`] or [`rh`] modules based on your world space coordinate system.

The view functions in each sub-module transform world space points into Y-up view space while
preserving your world's handedness.

Note that while the view space methods will preserve the handedness of your world's coordinate
systems, view space is a different coordinate system and will not necessarily be the same as
your world coordinate system, especially if your world up is not +Y.

There are other possible view space coordinate systems, notably Y-down; however, glam only
provides view and projection functions for left- and right-handed view space coordinate systems.

The corresponding projection functions expect Y-up view space input with the matching
handedness.

Within each `proj` sub-module, pick the API-specific constructor:

| Module     | NDC Z   | NDC Y |
|------------|---------|-------|
| `opengl`   | [-1, 1] | Up    |
| `directx`  | [0, 1]  | Up    |
| `vulkan`   | [0, 1]  | Down  |



## Module: dcamera

View and projection transform helpers.

This module provides view matrix (`look_at`, `look_to`) and projection matrix (`perspective`,
`orthographic`, `frustum`) constructors.

## Choosing a sub-module

Pick [`lh`] or [`rh`] modules based on your world space coordinate system.

The view functions in each sub-module transform world space points into Y-up view space while
preserving your world's handedness.

Note that while the view space methods will preserve the handedness of your world's coordinate
systems, view space is a different coordinate system and will not necessarily be the same as
your world coordinate system, especially if your world up is not +Y.

There are other possible view space coordinate systems, notably Y-down; however, glam only
provides view and projection functions for left- and right-handed view space coordinate systems.

The corresponding projection functions expect Y-up view space input with the matching
handedness.

Within each `proj` sub-module, pick the API-specific constructor:

| Module     | NDC Z   | NDC Y |
|------------|---------|-------|
| `opengl`   | [-1, 1] | Up    |
| `directx`  | [0, 1]  | Up    |
| `vulkan`   | [0, 1]  | Down  |



## Module: f32

`f32` vector, quaternion and matrix types. 



## Module: f64

`f64` vector, quaternion and matrix types. 



## Module: i16

`i16` vector types. 



## Module: i32

`i32` vector types. 



## Module: i64

`i64` vector types. 



## Module: i8

`i8` vector types. 



## Module: prelude

The glam prelude, including all common types but excluding camera modules. 



## Module: swizzles

Traits adding swizzle methods to all vector types. 



## Module: u16

`u16` vector types. 



## Module: u32

`u32` vector types. 



## Module: u64

`u64` vector types. 



## Module: u8

`u8` vector types. 



