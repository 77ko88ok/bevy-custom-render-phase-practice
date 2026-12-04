**bevy_core_pipeline > oit**

# Module: oit

## Contents

**Modules**

- [`resolve`](#resolve) - Module that defines the necessary systems to resolve the OIT buffer and render it to the screen.

**Structs**

- [`OitBuffers`](#oitbuffers) - Holds the buffers that contain the data of all OIT layers.
- [`OitFragmentNode`](#oitfragmentnode)
- [`OrderIndependentTransparencyPlugin`](#orderindependenttransparencyplugin) - A plugin that adds support for Order Independent Transparency (OIT).
- [`OrderIndependentTransparencySettings`](#orderindependenttransparencysettings) - Used to identify which camera will use OIT to render transparent meshes
- [`OrderIndependentTransparencySettingsOffset`](#orderindependenttransparencysettingsoffset)

**Functions**

- [`init_oit_buffers`](#init_oit_buffers)
- [`prepare_oit_buffers`](#prepare_oit_buffers) - This creates or resizes the oit buffers for each camera.

---

## bevy_core_pipeline::oit::OitBuffers

*Struct*

Holds the buffers that contain the data of all OIT layers.
We use one big buffer for the entire app. Each camera will reuse it so it will
always be the size of the biggest OIT enabled camera.

**Fields:**
- `settings: bevy_render::DynamicUniformBuffer<OrderIndependentTransparencySettings>`
- `nodes_capacity: bevy_render::UniformBuffer<u32>`
- `nodes: bevy_render::UninitBufferVec<OitFragmentNode>` - OIT nodes buffer contains color, depth and linked next node for each fragments.
- `heads: bevy_render::UninitBufferVec<u32>` - OIT heads buffer contains the head that pointers nodes buffer, essentially used as a 2d array where xy is the screen coordinate.
- `atomic_counter: bevy_render::UninitBufferVec<u32>`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::oit::OitFragmentNode

*Struct*

**Fields:**
- `color: u32`
- `depth_alpha: u32`
- `next: u32`

**Traits:** Copy, ShaderSize

**Trait Implementations:**

- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`



## bevy_core_pipeline::oit::OrderIndependentTransparencyPlugin

*Struct*

A plugin that adds support for Order Independent Transparency (OIT).
This can correctly render some scenes that would otherwise have artifacts due to alpha blending, but uses more memory.

To enable OIT you need to add the [`OrderIndependentTransparencySettings`] component to the camera and set `Material::enable_oit` to true.
Currently the supported alpha modes are `AlphaMode::Blend`, `AlphaMode::Premultiplied` and `AlphaMode::Add`.

If you want to use OIT for your custom material you need to call `oit_draw(position, color)` in your fragment shader.
You also need to make sure that your fragment shader doesn't output any colors.

# Implementation details
This implementation uses 2 passes.

The first pass constructs a linked list which stores depth and color of all fragments in a big buffer.
The linked list capacity can be set with [`OrderIndependentTransparencySettings::fragments_per_pixel_average`].
This pass is essentially a forward pass.

The second pass is a single fullscreen triangle pass that sorts all the fragments then blends them together
and outputs the result to the screen.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_core_pipeline::oit::OrderIndependentTransparencySettings

*Struct*

Used to identify which camera will use OIT to render transparent meshes
and to configure OIT.
See [`OrderIndependentTransparencyPlugin`] for more details.

**Fields:**
- `sorted_fragment_max_count: u32` - Controls how many fragments will be exactly sorted.
- `fragments_per_pixel_average: f32` - The average fragments per pixel stored in the buffer. This should be bigger enough otherwise the fragments will be discarded.
- `alpha_threshold: f32` - Threshold for which fragments will be added to the blending layers.

**Traits:** ShaderSize, Copy, SyncComponent

**Trait Implementations:**

- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ReadFrom**
  - `fn read_from<B>(self: & mut Self, reader: & mut bevy_render::render_resource::encase::private::Reader<B>)`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **ShaderType**
  - `fn size(self: &Self) -> ::core::num::NonZeroU64`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **CreateFrom**
  - `fn create_from<B>(reader: & mut bevy_render::render_resource::encase::private::Reader<B>) -> Self`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **ExtractComponent**
  - `fn extract_component(item: bevy_ecs::query::QueryItem<<Self as >::QueryData>) -> ::core::option::Option<<Self as >::Out>`
- **Default**
  - `fn default() -> Self`
- **WriteInto**
  - `fn write_into<B>(self: &Self, writer: & mut bevy_render::render_resource::encase::private::Writer<B>)`



## bevy_core_pipeline::oit::OrderIndependentTransparencySettingsOffset

*Struct*

**Fields:**
- `offset: u32`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_core_pipeline::oit::init_oit_buffers

*Function*

```rust
fn init_oit_buffers(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>)
```



## bevy_core_pipeline::oit::prepare_oit_buffers

*Function*

This creates or resizes the oit buffers for each camera.
It will always create one big buffer that's as big as the biggest buffer needed.
Cameras with smaller viewports or less layers will simply use the big buffer and ignore the rest.

```rust
fn prepare_oit_buffers(commands: Commands, render_device: Res<bevy_render::RenderDevice>, render_queue: Res<bevy_render::RenderQueue>, cameras: Query<(&bevy_render::camera::ExtractedCamera, &OrderIndependentTransparencySettings), (Changed<bevy_render::camera::ExtractedCamera>, Changed<OrderIndependentTransparencySettings>)>, camera_oit_uniforms: Query<(Entity, &OrderIndependentTransparencySettings), With<bevy_render::camera::ExtractedCamera>>, buffers: ResMut<OitBuffers>)
```



## Module: resolve

Module that defines the necessary systems to resolve the OIT buffer and render it to the screen.



