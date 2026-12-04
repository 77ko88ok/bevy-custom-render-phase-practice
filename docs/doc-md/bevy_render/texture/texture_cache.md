**bevy_render > texture > texture_cache**

# Module: texture::texture_cache

## Contents

**Structs**

- [`CachedTexture`](#cachedtexture) - A cached GPU [`Texture`] with corresponding [`TextureView`].
- [`TextureCache`](#texturecache) - This resource caches textures that are created repeatedly in the rendering process and

**Functions**

- [`update_texture_cache_system`](#update_texture_cache_system) - Updates the [`TextureCache`] to only retains recently used textures.

---

## bevy_render::texture::texture_cache::CachedTexture

*Struct*

A cached GPU [`Texture`] with corresponding [`TextureView`].

This is useful for textures that are created repeatedly (each frame) in the rendering process
to reduce the amount of GPU memory allocations.

**Fields:**
- `texture: crate::Texture`
- `default_view: crate::TextureView`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::texture::texture_cache::TextureCache

*Struct*

This resource caches textures that are created repeatedly in the rendering process and
are only required for one frame.

**Methods:**

- `fn get(self: & mut Self, render_device: &RenderDevice, descriptor: TextureDescriptor<'static>) -> CachedTexture` - Retrieves a texture that matches the `descriptor`. If no matching one is found a new
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the texture cache contains no textures.
- `fn update(self: & mut Self)` - Updates the cache and only retains recently used textures.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::texture::texture_cache::update_texture_cache_system

*Function*

Updates the [`TextureCache`] to only retains recently used textures.

```rust
fn update_texture_cache_system(texture_cache: bevy_ecs::prelude::ResMut<TextureCache>)
```



