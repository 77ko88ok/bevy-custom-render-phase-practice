# glam

# glam

`glam` is a simple and fast linear algebra library for games and graphics.

## Features

* [`f32`](mod@f32) types
  * vectors: [`Vec2`], [`Vec3`], [`Vec3A`] and [`Vec4`]
  * square matrices: [`Mat2`], [`Mat3`], [`Mat3A`] and [`Mat4`]
  * a quaternion type: [`Quat`]
  * affine transformation types: [`Affine2`], [`Affine3`] and [`Affine3A`]
  * camera: [`camera`] module with view and projection constructors
* [`f64`](mod@f64) types
  * vectors: [`DVec2`], [`DVec3`] and [`DVec4`]
  * square matrices: [`DMat2`], [`DMat3`] and [`DMat4`]
  * a quaternion type: [`DQuat`]
  * affine transformation types: [`DAffine2`] and [`DAffine3`]
  * camera: [`dcamera`] module with view and projection constructors
* [`i8`](mod@i8) types
  * vectors: [`I8Vec2`], [`I8Vec3`] and [`I8Vec4`]
* [`u8`](mod@u8) types
  * vectors: [`U8Vec2`], [`U8Vec3`] and [`U8Vec4`]
* [`i16`](mod@i16) types
  * vectors: [`I16Vec2`], [`I16Vec3`] and [`I16Vec4`]
* [`u16`](mod@u16) types
  * vectors: [`U16Vec2`], [`U16Vec3`] and [`U16Vec4`]
* [`i32`](mod@i32) types
  * vectors: [`IVec2`], [`IVec3`] and [`IVec4`]
* [`u32`](mod@u32) types
  * vectors: [`UVec2`], [`UVec3`] and [`UVec4`]
* [`i64`](mod@i64) types
  * vectors: [`I64Vec2`], [`I64Vec3`] and [`I64Vec4`]
* [`u64`](mod@u64) types
  * vectors: [`U64Vec2`], [`U64Vec3`] and [`U64Vec4`]
* [`isize`](mod@isize) types
  * vectors: [`ISizeVec2`], [`ISizeVec3`] and [`ISizeVec4`]
* [`usize`](mod@usize) types
  * vectors: [`USizeVec2`], [`USizeVec3`] and [`USizeVec4`]
* [`bool`](mod@bool) types
  * vectors: [`BVec2`], [`BVec3`] and [`BVec4`]

All types are enabled by default. Only `f32` and `bool` types are built-in.
All other types are optional and can be disabled if not needed for faster
compile times.

## SIMD

`glam` is built with SIMD in mind. Many `f32` types use 128-bit SIMD vector types for storage
and/or implementation. The use of SIMD generally enables better performance than using primitive
numeric types such as `f32`.

Some `glam` types use SIMD for storage meaning they are 16 byte aligned, these types include
`Mat2`, `Mat3A`, `Mat4`, `Quat`, `Vec3A`, `Vec4`, `Affine2` and `Affine3A`. Types
with an `A` suffix are a SIMD alternative to a scalar type, e.g. `Vec3` uses `f32` storage and
`Vec3A` uses SIMD storage.

When SIMD is not available on the target the types will maintain 16 byte alignment and internal
padding so that object sizes and layouts will not change between architectures. Scalar
math fallback implementations exist when SIMD is not available. It is intended to add support for
other SIMD architectures once they appear in stable Rust.

Currently only SSE2 on x86/x86_64, NEON on Aarch64, and simd128 on WASM are supported.

## Vec3A and Mat3A

`Vec3A` is a SIMD optimized version of the `Vec3` type, which due to 16 byte alignment results
in `Vec3A` containing 4 bytes of padding making it 16 bytes in size in total. `Mat3A` is composed
of three `Vec3A` columns.

| Type       | `f32` bytes | Align bytes | Size bytes | Padding |
|:-----------|------------:|------------:|-----------:|--------:|
|[`Vec3`]    |           12|            4|          12|        0|
|[`Vec3A`]   |           12|           16|          16|        4|
|[`Mat3`]    |           36|            4|          36|        0|
|[`Mat3A`]   |           36|           16|          48|       12|

Despite this wasted space the SIMD implementations tend to outperform `f32` implementations in
[**mathbench**](https://github.com/bitshifter/mathbench-rs) benchmarks.

`glam` treats [`Vec3`] as the default 3D vector type and [`Vec3A`] a special case for optimization.
When methods need to return a 3D vector they will generally return [`Vec3`].

There are [`From`] trait implementations for converting from [`Vec4`] to a [`Vec3A`] and between
[`Vec3`] and [`Vec3A`] (and vice versa).

```
use glam::{Vec3, Vec3A, Vec4};

let v4 = Vec4::new(1.0, 2.0, 3.0, 4.0);

// Convert from `Vec4` to `Vec3A`, this is a no-op if SIMD is supported.
// We use an explicit method here instead of a From impl as data is lost in the conversion.
let v3a = Vec3A::from_vec4(v4);
assert_eq!(Vec3A::new(1.0, 2.0, 3.0), v3a);

// Convert from `Vec3A` to `Vec3`.
let v3 = Vec3::from(v3a);
assert_eq!(Vec3::new(1.0, 2.0, 3.0), v3);

// Convert from `Vec3` to `Vec3A`.
let v3a = Vec3A::from(v3);
assert_eq!(Vec3A::new(1.0, 2.0, 3.0), v3a);
```

## Affine2, Affine3 and Affine3A

`Affine2`, `Affine3` and `Affine3A` are composed of a linear transform matrix and a vector
translation. The represent 2D and 3D affine transformations which are commonly used in games.

`Affine3` is composed from `Vec3` and `Mat3` whereas `Affine3A` is composed from `Mat3A` and
`Vec3A`. `Affine3A` will generally be faster but is 16 byte aligned and 64 bytes versus `Affine3`
which is 48 bytes.

The table below shows the performance advantage of `Affine2` over `Mat3A` and `Mat3A` over `Mat3`.

| operation          | `Mat3`      | `Mat3A`    | `Affine2`  |
|--------------------|-------------|------------|------------|
| inverse            | 11.4±0.09ns | 7.1±0.09ns | 5.4±0.06ns |
| mul self           | 10.5±0.04ns | 5.2±0.05ns | 4.0±0.05ns |
| transform point2   |  2.7±0.02ns | 2.7±0.03ns | 2.8±0.04ns |
| transform vector2  |  2.6±0.01ns | 2.6±0.03ns | 2.3±0.02ns |

Performance is much closer between `Mat4` and `Affine3A` with the affine type being faster to
invert.

| operation          | `Mat4`      | `Affine3A`  |
|--------------------|-------------|-------------|
| inverse            | 15.9±0.11ns | 10.8±0.06ns |
| mul self           |  7.3±0.05ns |  7.0±0.06ns |
| transform point3   |  3.6±0.02ns |  4.3±0.04ns |
| transform point3a  |  3.0±0.02ns |  3.0±0.04ns |
| transform vector3  |  4.1±0.02ns |  3.9±0.04ns |
| transform vector3a |  2.8±0.02ns |  2.8±0.02ns |

Benchmarks were taken on an Intel Core i7-4710HQ.

## Linear algebra conventions

`glam` interprets vectors as column matrices (also known as column vectors) meaning when
transforming a vector with a matrix the matrix goes on the left.

```
use glam::{Mat3, Vec3};
let m = Mat3::IDENTITY;
let x = Vec3::X;
let v = m * x;
assert_eq!(v, x);
```

Matrices are stored in memory in column-major order.

All angles are in radians. Rust provides the `f32::to_radians()` and `f64::to_radians()` methods to
convert from degrees.

## Camera

`glam` provides a [`camera`] module with view matrix (`look_at`, `look_to`) and
projection matrix (`perspective`, `orthographic`, `frustum`) constructors.

View functions transform world space points into Y-up view space. Choose [`camera::rh`] or
[`camera::lh`] based on your world space handedness.

Projection functions expect Y-up view space input with matching handedness. Within
each sub-module, constructors are available for common graphics API conventions,
including OpenGL, DirectX, Vulkan, and WebGPU.

## Direct element access

Because some types may internally be implemented using SIMD types, direct access to vector elements
is supported by implementing the [`Deref`] and [`DerefMut`] traits.

```
use glam::Vec3A;
let mut v = Vec3A::new(1.0, 2.0, 3.0);
assert_eq!(3.0, v.z);
v.z += 1.0;
assert_eq!(4.0, v.z);
```

[`Deref`]: https://doc.rust-lang.org/std/ops/trait.Deref.html
[`DerefMut`]: https://doc.rust-lang.org/std/ops/trait.DerefMut.html

## glam assertions

`glam` does not enforce validity checks on method parameters at runtime. For example methods that
require normalized vectors as input such as `Quat::from_axis_angle(axis, angle)` will not check
that axis is a valid normalized vector. To help catch unintended misuse of `glam` the
`debug-glam-assert` or `glam-assert` features can be enabled to add checks ensure that inputs to
are valid.

## Vector swizzles

`glam` vector types have functions allowing elements of vectors to be reordered, this includes
creating a vector of a different size from the vectors elements.

The swizzle functions are implemented using traits to add them to each vector type. This is
primarily because there are a lot of swizzle functions which can obfuscate the other vector
functions in documentation and so on. The traits are [`Vec2Swizzles`], [`Vec3Swizzles`] and
[`Vec4Swizzles`].

Note that the [`Vec3Swizzles`] implementation for [`Vec3A`] will return a [`Vec3A`] for 3 element
swizzles, all other implementations will return [`Vec3`].

```
use glam::{swizzles::*, Vec2, Vec3, Vec3A, Vec4};

let v = Vec4::new(1.0, 2.0, 3.0, 4.0);

// Reverse elements of `v`, if SIMD is supported this will use a vector shuffle.
let wzyx = v.wzyx();
assert_eq!(Vec4::new(4.0, 3.0, 2.0, 1.0), wzyx);

// Swizzle the yzw elements of `v` into a `Vec3`
let yzw = v.yzw();
assert_eq!(Vec3::new(2.0, 3.0, 4.0), yzw);

// To swizzle a `Vec4` into a `Vec3A` swizzle the `Vec4` first then convert to
// `Vec3A`. If SIMD is supported this will use a vector shuffle. The last
// element of the shuffled `Vec4` is ignored by the `Vec3A`.
let yzw = Vec3A::from_vec4(v.yzwx());
assert_eq!(Vec3A::new(2.0, 3.0, 4.0), yzw);

// You can swizzle from a `Vec4` to a `Vec2`
let xy = v.xy();
assert_eq!(Vec2::new(1.0, 2.0), xy);

// And back again
let yyxx = xy.yyxx();
assert_eq!(Vec4::new(2.0, 2.0, 1.0, 1.0), yyxx);
```

## SIMD and scalar consistency

`glam` types implement `serde` `Serialize` and `Deserialize` traits to ensure
that they will serialize and deserialize exactly the same whether or not
SIMD support is being used.

The SIMD versions implement the `core::fmt::Debug` and `core::fmt::Display`
traits so they print the same as the scalar version.

```
use glam::Vec4;
let a = Vec4::new(1.0, 2.0, 3.0, 4.0);
assert_eq!(format!("{}", a), "[1, 2, 3, 4]");
```
## Feature gates

* `std` - the default feature, has no dependencies.
* `all-types` - a default feature, enables `float-types`, `integer-types` and `size-types`
* `float-types` - enables `f64` types
* `integer-types` - enables `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32` and `u64` types
* `size-types` - enables `isize` and `usize` types
* `f64`, `i8`, `i16`, `i32`, `i64`, `isize`, `u8`, `u16`, `u32`, `u64`, `usize` - enables glam types
  for the given intrinsic type
* `nostd-libm` - uses `libm` math functions if `std` is not available
* `scalar-math` - disables SIMD support and uses native alignment for all types.
* `debug-glam-assert` - adds assertions in debug builds which check the validity of parameters
  passed to `glam` to help catch runtime errors.
* `glam-assert` - adds assertions to all builds which check the validity of parameters passed to
  `glam` to help catch runtime errors.
* `cuda` - forces `glam` types to match expected cuda alignment
* `fast-math` - **Deprecated.** This feature no longer has any effect and will be removed in a
  future release.
* `core-simd` - enables SIMD support via the portable simd module. This is an unstable feature which
  requires a nightly Rust toolchain and `std` support.

## Optional dependencies

All `glam` dependencies are optional, however some are required for tests
and benchmarks.

Pre-1.0 dependencies that appear in `glam`'s public API use versioned feature names
(e.g. `rand-010`), so a new version can be added without a breaking change.

* `approx` - **Deprecated.** Alias for the `approx-05` feature, will be removed in
  the next major release.
* `approx-05` - `approx` 0.5 traits and macros for approximate float comparisons.
* `arbitrary` - implementations of `Arbitrary` trait for all `glam` types.
* `bytemuck` - for casting into slices of bytes
* `encase` - **Deprecated.** Alias for the `encase-012` feature, will be removed in
  the next major release.
* `encase-012` - `encase` 0.12 trait implementations for `glam` types.
* `encase-013` - `encase` 0.13 trait implementations for `glam` types.
* `float_eq` - traits and macros for comparing float types using various tolerances.
* `libm` - uses `libm` math functions instead of `std`
* `mint` - **Deprecated.** Alias for the `mint-05` feature, will be removed in the
  next major release.
* `mint-05` - `mint` 0.5 for interoperating with other 3D math libraries.
* `rand` - **Deprecated.** Alias for the `rand-010` feature, will be removed in the
  next major release.
* `rand-010` - `rand` 0.10 `Distribution` implementations for all `glam` types.
* `rkyv` - **Deprecated.** The current implementation is unsound and will be removed in the next
  major release. Use `rkyv-08` instead.
* `rkyv-08` - `rkyv` 0.8 `Archive`, `Serialize` and `Deserialize` implementations for all
  `glam` types, archiving to `glam::rkyv_08` types instead of the native type.
* `bytecheck` - enables `rkyv`'s archive validation; only has an effect when an `rkyv`
  feature is enabled
* `serde` - implementations of `Serialize` and `Deserialize` for all `glam`
  types. Note that serialization should work between builds of `glam` with and without SIMD enabled
* `speedy` - **Deprecated.** Alias for the `speedy-08` feature, will be removed in
  the next major release.
* `speedy-08` - `speedy` 0.8 implementations of `Readable` and `Writable` for all
  `glam` types.
* `zerocopy` - **Deprecated.** Alias for the `zerocopy-08` feature, will be removed in
  the next major release.
* `zerocopy-08` - `zerocopy` 0.8 implementations of zerocopy traits for safe transmutes.

## Minimum Supported Rust Version (MSRV)

The minimum supported version of Rust is `1.68.2`.

Raising the MSRV is treated as a non-breaking change, following Cargo's [semver guidance].

`glam` itself and all of its features are expected to build with the MSRV unless otherwise
documented. Optional dependencies are exempt, per Cargo's [support expectations]: they are not
required to build with `glam`'s MSRV, so a feature that enables one may require a newer toolchain
than `glam` itself.

[semver guidance]: https://doc.rust-lang.org/cargo/reference/semver.html#env-new-rust
[support expectations]: https://doc.rust-lang.org/cargo/reference/rust-version.html#support-expectations

## Modules

### [`glam`](glam.md)

*15 modules*

### [`bool::bvec2`](bool/bvec2.md)

*1 function, 1 struct*

### [`bool::bvec3`](bool/bvec3.md)

*1 function, 1 struct*

### [`bool::bvec4`](bool/bvec4.md)

*1 function, 1 struct*

### [`bool::sse2::bvec3a`](bool/sse2/bvec3a.md)

*1 function, 1 struct*

### [`bool::sse2::bvec4a`](bool/sse2/bvec4a.md)

*1 function, 1 struct*

### [`camera`](camera.md)

*2 modules*

### [`camera::lh`](camera/lh.md)

*2 modules*

### [`camera::lh::proj`](camera/lh/proj.md)

*3 modules*

### [`camera::lh::proj::directx`](camera/lh/proj/directx.md)

*5 functions*

### [`camera::lh::proj::opengl`](camera/lh/proj/opengl.md)

*3 functions*

### [`camera::lh::proj::vulkan`](camera/lh/proj/vulkan.md)

*5 functions*

### [`camera::lh::view`](camera/lh/view.md)

*12 functions*

### [`camera::rh`](camera/rh.md)

*2 modules*

### [`camera::rh::proj`](camera/rh/proj.md)

*3 modules*

### [`camera::rh::proj::directx`](camera/rh/proj/directx.md)

*5 functions*

### [`camera::rh::proj::opengl`](camera/rh/proj/opengl.md)

*3 functions*

### [`camera::rh::proj::vulkan`](camera/rh/proj/vulkan.md)

*5 functions*

### [`camera::rh::view`](camera/rh/view.md)

*12 functions*

### [`dcamera`](dcamera.md)

*2 modules*

### [`dcamera::lh`](dcamera/lh.md)

*2 modules*

### [`dcamera::lh::proj`](dcamera/lh/proj.md)

*3 modules*

### [`dcamera::lh::proj::directx`](dcamera/lh/proj/directx.md)

*5 functions*

### [`dcamera::lh::proj::opengl`](dcamera/lh/proj/opengl.md)

*3 functions*

### [`dcamera::lh::proj::vulkan`](dcamera/lh/proj/vulkan.md)

*5 functions*

### [`dcamera::lh::view`](dcamera/lh/view.md)

*8 functions*

### [`dcamera::rh`](dcamera/rh.md)

*2 modules*

### [`dcamera::rh::proj`](dcamera/rh/proj.md)

*3 modules*

### [`dcamera::rh::proj::directx`](dcamera/rh/proj/directx.md)

*5 functions*

### [`dcamera::rh::proj::opengl`](dcamera/rh/proj/opengl.md)

*3 functions*

### [`dcamera::rh::proj::vulkan`](dcamera/rh/proj/vulkan.md)

*5 functions*

### [`dcamera::rh::view`](dcamera/rh/view.md)

*8 functions*

### [`euler`](euler.md)

*1 enum*

### [`f32::affine2`](f32/affine2.md)

*1 struct*

### [`f32::affine2::Affine2`](f32/affine2/Affine2.md)

*1 function*

### [`f32::affine3`](f32/affine3.md)

*1 struct*

### [`f32::affine3::Affine3`](f32/affine3/Affine3.md)

*1 function*

### [`f32::affine3a`](f32/affine3a.md)

*1 struct*

### [`f32::affine3a::Affine3A`](f32/affine3a/Affine3A.md)

*2 functions*

### [`f32::mat3`](f32/mat3.md)

*1 function, 1 struct*

### [`f32::mat3::Mat3`](f32/mat3/Mat3.md)

*25 functions*

### [`f32::sse2::mat2`](f32/sse2/mat2.md)

*1 function, 1 struct*

### [`f32::sse2::mat2::Mat2`](f32/sse2/mat2/Mat2.md)

*13 functions*

### [`f32::sse2::mat3a`](f32/sse2/mat3a.md)

*1 function, 1 struct*

### [`f32::sse2::mat3a::Mat3A`](f32/sse2/mat3a/Mat3A.md)

*25 functions*

### [`f32::sse2::mat4`](f32/sse2/mat4.md)

*1 function, 1 struct*

### [`f32::sse2::mat4::Mat4`](f32/sse2/mat4/Mat4.md)

*21 functions*

### [`f32::sse2::quat`](f32/sse2/quat.md)

*1 function, 1 struct*

### [`f32::sse2::quat::Quat`](f32/sse2/quat/Quat.md)

*2 functions*

### [`f32::sse2::vec3a`](f32/sse2/vec3a.md)

*1 function, 1 struct*

### [`f32::sse2::vec3a::Vec3A`](f32/sse2/vec3a/Vec3A.md)

*9 functions*

### [`f32::sse2::vec4`](f32/sse2/vec4.md)

*1 function, 1 struct*

### [`f32::sse2::vec4::Vec4`](f32/sse2/vec4/Vec4.md)

*4 functions*

### [`f32::vec2`](f32/vec2.md)

*1 function, 1 struct*

### [`f32::vec2::Vec2`](f32/vec2/Vec2.md)

*7 functions*

### [`f32::vec3`](f32/vec3.md)

*1 function, 1 struct*

### [`f32::vec3::Vec3`](f32/vec3/Vec3.md)

*7 functions*

### [`f64::daffine2`](f64/daffine2.md)

*1 struct*

### [`f64::daffine2::DAffine2`](f64/daffine2/DAffine2.md)

*1 function*

### [`f64::daffine3`](f64/daffine3.md)

*1 struct*

### [`f64::daffine3::DAffine3`](f64/daffine3/DAffine3.md)

*1 function*

### [`f64::dmat2`](f64/dmat2.md)

*1 function, 1 struct*

### [`f64::dmat2::DMat2`](f64/dmat2/DMat2.md)

*13 functions*

### [`f64::dmat3`](f64/dmat3.md)

*1 function, 1 struct*

### [`f64::dmat3::DMat3`](f64/dmat3/DMat3.md)

*25 functions*

### [`f64::dmat4`](f64/dmat4.md)

*1 function, 1 struct*

### [`f64::dmat4::DMat4`](f64/dmat4/DMat4.md)

*20 functions*

### [`f64::dquat`](f64/dquat.md)

*1 function, 1 struct*

### [`f64::dquat::DQuat`](f64/dquat/DQuat.md)

*2 functions*

### [`f64::dvec2`](f64/dvec2.md)

*1 function, 1 struct*

### [`f64::dvec2::DVec2`](f64/dvec2/DVec2.md)

*7 functions*

### [`f64::dvec3`](f64/dvec3.md)

*1 function, 1 struct*

### [`f64::dvec3::DVec3`](f64/dvec3/DVec3.md)

*7 functions*

### [`f64::dvec4`](f64/dvec4.md)

*1 function, 1 struct*

### [`f64::dvec4::DVec4`](f64/dvec4/DVec4.md)

*4 functions*

### [`features::impl_rand_010`](features/impl_rand_010.md)

*3 structs*

### [`float`](float.md)

*1 trait*

### [`i16::i16vec2`](i16/i16vec2.md)

*1 function, 1 struct*

### [`i16::i16vec2::I16Vec2`](i16/i16vec2/I16Vec2.md)

*1 function*

### [`i16::i16vec3`](i16/i16vec3.md)

*1 function, 1 struct*

### [`i16::i16vec3::I16Vec3`](i16/i16vec3/I16Vec3.md)

*1 function*

### [`i16::i16vec4`](i16/i16vec4.md)

*1 function, 1 struct*

### [`i16::i16vec4::I16Vec4`](i16/i16vec4/I16Vec4.md)

*1 function*

### [`i32::ivec2`](i32/ivec2.md)

*1 function, 1 struct*

### [`i32::ivec2::IVec2`](i32/ivec2/IVec2.md)

*1 function*

### [`i32::ivec3`](i32/ivec3.md)

*1 function, 1 struct*

### [`i32::ivec3::IVec3`](i32/ivec3/IVec3.md)

*1 function*

### [`i32::ivec4`](i32/ivec4.md)

*1 function, 1 struct*

### [`i32::ivec4::IVec4`](i32/ivec4/IVec4.md)

*1 function*

### [`i64::i64vec2`](i64/i64vec2.md)

*1 function, 1 struct*

### [`i64::i64vec2::I64Vec2`](i64/i64vec2/I64Vec2.md)

*1 function*

### [`i64::i64vec3`](i64/i64vec3.md)

*1 function, 1 struct*

### [`i64::i64vec3::I64Vec3`](i64/i64vec3/I64Vec3.md)

*1 function*

### [`i64::i64vec4`](i64/i64vec4.md)

*1 function, 1 struct*

### [`i64::i64vec4::I64Vec4`](i64/i64vec4/I64Vec4.md)

*1 function*

### [`i8::i8vec2`](i8/i8vec2.md)

*1 function, 1 struct*

### [`i8::i8vec2::I8Vec2`](i8/i8vec2/I8Vec2.md)

*1 function*

### [`i8::i8vec3`](i8/i8vec3.md)

*1 function, 1 struct*

### [`i8::i8vec3::I8Vec3`](i8/i8vec3/I8Vec3.md)

*1 function*

### [`i8::i8vec4`](i8/i8vec4.md)

*1 function, 1 struct*

### [`i8::i8vec4::I8Vec4`](i8/i8vec4/I8Vec4.md)

*1 function*

### [`swizzles::vec_traits`](swizzles/vec_traits.md)

*3 traits*

### [`u16::u16vec2`](u16/u16vec2.md)

*1 function, 1 struct*

### [`u16::u16vec2::U16Vec2`](u16/u16vec2/U16Vec2.md)

*1 function*

### [`u16::u16vec3`](u16/u16vec3.md)

*1 function, 1 struct*

### [`u16::u16vec3::U16Vec3`](u16/u16vec3/U16Vec3.md)

*1 function*

### [`u16::u16vec4`](u16/u16vec4.md)

*1 function, 1 struct*

### [`u16::u16vec4::U16Vec4`](u16/u16vec4/U16Vec4.md)

*1 function*

### [`u32::uvec2`](u32/uvec2.md)

*1 function, 1 struct*

### [`u32::uvec2::UVec2`](u32/uvec2/UVec2.md)

*1 function*

### [`u32::uvec3`](u32/uvec3.md)

*1 function, 1 struct*

### [`u32::uvec3::UVec3`](u32/uvec3/UVec3.md)

*1 function*

### [`u32::uvec4`](u32/uvec4.md)

*1 function, 1 struct*

### [`u32::uvec4::UVec4`](u32/uvec4/UVec4.md)

*1 function*

### [`u64::u64vec2`](u64/u64vec2.md)

*1 function, 1 struct*

### [`u64::u64vec2::U64Vec2`](u64/u64vec2/U64Vec2.md)

*1 function*

### [`u64::u64vec3`](u64/u64vec3.md)

*1 function, 1 struct*

### [`u64::u64vec3::U64Vec3`](u64/u64vec3/U64Vec3.md)

*1 function*

### [`u64::u64vec4`](u64/u64vec4.md)

*1 function, 1 struct*

### [`u64::u64vec4::U64Vec4`](u64/u64vec4/U64Vec4.md)

*1 function*

### [`u8::u8vec2`](u8/u8vec2.md)

*1 function, 1 struct*

### [`u8::u8vec2::U8Vec2`](u8/u8vec2/U8Vec2.md)

*1 function*

### [`u8::u8vec3`](u8/u8vec3.md)

*1 function, 1 struct*

### [`u8::u8vec3::U8Vec3`](u8/u8vec3/U8Vec3.md)

*1 function*

### [`u8::u8vec4`](u8/u8vec4.md)

*1 function, 1 struct*

### [`u8::u8vec4::U8Vec4`](u8/u8vec4/U8Vec4.md)

*1 function*

