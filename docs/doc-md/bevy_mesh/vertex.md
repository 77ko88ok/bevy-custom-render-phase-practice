**bevy_mesh > vertex**

# Module: vertex

## Contents

**Structs**

- [`MeshVertexAttribute`](#meshvertexattribute)
- [`MeshVertexAttributeId`](#meshvertexattributeid)
- [`MeshVertexBufferLayout`](#meshvertexbufferlayout)
- [`MeshVertexBufferLayoutRef`](#meshvertexbufferlayoutref) - Describes the layout of the mesh vertices in GPU memory.
- [`MeshVertexBufferLayouts`](#meshvertexbufferlayouts) - Stores the single copy of each mesh vertex buffer layout.
- [`MissingVertexAttributeError`](#missingvertexattributeerror)
- [`VertexAttributeDescriptor`](#vertexattributedescriptor)
- [`VertexBufferLayout`](#vertexbufferlayout) - Describes how the vertex buffer is interpreted.

**Enums**

- [`AttributeQuantization`](#attributequantization) - Vertex format that can be quantized from Float32.
- [`VertexAttributeValues`](#vertexattributevalues) - Contains an array where each entry describes a property of a single vertex.

**Functions**

- [`octahedral_decode_signed`](#octahedral_decode_signed) - Decode octahedral coordinates to normals or unit direction vectors. Input is [-1, 1].
- [`octahedral_decode_tangent`](#octahedral_decode_tangent) - Decode tangent vectors from octahedral coordinates and return the sign. Input is [-1, 1]. The y component should have been mapped to always be positive and then encoded the sign.
- [`octahedral_encode_signed`](#octahedral_encode_signed) - Encode normals or unit direction vectors as octahedral coordinates with range [-1, 1]. Use [`octahedral_decode_signed`] to decode.
- [`octahedral_encode_tangent`](#octahedral_encode_tangent) - Encode tangent vectors as octahedral coordinates with range [-1, 1]. The sign is encoded in y component. Use [`octahedral_decode_tangent`] to decode.
- [`triangle_area_normal`](#triangle_area_normal) - Compute a vector whose direction is the normal of the triangle formed by
- [`triangle_normal`](#triangle_normal) - Compute the normal of a face made of three points: a, b, and c.

---

## bevy_mesh::vertex::AttributeQuantization

*Enum*

Vertex format that can be quantized from Float32.

**Variants:**
- `Unorm8`
- `Snorm8`
- `Unorm16`
- `Snorm16`
- `Float16`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## bevy_mesh::vertex::MeshVertexAttribute

*Struct*

**Fields:**
- `name: &'static str` - The friendly name of the vertex attribute
- `id: MeshVertexAttributeId` - The _unique_ id of the vertex attribute. This will also determine sort ordering
- `format: wgpu_types::VertexFormat` - The format of the vertex attribute.

**Methods:**

- `fn new(name: &'static str, id: u64, format: VertexFormat) -> Self`
- `fn at_shader_location(self: &Self, shader_location: u32) -> VertexAttributeDescriptor`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_mesh::vertex::MeshVertexAttributeId

*Struct*

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from(attribute: MeshVertexAttribute) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## bevy_mesh::vertex::MeshVertexBufferLayout

*Struct*

**Methods:**

- `fn new(attribute_ids: Vec<MeshVertexAttributeId>, layout: VertexBufferLayout, attribute_compression: MeshAttributeCompressionFlags) -> Self`
- `fn contains<impl Into<MeshVertexAttributeId>>(self: &Self, attribute_id: impl Trait) -> bool`
- `fn attribute_ids(self: &Self) -> &[MeshVertexAttributeId]`
- `fn layout(self: &Self) -> &VertexBufferLayout`
- `fn get_attribute_compression(self: &Self) -> MeshAttributeCompressionFlags`
- `fn get_layout(self: &Self, attribute_descriptors: &[VertexAttributeDescriptor]) -> Result<VertexBufferLayout, MissingVertexAttributeError>`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_mesh::vertex::MeshVertexBufferLayoutRef

*Struct*

Describes the layout of the mesh vertices in GPU memory.

At most one copy of a mesh vertex buffer layout ever exists in GPU memory at
once. Therefore, comparing these for equality requires only a single pointer
comparison, and this type's [`PartialEq`] and [`Hash`] implementations take
advantage of this. To that end, this type doesn't implement
[`bevy_derive::Deref`] or [`bevy_derive::DerefMut`] in order to reduce the
possibility of accidental deep comparisons, which would be needlessly
expensive.

**Tuple Struct**: `(alloc::sync::Arc<MeshVertexBufferLayout>)`

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_mesh::vertex::MeshVertexBufferLayouts

*Struct*

Stores the single copy of each mesh vertex buffer layout.

**Tuple Struct**: `()`

**Methods:**

- `fn insert(self: & mut Self, layout: MeshVertexBufferLayout) -> MeshVertexBufferLayoutRef` - Inserts a new mesh vertex buffer layout in the store and returns a

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_mesh::vertex::MissingVertexAttributeError

*Struct*

**Fields:**
- `pipeline_type: Option<&'static str>`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_mesh::vertex::VertexAttributeDescriptor

*Struct*

**Fields:**
- `shader_location: u32`
- `id: MeshVertexAttributeId`

**Methods:**

- `fn new(shader_location: u32, id: MeshVertexAttributeId, name: &'static str) -> Self`



## bevy_mesh::vertex::VertexAttributeValues

*Enum*

Contains an array where each entry describes a property of a single vertex.
Matches the [`VertexFormats`](VertexFormat).

**Variants:**
- `Uint8(Vec<u8>)` - One unsigned byte (u8). `u32` in shaders.
- `Uint8x2(Vec<[u8; 2]>)` - Two unsigned bytes (u8). `vec2<u32>` in shaders.
- `Uint8x4(Vec<[u8; 4]>)` - Four unsigned bytes (u8). `vec4<u32>` in shaders.
- `Sint8(Vec<i8>)` - One signed byte (i8). `i32` in shaders.
- `Sint8x2(Vec<[i8; 2]>)` - Two signed bytes (i8). `vec2<i32>` in shaders.
- `Sint8x4(Vec<[i8; 4]>)` - Four signed bytes (i8). `vec4<i32>` in shaders.
- `Unorm8(Vec<u8>)` - One unsigned byte (u8). [0, 255] converted to float [0, 1] `f32` in shaders.
- `Unorm8x2(Vec<[u8; 2]>)` - Two unsigned bytes (u8). [0, 255] converted to float [0, 1] `vec2<f32>` in shaders.
- `Unorm8x4(Vec<[u8; 4]>)` - Four unsigned bytes (u8). [0, 255] converted to float [0, 1] `vec4<f32>` in shaders.
- `Snorm8(Vec<i8>)` - One signed byte (i8). [&minus;127, 127] converted to float [&minus;1, 1] `f32` in shaders.
- `Snorm8x2(Vec<[i8; 2]>)` - Two signed bytes (i8). [&minus;127, 127] converted to float [&minus;1, 1] `vec2<f32>` in shaders.
- `Snorm8x4(Vec<[i8; 4]>)` - Four signed bytes (i8). [&minus;127, 127] converted to float [&minus;1, 1] `vec4<f32>` in shaders.
- `Uint16(Vec<u16>)` - One unsigned short (u16). `u32` in shaders.
- `Uint16x2(Vec<[u16; 2]>)` - Two unsigned shorts (u16). `vec2<u32>` in shaders.
- `Uint16x4(Vec<[u16; 4]>)` - Four unsigned shorts (u16). `vec4<u32>` in shaders.
- `Sint16(Vec<i16>)` - One signed short (i16). `i32` in shaders.
- `Sint16x2(Vec<[i16; 2]>)` - Two signed shorts (i16). `vec2<i32>` in shaders.
- `Sint16x4(Vec<[i16; 4]>)` - Four signed shorts (i16). `vec4<i32>` in shaders.
- `Unorm16(Vec<u16>)` - One unsigned short (u16). [0, 65535] converted to float [0, 1] `f32` in shaders.
- `Unorm16x2(Vec<[u16; 2]>)` - Two unsigned shorts (u16). [0, 65535] converted to float [0, 1] `vec2<f32>` in shaders.
- `Unorm16x4(Vec<[u16; 4]>)` - Four unsigned shorts (u16). [0, 65535] converted to float [0, 1] `vec4<f32>` in shaders.
- `Snorm16(Vec<i16>)` - One signed short (i16). [&minus;32767, 32767] converted to float [&minus;1, 1] `f32` in shaders.
- `Snorm16x2(Vec<[i16; 2]>)` - Two signed shorts (i16). [&minus;32767, 32767] converted to float [&minus;1, 1] `vec2<f32>` in shaders.
- `Snorm16x4(Vec<[i16; 4]>)` - Four signed shorts (i16). [&minus;32767, 32767] converted to float [&minus;1, 1] `vec4<f32>` in shaders.
- `Float16(Vec<half::f16>)` - One half-precision float (no Rust equiv). `f32` in shaders.
- `Float16x2(Vec<[half::f16; 2]>)` - Two half-precision floats (no Rust equiv). `vec2<f32>` in shaders.
- `Float16x4(Vec<[half::f16; 4]>)` - Four half-precision floats (no Rust equiv). `vec4<f32>` in shaders.
- `Float32(Vec<f32>)` - One single-precision float (f32). `f32` in shaders.
- `Float32x2(Vec<[f32; 2]>)` - Two single-precision floats (f32). `vec2<f32>` in shaders.
- `Float32x3(Vec<[f32; 3]>)` - Three single-precision floats (f32). `vec3<f32>` in shaders.
- `Float32x4(Vec<[f32; 4]>)` - Four single-precision floats (f32). `vec4<f32>` in shaders.
- `Uint32(Vec<u32>)` - One unsigned int (u32). `u32` in shaders.
- `Uint32x2(Vec<[u32; 2]>)` - Two unsigned ints (u32). `vec2<u32>` in shaders.
- `Uint32x3(Vec<[u32; 3]>)` - Three unsigned ints (u32). `vec3<u32>` in shaders.
- `Uint32x4(Vec<[u32; 4]>)` - Four unsigned ints (u32). `vec4<u32>` in shaders.
- `Sint32(Vec<i32>)` - One signed int (i32). `i32` in shaders.
- `Sint32x2(Vec<[i32; 2]>)` - Two signed ints (i32). `vec2<i32>` in shaders.
- `Sint32x3(Vec<[i32; 3]>)` - Three signed ints (i32). `vec3<i32>` in shaders.
- `Sint32x4(Vec<[i32; 4]>)` - Four signed ints (i32). `vec4<i32>` in shaders.
- `Float64(Vec<f64>)` - One double-precision float (f64). `f32` in shaders. Requires [`wgpu_types::Features::VERTEX_ATTRIBUTE_64BIT`].
- `Float64x2(Vec<[f64; 2]>)` - Two double-precision floats (f64). `vec2<f32>` in shaders. Requires [`wgpu_types::Features::VERTEX_ATTRIBUTE_64BIT`].
- `Float64x3(Vec<[f64; 3]>)` - Three double-precision floats (f64). `vec3<f32>` in shaders. Requires [`wgpu_types::Features::VERTEX_ATTRIBUTE_64BIT`].
- `Float64x4(Vec<[f64; 4]>)` - Four double-precision floats (f64). `vec4<f32>` in shaders. Requires [`wgpu_types::Features::VERTEX_ATTRIBUTE_64BIT`].
- `Unorm10_10_10_2(Vec<u32>)` - Three unsigned 10-bit integers and one 2-bit integer, packed into a 32-bit integer (u32). [0, 1023] and [0, 3] converted to float [0, 1] `vec4<f32>` in shaders.
- `Unorm8x4Bgra(Vec<[u8; 4]>)` - Four unsigned 8-bit integers (u8) in BGRA. [0, 255] converted to float [0, 1] `vec4<f32>` RGBA in shaders.

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of vertices in this [`VertexAttributeValues`]. For a single
- `fn is_empty(self: &Self) -> bool` - Returns `true` if there are no vertices in this [`VertexAttributeValues`].
- `fn as_float3(self: &Self) -> Option<&[[f32; 3]]>` - Returns the values as float triples if possible.
- `fn get_bytes(self: &Self) -> &[u8]` - Flattens the [`VertexAttributeValues`] into a sequence of bytes. This is
- `fn enum_variant_index(self: &Self) -> usize`
- `fn enum_variant_name(self: &Self) -> &'static str`

**Trait Implementations:**

- **From**
  - `fn from(vec: Vec<UVec2>) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(vec: Vec<Vec3>) -> Self`
- **From**
  - `fn from(vec: Vec<Vec3A>) -> Self`
- **From**
  - `fn from(vec: Vec<[i32; 4]>) -> Self`
- **From**
  - `fn from(vec: Vec<IVec4>) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **From**
  - `fn from(vec: Vec<[i32; 2]>) -> Self`
- **From**
  - `fn from(vec: Vec<Vec2>) -> Self`
- **From**
  - `fn from(vec: Vec<IVec2>) -> Self`
- **From**
  - `fn from(vec: Vec<[u32; 3]>) -> Self`
- **From**
  - `fn from(vec: Vec<UVec3>) -> Self`
- **From**
  - `fn from(vec: Vec<[f32; 4]>) -> Self`
- **From**
  - `fn from(vec: Vec<Vec4>) -> Self`
- **From**
  - `fn from(vec: Vec<u32>) -> Self`
- **From**
  - `fn from(vec: Vec<f32>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(vec: Vec<[f32; 3]>) -> Self`
- **From**
  - `fn from(vec: Vec<[i32; 3]>) -> Self`
- **From**
  - `fn from(vec: Vec<IVec3>) -> Self`
- **From**
  - `fn from(vec: Vec<[u32; 4]>) -> Self`
- **From**
  - `fn from(vec: Vec<UVec4>) -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **From**
  - `fn from(vec: Vec<i32>) -> Self`
- **From**
  - `fn from(vec: Vec<[u32; 2]>) -> Self`
- **From**
  - `fn from(vec: Vec<[f32; 2]>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_mesh::vertex::VertexBufferLayout

*Struct*

Describes how the vertex buffer is interpreted.

**Fields:**
- `array_stride: wgpu_types::BufferAddress` - The stride, in bytes, between elements of this buffer.
- `step_mode: wgpu_types::VertexStepMode` - How often this vertex buffer is "stepped" forward.
- `attributes: Vec<wgpu_types::VertexAttribute>` - The list of attributes which comprise a single vertex.

**Methods:**

- `fn from_vertex_formats<T>(step_mode: VertexStepMode, vertex_formats: T) -> Self` - Creates a new densely packed [`VertexBufferLayout`] from an iterator of vertex formats.
- `fn offset_locations_by(self: Self, location: u32) -> Self` - Returns a [`VertexBufferLayout`] with the shader location of every attribute offset by

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_mesh::vertex::octahedral_decode_signed

*Function*

Decode octahedral coordinates to normals or unit direction vectors. Input is [-1, 1].

```rust
fn octahedral_decode_signed(v: bevy_math::Vec2) -> bevy_math::Vec3
```



## bevy_mesh::vertex::octahedral_decode_tangent

*Function*

Decode tangent vectors from octahedral coordinates and return the sign. Input is [-1, 1]. The y component should have been mapped to always be positive and then encoded the sign.

```rust
fn octahedral_decode_tangent(v: bevy_math::Vec2) -> (bevy_math::Vec3, f32)
```



## bevy_mesh::vertex::octahedral_encode_signed

*Function*

Encode normals or unit direction vectors as octahedral coordinates with range [-1, 1]. Use [`octahedral_decode_signed`] to decode.

```rust
fn octahedral_encode_signed(v: bevy_math::Vec3) -> bevy_math::Vec2
```



## bevy_mesh::vertex::octahedral_encode_tangent

*Function*

Encode tangent vectors as octahedral coordinates with range [-1, 1]. The sign is encoded in y component. Use [`octahedral_decode_tangent`] to decode.

```rust
fn octahedral_encode_tangent(v: bevy_math::Vec3, sign: f32) -> bevy_math::Vec2
```



## bevy_mesh::vertex::triangle_area_normal

*Function*

Compute a vector whose direction is the normal of the triangle formed by
points a, b, c, and whose magnitude is double the area of the triangle. This
is useful for computing smooth normals where the contributing normals are
proportionate to the areas of the triangles as [discussed
here](https://iquilezles.org/articles/normals/).

Question: Why double the area? Because the area of a triangle _A_ is
determined by this equation:

_A = |(b - a) x (c - a)| / 2_

By computing _2 A_ we avoid a division operation, and when calculating the
the sum of these vectors which are then normalized, a constant multiple has
no effect.

```rust
fn triangle_area_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3]
```



## bevy_mesh::vertex::triangle_normal

*Function*

Compute the normal of a face made of three points: a, b, and c.

```rust
fn triangle_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3]
```



