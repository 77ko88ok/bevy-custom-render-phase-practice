**bevy_render > view > composition**

# Module: view::composition

## Contents

**Structs**

- [`ResolveCompositingSpaces`](#resolvecompositingspaces) - The system set that writes [`ResolvedCompositingSpace`]. It runs in
- [`ResolvedCompositingSpace`](#resolvedcompositingspace) - The compositing space a camera view actually uses this frame, written by

**Functions**

- [`composites_fullscreen`](#composites_fullscreen) - Whether a camera composites over the previous camera's output and covers
- [`resolve_composition_spaces`](#resolve_composition_spaces) - Writes each camera view's [`ResolvedCompositingSpace`]. Runs in

---

## bevy_render::view::composition::ResolveCompositingSpaces

*Struct*

The system set that writes [`ResolvedCompositingSpace`]. It runs in
[`RenderSystems::CreateViews`](crate::RenderSystems::CreateViews) after
`sort_cameras`. Readers in `CreateViews` should order after this set.

**Unit Struct**

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`



## bevy_render::view::composition::ResolvedCompositingSpace

*Struct*

The compositing space a camera view actually uses this frame, written by
[`resolve_composition_spaces`].

`None` means linear. An explicit [`CompositingSpace::Linear`] request also
resolves to `None`, so both forms of linear produce the same pipeline
keys.

The value depends on every camera in the stack. Adding or removing a
camera on a render target can change it for the cameras already there,
which respecializes their 2d pipelines for a frame.

**Tuple Struct**: `(Option<bevy_camera::CompositingSpace>)`

**Methods:**

- `fn space(this: Option<&Self>) -> Option<CompositingSpace>` - Reads a view's resolved space. An absent component means linear.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::view::composition::composites_fullscreen

*Function*

Whether a camera composites over the previous camera's output and covers
the whole render target. Decides membership in a compositing stack.

```rust
fn composites_fullscreen(camera: &crate::camera::ExtractedCamera) -> bool
```



## bevy_render::view::composition::resolve_composition_spaces

*Function*

Writes each camera view's [`ResolvedCompositingSpace`]. Runs in
[`ResolveCompositingSpaces`].

```rust
fn resolve_composition_spaces(views: bevy_ecs::system::Query<(bevy_ecs::Entity, &crate::camera::ExtractedCamera, &super::ExtractedView, &bevy_camera::CameraMainTextureUsages, &super::Msaa, bevy_ecs::query::Has<bevy_camera::Camera2d>, & mut ResolvedCompositingSpace)>)
```



