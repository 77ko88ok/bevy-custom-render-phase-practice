**bevy_render > texture > fallback_image**

# Module: texture::fallback_image

## Contents

**Structs**

- [`FallbackImage`](#fallbackimage) - A [`RenderApp`](crate::RenderApp) resource that contains the default "fallback image",
- [`FallbackImageCubemap`](#fallbackimagecubemap) - A [`RenderApp`](crate::RenderApp) resource that contains a "cubemap fallback image",
- [`FallbackImageFormatMsaaCache`](#fallbackimageformatmsaacache) - A Cache of fallback textures that uses the sample count and `TextureFormat` as a key
- [`FallbackImageMsaa`](#fallbackimagemsaa)
- [`FallbackImageZero`](#fallbackimagezero) - A [`RenderApp`](crate::RenderApp) resource that contains a _zero-filled_ "fallback image",

---

## bevy_render::texture::fallback_image::FallbackImage

*Struct*

A [`RenderApp`](crate::RenderApp) resource that contains the default "fallback image",
which can be used in situations where an image was not explicitly defined. The most common
use case is [`AsBindGroup`] implementations (such as materials) that support optional textures.

Defaults to a 1x1 fully opaque white texture, (1.0, 1.0, 1.0, 1.0) which makes multiplying
it with other colors a no-op.

**Fields:**
- `d1: crate::GpuImage` - Fallback image for [`TextureViewDimension::D1`].
- `d2: crate::GpuImage` - Fallback image for [`TextureViewDimension::D2`].
- `d2_array: crate::GpuImage` - Fallback image for [`TextureViewDimension::D2Array`].
- `cube: crate::GpuImage` - Fallback image for [`TextureViewDimension::Cube`].
- `cube_array: crate::GpuImage` - Fallback image for [`TextureViewDimension::CubeArray`].
- `d3: crate::GpuImage` - Fallback image for [`TextureViewDimension::D3`].

**Methods:**

- `fn get(self: &Self, texture_dimension: TextureViewDimension) -> &GpuImage` - Returns the appropriate fallback image for the given texture dimension.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut bevy_ecs::prelude::World) -> Self`



## bevy_render::texture::fallback_image::FallbackImageCubemap

*Struct*

A [`RenderApp`](crate::RenderApp) resource that contains a "cubemap fallback image",
which can be used in situations where an image was not explicitly defined. The most common
use case is [`AsBindGroup`] implementations (such as materials) that support optional textures.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut bevy_ecs::prelude::World) -> Self`



## bevy_render::texture::fallback_image::FallbackImageFormatMsaaCache

*Struct*

A Cache of fallback textures that uses the sample count and `TextureFormat` as a key

# WARNING
Images using MSAA with sample count > 1 are not initialized with data, therefore,
you shouldn't sample them before writing data to them first.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



## bevy_render::texture::fallback_image::FallbackImageMsaa

*Struct*

**Generic Parameters:**
- 'w

**Methods:**

- `fn image_for_samplecount(self: & mut Self, sample_count: u32, format: TextureFormat) -> &GpuImage`

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_render::texture::fallback_image::FallbackImageZero

*Struct*

A [`RenderApp`](crate::RenderApp) resource that contains a _zero-filled_ "fallback image",
which can be used in place of [`FallbackImage`], when a fully transparent or black fallback
is required instead of fully opaque white.

Defaults to a 1x1 fully transparent black texture, (0.0, 0.0, 0.0, 0.0) which makes adding
or alpha-blending it to other colors a no-op.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromWorld**
  - `fn from_world(world: & mut bevy_ecs::prelude::World) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



