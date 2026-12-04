**bevy_render > render_phase > draw**

# Module: render_phase::draw

## Contents

**Structs**

- [`DrawFunctions`](#drawfunctions) - Stores all draw functions for the [`PhaseItem`] type hidden behind a reader-writer lock.
- [`DrawFunctionsInternal`](#drawfunctionsinternal) - Stores all [`Draw`] functions for the [`PhaseItem`] type.
- [`RenderCommandState`](#rendercommandstate) - Wraps a [`RenderCommand`] into a state so that it can be used as a [`Draw`] function.

**Enums**

- [`DrawError`](#drawerror)
- [`RenderCommandResult`](#rendercommandresult) - The result of a [`RenderCommand`].

**Traits**

- [`AddRenderCommand`](#addrendercommand) - Registers a [`RenderCommand`] as a [`Draw`] function.
- [`Draw`](#draw) - A draw function used to draw [`PhaseItem`]s.
- [`RenderCommand`](#rendercommand) - [`RenderCommand`]s are modular standardized pieces of render logic that can be composed into

---

## bevy_render::render_phase::draw::AddRenderCommand

*Trait*

Registers a [`RenderCommand`] as a [`Draw`] function.
They are stored inside the [`DrawFunctions`] resource of the app.

**Methods:**

- `add_render_command`: Adds the [`RenderCommand`] for the specified render phase to the app.



## bevy_render::render_phase::draw::Draw

*Trait*

A draw function used to draw [`PhaseItem`]s.

The draw function can retrieve and query the required ECS data from the render world.

This trait can either be implemented directly or implicitly composed out of multiple modular
[`RenderCommand`]s. For more details and an example see the [`RenderCommand`] documentation.

**Methods:**

- `prepare`: Prepares the draw function to be used. This is called once and only once before the phase
- `draw`: Draws a [`PhaseItem`] by issuing zero or more `draw` calls via the [`TrackedRenderPass`].



## bevy_render::render_phase::draw::DrawError

*Enum*

**Variants:**
- `RenderCommandFailure(&'static str)`
- `InvalidViewQuery`
- `ViewEntityNotFound`

**Traits:** Error, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_render::render_phase::draw::DrawFunctions

*Struct*

Stores all draw functions for the [`PhaseItem`] type hidden behind a reader-writer lock.

To access them the [`DrawFunctions::read`] and [`DrawFunctions::write`] methods are used.

**Generic Parameters:**
- P

**Methods:**

- `fn read(self: &Self) -> RwLockReadGuard<DrawFunctionsInternal<P>>` - Accesses the draw functions in read mode.
- `fn write(self: &Self) -> RwLockWriteGuard<DrawFunctionsInternal<P>>` - Accesses the draw functions in write mode.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::render_phase::draw::DrawFunctionsInternal

*Struct*

Stores all [`Draw`] functions for the [`PhaseItem`] type.

For retrieval, the [`Draw`] functions are mapped to their respective [`TypeId`]s.

**Generic Parameters:**
- P

**Fields:**
- `draw_functions: Vec<Box<dyn Draw>>`
- `indices: bevy_utils::TypeIdHashMap<bevy_material::labels::DrawFunctionId>`

**Methods:**

- `fn prepare(self: & mut Self, world: &World)` - Prepares all draw function. This is called once and only once before the phase begins.
- `fn add<T>(self: & mut Self, draw_function: T) -> DrawFunctionId` - Adds the [`Draw`] function and maps it to its own type.
- `fn add_with<T, D>(self: & mut Self, draw_function: D) -> DrawFunctionId` - Adds the [`Draw`] function and maps it to the type `T`
- `fn get_mut(self: & mut Self, id: DrawFunctionId) -> Option<& mut dyn Draw>` - Retrieves the [`Draw`] function corresponding to the `id` mutably.
- `fn get_id<T>(self: &Self) -> Option<DrawFunctionId>` - Retrieves the id of the [`Draw`] function corresponding to their associated type `T`.
- `fn id<T>(self: &Self) -> DrawFunctionId` - Retrieves the id of the [`Draw`] function corresponding to their associated type `T`.



## bevy_render::render_phase::draw::RenderCommand

*Trait*

[`RenderCommand`]s are modular standardized pieces of render logic that can be composed into
[`Draw`] functions.

To turn a stateless render command into a usable draw function it has to be wrapped by a
[`RenderCommandState`].
This is done automatically when registering a render command as a [`Draw`] function via the
[`AddRenderCommand::add_render_command`] method.

Compared to the draw function the required ECS data is fetched automatically
(by the [`RenderCommandState`]) from the render world.
Therefore the three types [`Param`](RenderCommand::Param),
[`ViewQuery`](RenderCommand::ViewQuery) and
[`ItemQuery`](RenderCommand::ItemQuery) are used.
They specify which information is required to execute the render command.

Multiple render commands can be combined together by wrapping them in a tuple.

# Example

The `DrawMaterial` draw function is created from the following render command
tuple. Const generics are used to set specific bind group locations:

```
# use bevy_render::render_phase::SetItemPipeline;
# struct SetMeshViewBindGroup<const N: usize>;
# struct SetMeshViewBindingArrayBindGroup<const N: usize>;
# struct SetMeshBindGroup<const N: usize>;
# struct SetMaterialBindGroup<M, const N: usize>(std::marker::PhantomData<M>);
# struct DrawMesh;
pub type DrawMaterial<M> = (
    SetItemPipeline,
    SetMeshViewBindGroup<0>,
    SetMeshViewBindingArrayBindGroup<1>,
    SetMeshBindGroup<2>,
    SetMaterialBindGroup<M, 3>,
    DrawMesh,
);
```

**Methods:**

- `Param`: Specifies the general ECS data (e.g. resources) required by [`RenderCommand::render`].
- `ViewQuery`: Specifies the ECS data of the view entity required by [`RenderCommand::render`].
- `ItemQuery`: Specifies the ECS data of the item entity required by [`RenderCommand::render`].
- `render`: Renders a [`PhaseItem`] by recording commands (e.g. setting pipelines, binding bind groups,



## bevy_render::render_phase::draw::RenderCommandResult

*Enum*

The result of a [`RenderCommand`].

**Variants:**
- `Success`
- `Skip`
- `Failure(&'static str)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::render_phase::draw::RenderCommandState

*Struct*

Wraps a [`RenderCommand`] into a state so that it can be used as a [`Draw`] function.

The [`RenderCommand::Param`], [`RenderCommand::ViewQuery`] and
[`RenderCommand::ItemQuery`] are fetched from the ECS and passed to the command.

**Generic Parameters:**
- P
- C

**Methods:**

- `fn new(world: & mut World) -> Self` - Creates a new [`RenderCommandState`] for the [`RenderCommand`].

**Trait Implementations:**

- **Draw**
  - `fn prepare(self: & mut Self, world: &World)` - Prepares the render command to be used. This is called once and only once before the phase
  - `fn draw<'w>(self: & mut Self, world: &'w World, pass: & mut TrackedRenderPass<'w>, view: Entity, item: &P) -> Result<(), DrawError>` - Fetches the ECS parameters for the wrapped [`RenderCommand`] and then renders it.



