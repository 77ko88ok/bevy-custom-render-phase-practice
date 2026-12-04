**bevy_render > render_resource > texture**

# Module: render_resource::texture

## Contents

**Structs**

- [`DefaultImageSampler`](#defaultimagesampler) - A rendering resource for the default image sampler which is set during renderer
- [`DefaultImageSamplerDescriptor`](#defaultimagesamplerdescriptor) - Stores the [`ImageSamplerDescriptor`] used to create the [`DefaultImageSampler`].
- [`Sampler`](#sampler) - A Sampler defines how a pipeline will sample from a [`TextureView`].
- [`SamplerId`](#samplerid) - Globally unique 32-bit id, guaranteed via atomics on a static global.
- [`SurfaceTexture`](#surfacetexture)
- [`Texture`](#texture) - A GPU-accessible texture.
- [`TextureId`](#textureid) - Globally unique 32-bit id, guaranteed via atomics on a static global.
- [`TextureView`](#textureview) - Describes a [`Texture`] with its associated metadata required by a pipeline or [`BindGroup`](super::BindGroup).
- [`TextureViewId`](#textureviewid) - Globally unique 32-bit id, guaranteed via atomics on a static global.

---

## bevy_render::render_resource::texture::DefaultImageSampler

*Struct*

A rendering resource for the default image sampler which is set during renderer
initialization.

The [`ImagePlugin`](bevy_image::ImagePlugin) can be set during app initialization to change the default
image sampler.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **FromWorld**
  - `fn from_world(world: & mut World) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::render_resource::texture::DefaultImageSamplerDescriptor

*Struct*

Stores the [`ImageSamplerDescriptor`] used to create the [`DefaultImageSampler`].

This is kept as a resource so that [`DefaultImageSampler`] can be recreated on GPU device recovery.

**Tuple Struct**: `(bevy_image::ImageSamplerDescriptor)`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::render_resource::texture::Sampler

*Struct*

A Sampler defines how a pipeline will sample from a [`TextureView`].
They define image filters (including anisotropy) and address (wrapping) modes, among other things.

May be converted from and dereferences to a wgpu [`Sampler`](wgpu::Sampler).
Can be created via [`RenderDevice::create_sampler`](crate::renderer::RenderDevice::create_sampler).

**Methods:**

- `fn id(self: &Self) -> SamplerId` - Returns the [`SamplerId`].

**Trait Implementations:**

- **From**
  - `fn from(value: wgpu::Sampler) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_resource::texture::SamplerId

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



## bevy_render::render_resource::texture::SurfaceTexture

*Struct*

**Methods:**

- `fn present(self: Self, render_queue: &RenderQueue)`

**Trait Implementations:**

- **From**
  - `fn from(value: wgpu::SurfaceTexture) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_render::render_resource::texture::Texture

*Struct*

A GPU-accessible texture.

May be converted from and dereferences to a wgpu [`Texture`](wgpu::Texture).
Can be created via [`RenderDevice::create_texture`](crate::renderer::RenderDevice::create_texture).

Other options for storing GPU-accessible data are:
* [`BufferVec`](crate::render_resource::BufferVec)
* [`DynamicStorageBuffer`](crate::render_resource::DynamicStorageBuffer)
* [`DynamicUniformBuffer`](crate::render_resource::DynamicUniformBuffer)
* [`GpuArrayBuffer`](crate::render_resource::GpuArrayBuffer)
* [`RawBufferVec`](crate::render_resource::RawBufferVec)
* [`StorageBuffer`](crate::render_resource::StorageBuffer)
* [`UniformBuffer`](crate::render_resource::UniformBuffer)

**Methods:**

- `fn id(self: &Self) -> TextureId` - Returns the [`TextureId`].
- `fn create_view(self: &Self, desc: &wgpu::TextureViewDescriptor) -> TextureView` - Creates a view of this texture.

**Trait Implementations:**

- **From**
  - `fn from(value: wgpu::Texture) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_resource::texture::TextureId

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



## bevy_render::render_resource::texture::TextureView

*Struct*

Describes a [`Texture`] with its associated metadata required by a pipeline or [`BindGroup`](super::BindGroup).

**Methods:**

- `fn id(self: &Self) -> TextureViewId` - Returns the [`TextureViewId`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: wgpu::TextureView) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::render_resource::texture::TextureViewId

*Struct*

Globally unique 32-bit id, guaranteed via atomics on a static global.

Note that this means the id space is process-wide, as such it may potentially be exhausted
by a combination of long-running processes and multiple bevy `World`s, at which point we panic.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Creates a new id via fetch_add atomic on a static global.

**Traits:** Eq, Copy

**Trait Implementations:**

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
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(value: ::core::num::NonZero<u32>) -> Self`



