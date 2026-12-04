**bevy_render > occlusion_culling**

# Module: occlusion_culling

## Contents

**Structs**

- [`OcclusionCulling`](#occlusionculling) - Add this component to a view in order to enable GPU occlusion culling.
- [`OcclusionCullingPlugin`](#occlusioncullingplugin) - Enables GPU occlusion culling.
- [`OcclusionCullingSubview`](#occlusioncullingsubview) - A render-world component that contains resources necessary to perform
- [`OcclusionCullingSubviewEntities`](#occlusioncullingsubviewentities) - A render-world component placed on each camera that stores references to all

---

## bevy_render::occlusion_culling::OcclusionCulling

*Struct*

Add this component to a view in order to enable GPU occlusion culling.

*Occlusion culling* allows Bevy to avoid rendering objects that are fully
behind other opaque or alpha tested objects. This is different from, and
complements, depth fragment rejection as the `DepthPrepass` enables. While
depth rejection allows Bevy to avoid rendering *pixels* that are behind
other objects, the GPU still has to examine those pixels to reject them,
which requires transforming the vertices of the objects and performing
skinning if the objects were skinned. Occlusion culling allows the GPU to go
a step further, avoiding even transforming the vertices of objects that it
can quickly prove to be behind other objects.

Occlusion culling inherently has some overhead, because Bevy must examine
the objects' bounding boxes, and create an acceleration structure
(hierarchical Z-buffer) to perform the occlusion tests. Therefore, occlusion
culling is disabled by default. Only enable it if you measure it to be a
speedup on your scene. Note that, because Bevy's occlusion culling runs on
the GPU and is quite efficient, it's rare for occlusion culling to result in
a significant slowdown.

Occlusion culling currently requires a `DepthPrepass`. If no depth prepass
is present on the view, the [`OcclusionCulling`] component will be ignored.
Additionally, occlusion culling is currently incompatible with deferred
shading; including both `DeferredPrepass` and [`OcclusionCulling`] results
in unspecified behavior.

The algorithm that Bevy uses is known as [*two-phase occlusion culling*].
When you enable occlusion culling, Bevy splits the depth prepass into two:
an *early* depth prepass and a *late* depth prepass. The early depth prepass
renders all the meshes that were visible last frame to produce a
conservative approximation of the depth buffer. Then, after producing an
acceleration structure known as a hierarchical Z-buffer or depth pyramid,
Bevy tests the bounding boxes of all meshes against that depth buffer. Those
that can be quickly proven to be behind the geometry rendered during the
early depth prepass are skipped entirely. The other potentially-visible
meshes are rendered during the late prepass, and finally all the visible
meshes are rendered as usual during the opaque, transparent, etc. passes.

Unlike other occlusion culling systems you may be familiar with, Bevy's
occlusion culling is fully dynamic and requires no baking step. The CPU
overhead is minimal. Large skinned meshes and other dynamic objects can
occlude other objects.

[*two-phase occlusion culling*]:
https://medium.com/@mil_kru/two-pass-occlusion-culling-4100edcad501

**Unit Struct**

**Traits:** SyncComponent, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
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
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **ExtractComponent**
  - `fn extract_component(item: bevy_ecs::query::QueryItem<<Self as >::QueryData>) -> ::core::option::Option<<Self as >::Out>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::occlusion_culling::OcclusionCullingPlugin

*Struct*

Enables GPU occlusion culling.

See [`OcclusionCulling`] for a detailed description of occlusion culling in
Bevy.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_render::occlusion_culling::OcclusionCullingSubview

*Struct*

A render-world component that contains resources necessary to perform
occlusion culling on any view other than a camera.

Bevy automatically places this component on views created for shadow
mapping. You don't ordinarily need to add this component yourself.

**Fields:**
- `depth_texture_view: crate::render_resource::TextureView` - A texture view of the Z-buffer.
- `depth_texture_size: u32` - The size of the texture along both dimensions.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::occlusion_culling::OcclusionCullingSubviewEntities

*Struct*

A render-world component placed on each camera that stores references to all
entities other than cameras that need occlusion culling.

Bevy automatically places this component on cameras that are drawing
shadows, when those shadows come from lights with occlusion culling enabled.
You don't ordinarily need to add this component yourself.

**Tuple Struct**: `(Vec<bevy_ecs::entity::Entity>)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



