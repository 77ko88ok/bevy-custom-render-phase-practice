**bevy_sprite_render > tilemap_chunk > tilemap_chunk_material**

# Module: tilemap_chunk::tilemap_chunk_material

## Contents

**Structs**

- [`PackedTileData`](#packedtiledata) - Packed per-tile data for use in the `Rgba16Uint` tile data texture in `TilemapChunkMaterial`.
- [`TilemapChunkMaterial`](#tilemapchunkmaterial) - Material used for rendering tilemap chunks.
- [`TilemapChunkMaterialPlugin`](#tilemapchunkmaterialplugin) - Plugin that adds support for tilemap chunk materials.

**Functions**

- [`make_chunk_tile_data_image`](#make_chunk_tile_data_image)

---

## bevy_sprite_render::tilemap_chunk::tilemap_chunk_material::PackedTileData

*Struct*

Packed per-tile data for use in the `Rgba16Uint` tile data texture in `TilemapChunkMaterial`.

**Traits:** Zeroable, Copy, Pod

**Trait Implementations:**

- **From**
  - `fn from(maybe_tile_data: Option<TileData>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(_: TileData) -> Self`



## bevy_sprite_render::tilemap_chunk::tilemap_chunk_material::TilemapChunkMaterial

*Struct*

Material used for rendering tilemap chunks.

This material is used internally by the tilemap system to render chunks of tiles
efficiently using a single draw call per chunk.

**Fields:**
- `alpha_mode: crate::AlphaMode2d`
- `tileset: bevy_asset::Handle<bevy_image::Image>`
- `tile_data: bevy_asset::Handle<bevy_image::Image>`

**Traits:** Asset

**Trait Implementations:**

- **Material2d**
  - `fn fragment_shader() -> ShaderRef`
  - `fn alpha_mode(self: &Self) -> AlphaMode2d`
- **AsBindGroup**
  - `fn label() -> &'static str`
  - `fn build_bind_group(self: &Self, layout: &bevy_render::render_resource::BindGroupLayout, render_device: &bevy_render::renderer::RenderDevice, (images, fallback_image, storage_buffers): & mut bevy_ecs::system::SystemParamItem<<Self as >::Param>, force_no_bindless: bool, output: & mut bevy_render::render_resource::BindGroupBuilder) -> ::core::result::Result<(), bevy_render::render_resource::AsBindGroupError>`
  - `fn bind_group_data(self: &Self) -> <Self as >::Data`
  - `fn bind_group_layout_entries(render_device: &bevy_render::renderer::RenderDevice, force_no_bindless: bool) -> ::std::vec::Vec<bevy_render::render_resource::BindGroupLayoutEntry>`
  - `fn bindless_descriptor() -> ::core::option::Option<bevy_render::render_resource::BindlessDescriptor>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **VisitAssetDependencies**
  - `fn visit_dependencies<impl ::core::ops::FnMut(bevy_asset::UntypedAssetId)>(self: &Self, visit: & mut impl Trait)`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_sprite_render::tilemap_chunk::tilemap_chunk_material::TilemapChunkMaterialPlugin

*Struct*

Plugin that adds support for tilemap chunk materials.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_sprite_render::tilemap_chunk::tilemap_chunk_material::make_chunk_tile_data_image

*Function*

```rust
fn make_chunk_tile_data_image(size: &bevy_math::UVec2, data: &[PackedTileData]) -> bevy_image::Image
```



