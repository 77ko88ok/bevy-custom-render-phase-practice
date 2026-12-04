**bevy_render > error_handler**

# Module: error_handler

## Contents

**Structs**

- [`RenderError`](#rendererror) - An error encountered during rendering. These are errors reported by wgpu validation layers,
- [`RenderErrorHandler`](#rendererrorhandler) - Determines what [`RenderErrorPolicy`] should be used to respond to a given [`RenderError`].
- [`WgpuErrorSource`](#wgpuerrorsource)

**Enums**

- [`RenderErrorPolicy`](#rendererrorpolicy) - Resource to indicate renderer behavior upon error.

---

## bevy_render::error_handler::RenderError

*Struct*

An error encountered during rendering. These are errors reported by wgpu validation layers,
and typically indicate problems in the way it is being used.

**Fields:**
- `ty: ErrorType`
- `description: String`
- `source: Option<WgpuErrorSource>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::error_handler::RenderErrorHandler

*Struct*

Determines what [`RenderErrorPolicy`] should be used to respond to a given [`RenderError`].

The handler has access to both the main world and the render world in that order.
By the time this is invoked, the error has already been logged. The error is provided
for the decision-making reason of how to appropriately respond to it.

Note that failing to address the source of an error and continuing to render may cause rapid flashing.
Be sure to thoroughly test your error handler to ensure you application remains safe
to use.

**Tuple Struct**: `(fn(...))`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::error_handler::RenderErrorPolicy

*Enum*

Resource to indicate renderer behavior upon error.

**Variants:**
- `Ignore` - Pretends nothing happened and continues rendering.
- `StopRendering` - Keeps the app alive, but stops rendering further.
- `Recover(crate::settings::RenderCreation)` - Attempt renderer recovery with the given [`RenderCreation`].



## bevy_render::error_handler::WgpuErrorSource

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn new(t: ErrorSource) -> Self` - Constructs a new instance of `WgpuWrapper` which will wrap the specified value.
- `fn into_inner(self: Self) -> ErrorSource` - Unwraps the value.

**Traits:** Send, Sync

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



