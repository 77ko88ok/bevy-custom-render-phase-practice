**bevy_render > texture > manual_texture_view**

# Module: texture::manual_texture_view

## Contents

**Structs**

- [`ManualTextureView`](#manualtextureview) - A manually managed [`TextureView`] for use as a [`bevy_camera::RenderTarget`].
- [`ManualTextureViews`](#manualtextureviews) - Resource that stores manually managed [`ManualTextureView`]s for use as a [`RenderTarget`](bevy_camera::RenderTarget).

---

## bevy_render::texture::manual_texture_view::ManualTextureView

*Struct*

A manually managed [`TextureView`] for use as a [`bevy_camera::RenderTarget`].

**Fields:**
- `texture_view: crate::render_resource::TextureView`
- `size: bevy_math::UVec2`
- `view_format: wgpu::TextureFormat`

**Methods:**

- `fn with_default_format(texture_view: TextureView, size: UVec2) -> Self`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::texture::manual_texture_view::ManualTextureViews

*Struct*

Resource that stores manually managed [`ManualTextureView`]s for use as a [`RenderTarget`](bevy_camera::RenderTarget).
This type dereferences to a `HashMap<ManualTextureViewHandle, ManualTextureView>`.
To add a new texture view, pick a new [`ManualTextureViewHandle`] and insert it into the map.
Then, to render to the view, set a [`Camera`](bevy_camera::Camera)s `target` to `RenderTarget::TextureView(handle)`.
```ignore
# use bevy_ecs::prelude::*;
# let mut world = World::default();
# world.insert_resource(ManualTextureViews::default());
# let texture_view = todo!();
let manual_views = world.resource_mut::<ManualTextureViews>();
let manual_view = ManualTextureView::with_default_format(texture_view, UVec2::new(1024, 1024));

// Choose an unused handle value; it's likely only you are inserting manual views.
const MANUAL_VIEW_HANDLE: ManualTextureViewHandle = ManualTextureViewHandle::new(42);
manual_views.insert(MANUAL_VIEW_HANDLE, manual_view);

// Now you can spawn a Camera that renders to the manual view:
# use bevy_camera::{Camera, RenderTarget};
world.spawn(Camera {
    target: RenderTarget::TextureView(MANUAL_VIEW_HANDLE),
    ..Default::default()
});
```
Bevy will then use the `ManualTextureViews` resource to find your texture view and render to it.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **ExtractResource**
  - `fn extract_resource(source: &<Self as >::Source) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



