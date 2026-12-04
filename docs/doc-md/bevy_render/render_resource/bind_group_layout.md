**bevy_render > render_resource > bind_group_layout**

# Module: render_resource::bind_group_layout

## Contents

**Structs**

- [`BindGroupLayout`](#bindgrouplayout) - Bind group layouts define the interface of resources (e.g. buffers, textures, samplers)
- [`BindGroupLayoutId`](#bindgrouplayoutid) - Globally unique 32-bit id, guaranteed via atomics on a static global.

---

## bevy_render::render_resource::bind_group_layout::BindGroupLayout

*Struct*

Bind group layouts define the interface of resources (e.g. buffers, textures, samplers)
for a shader. The actual resource binding is done via a [`BindGroup`](super::BindGroup).

This is a lightweight thread-safe wrapper around wgpu's own [`BindGroupLayout`](wgpu::BindGroupLayout),
which can be cloned as needed to workaround lifetime management issues. It may be converted
from and dereferences to wgpu's [`BindGroupLayout`](wgpu::BindGroupLayout).

Can be created via [`RenderDevice::create_bind_group_layout`](crate::renderer::RenderDevice::create_bind_group_layout).

**Methods:**

- `fn id(self: &Self) -> BindGroupLayoutId` - Returns the [`BindGroupLayoutId`] representing the unique ID of the bind group layout.
- `fn value(self: &Self) -> &wgpu::BindGroupLayout`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(value: wgpu::BindGroupLayout) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## bevy_render::render_resource::bind_group_layout::BindGroupLayoutId

*Struct*

Globally unique 32-bit id, guaranteed via atomics on a static global.

Note that this means the id space is process-wide, as such it may potentially be exhausted
by a combination of long-running processes and multiple bevy `World`s, at which point we panic.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new id via fetch_add atomic on a static global.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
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



