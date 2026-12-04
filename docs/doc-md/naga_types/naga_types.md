**naga_types**

# Module: naga_types

## Contents

**Modules**

- [`glsl`](#glsl)
- [`hlsl`](#hlsl)
- [`msl`](#msl)
- [`spv`](#spv)

**Macros**

- [`link_to_wgc_docs`](#link_to_wgc_docs) - Create a Markdown link definition referring to the `wgpu_core` crate.
- [`link_to_wgpu_docs`](#link_to_wgpu_docs) - Create a Markdown link definition referring to the `wgpu` crate.
- [`link_to_wgpu_item`](#link_to_wgpu_item) - Create a Markdown link definition referring to an item in the `wgpu` crate.

**Structs**

- [`ResourceBinding`](#resourcebinding) - Pipeline binding information for global resources.
- [`TaskDispatchLimits`](#taskdispatchlimits)

**Enums**

- [`ShaderStage`](#shaderstage) - Stage of the programmable pipeline.
- [`VertexFormat`](#vertexformat) - Corresponds to [WebGPU `GPUVertexFormat`](

**Type Aliases**

- [`FastHashMap`](#fasthashmap) - Hash map that is faster but not resilient to DoS attacks.
- [`FastHashSet`](#fasthashset) - Hash set that is faster but not resilient to DoS attacks.
- [`FastIndexMap`](#fastindexmap) - Insertion-order-preserving hash map (`IndexMap<K, V>`), but with the same
- [`FastIndexSet`](#fastindexset) - Insertion-order-preserving hash set (`IndexSet<K>`), but with the same

---

## naga_types::FastHashMap

*Type Alias*: `hashbrown::HashMap<K, T, core::hash::BuildHasherDefault<rustc_hash::FxHasher>>`

Hash map that is faster but not resilient to DoS attacks.
(Similar to rustc_hash::FxHashMap but using hashbrown::HashMap instead of alloc::collections::HashMap.)
To construct a new instance: `FastHashMap::default()`



## naga_types::FastHashSet

*Type Alias*: `hashbrown::HashSet<K, core::hash::BuildHasherDefault<rustc_hash::FxHasher>>`

Hash set that is faster but not resilient to DoS attacks.
(Similar to rustc_hash::FxHashSet but using hashbrown::HashSet instead of alloc::collections::HashMap.)



## naga_types::FastIndexMap

*Type Alias*: `indexmap::IndexMap<K, V, core::hash::BuildHasherDefault<rustc_hash::FxHasher>>`

Insertion-order-preserving hash map (`IndexMap<K, V>`), but with the same
hasher as `FastHashMap<K, V>` (faster but not resilient to DoS attacks).



## naga_types::FastIndexSet

*Type Alias*: `indexmap::IndexSet<K, core::hash::BuildHasherDefault<rustc_hash::FxHasher>>`

Insertion-order-preserving hash set (`IndexSet<K>`), but with the same
hasher as `FastHashSet<K>` (faster but not resilient to DoS attacks).



## naga_types::ResourceBinding

*Struct*

Pipeline binding information for global resources.

**Fields:**
- `group: u32` - The bind group index.
- `binding: u32` - Binding number within the group.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga_types::ShaderStage

*Enum*

Stage of the programmable pipeline.

**Variants:**
- `Vertex` - A vertex shader, in a render pipeline.
- `Task` - A task shader, in a mesh render pipeline.
- `Mesh` - A mesh shader, in a mesh render pipeline.
- `Fragment` - A fragment shader, in a render pipeline.
- `Compute` - Compute pipeline shader.
- `RayGeneration` - A ray generation shader, in a ray tracing pipeline.
- `Miss` - A miss shader, in a ray tracing pipeline.
- `AnyHit` - A any hit shader, in a ray tracing pipeline.
- `ClosestHit` - A closest hit shader, in a ray tracing pipeline.

**Methods:**

- `fn compute_like(self: Self) -> bool`
- `fn mesh_like(self: Self) -> bool` - Mesh or task shader

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga_types::TaskDispatchLimits

*Struct*

**Fields:**
- `max_mesh_workgroups_per_dim: u32`
- `max_mesh_workgroups_total: u32`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga_types::VertexFormat

*Enum*

Corresponds to [WebGPU `GPUVertexFormat`](
https://gpuweb.github.io/gpuweb/#enumdef-gpuvertexformat).

**Variants:**
- `Uint8` - One unsigned byte (u8). `u32` in shaders.
- `Uint8x2` - Two unsigned bytes (u8). `vec2<u32>` in shaders.
- `Uint8x4` - Four unsigned bytes (u8). `vec4<u32>` in shaders.
- `Sint8` - One signed byte (i8). `i32` in shaders.
- `Sint8x2` - Two signed bytes (i8). `vec2<i32>` in shaders.
- `Sint8x4` - Four signed bytes (i8). `vec4<i32>` in shaders.
- `Unorm8` - One unsigned byte (u8). [0, 255] converted to float [0, 1] `f32` in shaders.
- `Unorm8x2` - Two unsigned bytes (u8). [0, 255] converted to float [0, 1] `vec2<f32>` in shaders.
- `Unorm8x4` - Four unsigned bytes (u8). [0, 255] converted to float [0, 1] `vec4<f32>` in shaders.
- `Snorm8` - One signed byte (i8). [&minus;127, 127] converted to float [&minus;1, 1] `f32` in shaders.
- `Snorm8x2` - Two signed bytes (i8). [&minus;127, 127] converted to float [&minus;1, 1] `vec2<f32>` in shaders.
- `Snorm8x4` - Four signed bytes (i8). [&minus;127, 127] converted to float [&minus;1, 1] `vec4<f32>` in shaders.
- `Uint16` - One unsigned short (u16). `u32` in shaders.
- `Uint16x2` - Two unsigned shorts (u16). `vec2<u32>` in shaders.
- `Uint16x4` - Four unsigned shorts (u16). `vec4<u32>` in shaders.
- `Sint16` - One signed short (i16). `i32` in shaders.
- `Sint16x2` - Two signed shorts (i16). `vec2<i32>` in shaders.
- `Sint16x4` - Four signed shorts (i16). `vec4<i32>` in shaders.
- `Unorm16` - One unsigned short (u16). [0, 65535] converted to float [0, 1] `f32` in shaders.
- `Unorm16x2` - Two unsigned shorts (u16). [0, 65535] converted to float [0, 1] `vec2<f32>` in shaders.
- `Unorm16x4` - Four unsigned shorts (u16). [0, 65535] converted to float [0, 1] `vec4<f32>` in shaders.
- `Snorm16` - One signed short (i16). [&minus;32767, 32767] converted to float [&minus;1, 1] `f32` in shaders.
- `Snorm16x2` - Two signed shorts (i16). [&minus;32767, 32767] converted to float [&minus;1, 1] `vec2<f32>` in shaders.
- `Snorm16x4` - Four signed shorts (i16). [&minus;32767, 32767] converted to float [&minus;1, 1] `vec4<f32>` in shaders.
- `Float16` - One half-precision float (no Rust equiv). `f32` in shaders.
- `Float16x2` - Two half-precision floats (no Rust equiv). `vec2<f32>` in shaders.
- `Float16x4` - Four half-precision floats (no Rust equiv). `vec4<f32>` in shaders.
- `Float32` - One single-precision float (f32). `f32` in shaders.
- `Float32x2` - Two single-precision floats (f32). `vec2<f32>` in shaders.
- `Float32x3` - Three single-precision floats (f32). `vec3<f32>` in shaders.
- `Float32x4` - Four single-precision floats (f32). `vec4<f32>` in shaders.
- `Uint32` - One unsigned int (u32). `u32` in shaders.
- `Uint32x2` - Two unsigned ints (u32). `vec2<u32>` in shaders.
- `Uint32x3` - Three unsigned ints (u32). `vec3<u32>` in shaders.
- `Uint32x4` - Four unsigned ints (u32). `vec4<u32>` in shaders.
- `Sint32` - One signed int (i32). `i32` in shaders.
- `Sint32x2` - Two signed ints (i32). `vec2<i32>` in shaders.
- `Sint32x3` - Three signed ints (i32). `vec3<i32>` in shaders.
- `Sint32x4` - Four signed ints (i32). `vec4<i32>` in shaders.
- `Float64` - One double-precision float (f64). `f32` in shaders. Requires [`Features::VERTEX_ATTRIBUTE_64BIT`].
- `Float64x2` - Two double-precision floats (f64). `vec2<f32>` in shaders. Requires [`Features::VERTEX_ATTRIBUTE_64BIT`].
- `Float64x3` - Three double-precision floats (f64). `vec3<f32>` in shaders. Requires [`Features::VERTEX_ATTRIBUTE_64BIT`].
- `Float64x4` - Four double-precision floats (f64). `vec4<f32>` in shaders. Requires [`Features::VERTEX_ATTRIBUTE_64BIT`].
- `Unorm10_10_10_2` - Three unsigned 10-bit integers and one 2-bit integer, packed into a 32-bit integer (u32). [0, 1023] and [0, 3] converted to float [0, 1] `vec4<f32>` in shaders.
- `Unorm8x4Bgra` - Four unsigned 8-bit integers (u8) in BGRA. [0, 255] converted to float [0, 1] `vec4<f32>` RGBA in shaders.

**Methods:**

- `fn size(self: &Self) -> u64` - Returns the byte size of the format.
- `fn min_acceleration_structure_vertex_stride(self: &Self) -> u64` - Returns the size read by an acceleration structure build of the vertex format. This is
- `fn acceleration_structure_stride_alignment(self: &Self) -> u64` - Returns the alignment required for `wgpu::BlasTriangleGeometry::vertex_stride`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## Module: glsl



## Module: hlsl



## naga_types::link_to_wgc_docs

*Declarative Macro*

Create a Markdown link definition referring to the `wgpu_core` crate.

This macro should be used inside a `#[doc = ...]` attribute.
See [`link_to_wgpu_docs`] for more details.

```rust
macro_rules! link_to_wgc_docs {
    ([$reference:expr]: $url_path:expr) => { ... };
    (../ [$reference:expr]: $url_path:expr) => { ... };
}
```



## naga_types::link_to_wgpu_docs

*Declarative Macro*

Create a Markdown link definition referring to the `wgpu` crate.

This macro should be used inside a `#[doc = ...]` attribute.
The two arguments should be string literals or macros that expand to string literals.
If the module in which the item using this macro is located is not the crate root,
use the `../` syntax.

We cannot simply use rustdoc links to `wgpu` because it is one of our dependents.
This link adapts to work in locally generated documentation (`cargo doc`) by default,
and work with `docs.rs` URL structure when building for `docs.rs`.

Note: This macro cannot be used outside this crate, because `cfg(docsrs)` will not apply.

```rust
macro_rules! link_to_wgpu_docs {
    ([$reference:expr]: $url_path:expr) => { ... };
    (../ [$reference:expr]: $url_path:expr) => { ... };
}
```



## naga_types::link_to_wgpu_item

*Declarative Macro*

Create a Markdown link definition referring to an item in the `wgpu` crate.

This macro should be used inside a `#[doc = ...]` attribute.
See [`link_to_wgpu_docs`] for more details.

```rust
macro_rules! link_to_wgpu_item {
    ($kind:ident $name:ident) => { ... };
}
```



## Module: msl



## Module: spv



