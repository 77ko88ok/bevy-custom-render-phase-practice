**bevy_anti_alias > taa**

# Module: taa

## Contents

**Structs**

- [`TaaPipeline`](#taapipeline)
- [`TemporalAntiAliasHistoryTextures`](#temporalantialiashistorytextures)
- [`TemporalAntiAliasPipelineId`](#temporalantialiaspipelineid)
- [`TemporalAntiAliasPlugin`](#temporalantialiasplugin) - Plugin for temporal anti-aliasing.
- [`TemporalAntiAliasing`](#temporalantialiasing) - Component to apply temporal anti-aliasing to a 3D camera.

**Functions**

- [`temporal_anti_alias`](#temporal_anti_alias)

---

## bevy_anti_alias::taa::TaaPipeline

*Struct*

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_anti_alias::taa::TemporalAntiAliasHistoryTextures

*Struct*

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_anti_alias::taa::TemporalAntiAliasPipelineId

*Struct*

**Tuple Struct**: `()`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_anti_alias::taa::TemporalAntiAliasPlugin

*Struct*

Plugin for temporal anti-aliasing.

See [`TemporalAntiAliasing`] for more details.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_anti_alias::taa::TemporalAntiAliasing

*Struct*

Component to apply temporal anti-aliasing to a 3D camera.

Temporal anti-aliasing (TAA) is a form of image smoothing/filtering, like
multisample anti-aliasing (MSAA), or fast approximate anti-aliasing (FXAA).
TAA works by blending (averaging) each frame with the past few frames.

# Tradeoffs

Pros:
* Filters more types of aliasing than MSAA, such as textures and singular bright pixels (specular aliasing)
* Cost scales with screen/view resolution, unlike MSAA which scales with number of triangles
* Greatly increases the quality of stochastic rendering techniques such as SSAO, certain shadow map sampling methods, etc

Cons:
* Chance of "ghosting" - ghostly trails left behind moving objects
* Thin geometry, lighting detail, or texture lines may flicker noisily or disappear

Because TAA blends past frames with the current frame, when the frames differ too much
(such as with fast moving objects or camera cuts), ghosting artifacts may occur.

Artifacts tend to be reduced at higher framerates and rendering resolution.

# Usage Notes

Any camera with this component must also disable [`Msaa`] by setting it to [`Msaa::Off`].

TAA also does not work well with alpha-blended meshes, as it requires depth writing to determine motion.

It is very important that correct motion vectors are written for everything on screen.
Failure to do so will lead to ghosting artifacts. For instance, if particle effects
are added using a third party library, the library must either:

1. Write particle motion vectors to the motion vectors prepass texture
2. Render particles after TAA

**Fields:**
- `reset: bool` - Set to true to delete the saved temporal history (past frames).

**Traits:** SyncComponent

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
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



## bevy_anti_alias::taa::temporal_anti_alias

*Function*

```rust
fn temporal_anti_alias(view: bevy_render::ViewQuery<(&bevy_render::ExtractedCamera, &bevy_render::ViewTarget, &TemporalAntiAliasHistoryTextures, &bevy_core_pipeline::ViewPrepassTextures, &TemporalAntiAliasPipelineId, &bevy_render::Msaa)>, pipelines: Option<bevy_ecs::Res<TaaPipeline>>, pipeline_cache: bevy_ecs::Res<bevy_render::PipelineCache>, ctx: bevy_render::RenderContext)
```



