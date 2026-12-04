**bevy_render > render_resource > buffer**

# Module: render_resource::buffer

## Contents

**Structs**

- [`Buffer`](#buffer)
- [`BufferId`](#bufferid) - Globally unique 32-bit id, guaranteed via atomics on a static global.
- [`BufferSlice`](#bufferslice)

---

## bevy_render::render_resource::buffer::Buffer

*Struct*

**Methods:**

- `fn id(self: &Self) -> BufferId`
- `fn slice<impl RangeBounds<wgpu::BufferAddress>>(self: &Self, bounds: impl Trait) -> BufferSlice`
- `fn unmap(self: &Self)`

**Trait Implementations:**

- **From**
  - `fn from(value: wgpu::Buffer) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_resource::buffer::BufferId

*Struct*

Globally unique 32-bit id, guaranteed via atomics on a static global.

Note that this means the id space is process-wide, as such it may potentially be exhausted
by a combination of long-running processes and multiple bevy `World`s, at which point we panic.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new id via fetch_add atomic on a static global.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(value: ::core::num::NonZero<u32>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## bevy_render::render_resource::buffer::BufferSlice

*Struct*

**Generic Parameters:**
- 'a

**Methods:**

- `fn id(self: &Self) -> BufferId`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



