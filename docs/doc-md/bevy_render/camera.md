**bevy_render > camera**

# Module: camera

## Contents

**Structs**

- [`CameraMainPassTextureFormats`](#cameramainpasstextureformats) - Main-pass color [`TextureFormat`] keyed by camera render entity.
- [`CameraPlugin`](#cameraplugin)
- [`CameraRenderGraph`](#camerarendergraph) - Configures the render schedule to be run for a given [`Camera`] entity.
- [`DirtySpecializations`](#dirtyspecializations) - Stores information about all entities that have changed in such a way as to
- [`DirtyWireframeSpecializations`](#dirtywireframespecializations) - Stores information about all entities that have changed in such a way as to
- [`ExtractedCamera`](#extractedcamera) - Describes a [`Camera`] in the render world.
- [`MipBias`](#mipbias) - Camera component specifying a mip bias to apply when sampling from material textures.
- [`PendingQueues`](#pendingqueues) - Holds all entities that couldn't be specialized and/or queued because their
- [`SortedCamera`](#sortedcamera)
- [`SortedCameras`](#sortedcameras) - Cameras sorted by their order field. This is updated in the [`sort_cameras`] system.
- [`TemporalJitter`](#temporaljitter) - A subpixel offset to jitter a perspective camera's frustum by.
- [`ViewPendingQueues`](#viewpendingqueues) - Holds all entities that couldn't be specialized and/or queued because their

**Enums**

- [`DirtySpecializationSystems`](#dirtyspecializationsystems) - A [`SystemSet`] that contains all systems that mutate the
- [`MissingRenderTargetInfoError`](#missingrendertargetinfoerror)

**Functions**

- [`camera_system`](#camera_system) - System in charge of updating a [`Camera`] when its window or projection changes.
- [`clear_dirty_specializations`](#clear_dirty_specializations) - Clears out the [`DirtySpecializations`] resource in preparation for a new
- [`clear_dirty_wireframe_specializations`](#clear_dirty_wireframe_specializations) - Clears out the [`DirtyWireframeSpecializations`] resource in preparation for
- [`expire_specializations_for_views`](#expire_specializations_for_views) - A system that removes views that don't exist any longer from
- [`expire_wireframe_specializations_for_views`](#expire_wireframe_specializations_for_views) - A system that removes views that don't exist any longer from
- [`extract_cameras`](#extract_cameras)
- [`sort_cameras`](#sort_cameras)

**Traits**

- [`NormalizedRenderTargetExt`](#normalizedrendertargetext)

---

## bevy_render::camera::CameraMainPassTextureFormats

*Struct*

Main-pass color [`TextureFormat`] keyed by camera render entity.

**Tuple Struct**: `(bevy_ecs::EntityHashMap<wgpu::TextureFormat>)`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::camera::CameraPlugin

*Struct*

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_render::camera::CameraRenderGraph

*Struct*

Configures the render schedule to be run for a given [`Camera`] entity.

**Tuple Struct**: `(bevy_ecs::InternedScheduleLabel)`

**Methods:**

- `fn new<T>(schedule: T) -> Self` - Creates a new [`CameraRenderGraph`] from a schedule label.
- `fn set<T>(self: & mut Self, schedule: T)` - Sets the schedule.

**Trait Implementations:**

- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn to_dynamic(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>, bevy_reflect::ReflectCloneError>`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_render::camera::DirtySpecializationSystems

*Enum*

A [`SystemSet`] that contains all systems that mutate the
[`DirtySpecializations`] resource and other resources that wrap that type.

These systems must run in order.

**Variants:**
- `Clear` - Systems that clear out [`DirtySpecializations`] types in preparation for
- `CheckForChanges` - Systems that add entities that need to be re-specialized to
- `CheckForRemovals` - Systems that determine which entities need to be removed from render

**Traits:** Eq

**Trait Implementations:**

- **SystemSet**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::SystemSet>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_render::camera::DirtySpecializations

*Struct*

Stores information about all entities that have changed in such a way as to
potentially require their pipelines to be re-specialized.

This is conservative; there's no harm, other than performance, in having an
entity in this list that doesn't actually need to be re-specialized. Note
that the presence of an entity in this list doesn't mean that a new shader
will necessarily be compiled; the pipeline cache is checked first.

This handles 2D meshes, 3D meshes, and sprites. For 2D and 3D wireframes,
see [`DirtyWireframeSpecializations`]. The reason for having two separate
lists is that a single entity can have both a mesh and a wireframe.

**Fields:**
- `changed_renderables: crate::MainEntityHashSet` - All renderable objects that must be re-specialized this frame.
- `removed_renderables: crate::MainEntityHashSet` - All renderable objects that need their specializations removed this
- `views: bevy_platform::collections::HashSet<crate::RetainedViewEntity>` - Views that must be respecialized this frame.

**Methods:**

- `fn must_wipe_specializations_for_view(self: &Self, view: RetainedViewEntity) -> bool` - Returns true if the view has changed in such a way that all specialized
- `fn iter_to_despecialize<'a>(self: &'a Self) -> impl Trait` - Iterates over all entities that need their specializations cleared in
- `fn iter_to_specialize<'a>(self: &'a Self, view: RetainedViewEntity, render_view_visible_mesh_entities: &'a RenderVisibleEntitiesClass, last_frame_view_pending_queues: &'a HashSet<(Entity, MainEntity)>) -> impl Trait` - Iterates over all entities that need to have their pipelines
- `fn iter_to_dequeue<'a>(self: &'a Self, view: RetainedViewEntity, render_visible_mesh_entities: &'a RenderVisibleEntitiesClass) -> impl Trait` - Iterates over all renderables that should be removed from the phase.
- `fn iter_to_queue<'a>(self: &'a Self, view: RetainedViewEntity, render_visible_mesh_entities: &'a RenderVisibleEntitiesClass, last_frame_view_pending_queues: &'a HashSet<(Entity, MainEntity)>, mesh_instances_queued_this_iteration_scratch_space: &'a  mut MainEntityHashSet) -> impl Trait` - Iterates over all renderables that potentially need to be re-queued.

**Traits:** Resource

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::camera::DirtyWireframeSpecializations

*Struct*

Stores information about all entities that have changed in such a way as to
potentially require their wireframe pipelines to be re-specialized.

This is separate from [`DirtySpecializations`] because a single entity can
have both a mesh and a wireframe on it, and the pipelines are treated
separately.

See [`DirtySpecializations`] for more information.

**Tuple Struct**: `(DirtySpecializations)`

**Traits:** Resource

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::camera::ExtractedCamera

*Struct*

Describes a [`Camera`] in the render world.

Every `ExtractedCamera` also has an [`ExtractedView`], but not every
view comes from a camera. For example, views can come from lights,
for drawing shadow maps.

**Fields:**
- `target: Option<bevy_camera::NormalizedRenderTarget>`
- `physical_viewport_size: Option<bevy_math::UVec2>`
- `physical_target_size: Option<bevy_math::UVec2>`
- `viewport: Option<bevy_camera::Viewport>`
- `schedule: bevy_ecs::InternedScheduleLabel`
- `order: isize`
- `output_mode: bevy_camera::CameraOutputMode`
- `msaa_writeback: bevy_camera::MsaaWriteback`
- `clear_color: bevy_camera::ClearColorConfig`
- `sorted_camera_index_for_target: usize`
- `exposure: f32`
- `hdr: bool`

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::camera::MipBias

*Struct*

Camera component specifying a mip bias to apply when sampling from material textures.

Often used in conjunction with antialiasing post-process effects to reduce textures blurriness.

**Tuple Struct**: `(f32)`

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
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`



## bevy_render::camera::MissingRenderTargetInfoError

*Enum*

**Variants:**
- `Window{ window: bevy_ecs::Entity }`
- `Image{ image: bevy_asset::AssetId<bevy_image::Image> }`
- `TextureView{ texture_view: bevy_camera::ManualTextureViewHandle }`

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_render::camera::NormalizedRenderTargetExt

*Trait*

**Methods:**

- `get_texture_view`
- `get_texture_view_format`: Retrieves the [`TextureFormat`] of this render target, if it exists.
- `get_render_target_info`
- `is_changed`



## bevy_render::camera::PendingQueues

*Struct*

Holds all entities that couldn't be specialized and/or queued because their
materials or other dependent resources hadn't loaded yet.

We might not be able to specialize and/or enqueue a renderable entity if a
dependent resource like a material isn't available. In that case, we add the
entity to the appropriate list so that we attempt to re-specialize and
re-queue it on subsequent frames.

This type is expected to be placed in a newtype wrapper and stored as a
resource: e.g. `PendingMeshMaterialQueues`.

**Tuple Struct**: `(bevy_platform::collections::HashMap<crate::RetainedViewEntity, ViewPendingQueues>)`

**Methods:**

- `fn prepare_for_new_frame(self: & mut Self, retained_view_entity: RetainedViewEntity) -> & mut ViewPendingQueues` - Initializes the pending queues for a new frame.
- `fn expire_stale_views(self: & mut Self, all_views: &HashSet<RetainedViewEntity>)` - Removes any pending queues that belong to views not in the supplied

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_render::camera::SortedCamera

*Struct*

**Fields:**
- `entity: bevy_ecs::Entity`
- `order: isize`
- `target: Option<bevy_camera::NormalizedRenderTarget>`
- `output_mode: bevy_camera::CameraOutputMode`



## bevy_render::camera::SortedCameras

*Struct*

Cameras sorted by their order field. This is updated in the [`sort_cameras`] system.

**Tuple Struct**: `(Vec<SortedCamera>)`

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::camera::TemporalJitter

*Struct*

A subpixel offset to jitter a perspective camera's frustum by.

Useful for temporal rendering techniques.

**Fields:**
- `offset: bevy_math::Vec2` - Offset is in range [-0.5, 0.5].

**Methods:**

- `fn jitter_projection(self: &Self, clip_from_view: & mut Mat4, view_size: Vec2)`

**Trait Implementations:**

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
- **Default**
  - `fn default() -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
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
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::camera::ViewPendingQueues

*Struct*

Holds all entities that couldn't be specialized and/or queued because their
materials and/or other dependent resources hadn't loaded yet for a single
view.

See the documentation of [`PendingQueues`] for more information.

**Fields:**
- `current_frame: bevy_platform::collections::HashSet<(bevy_ecs::Entity, crate::MainEntity)>` - The entities that couldn't be specialized and/or queued this frame.
- `prev_frame: bevy_platform::collections::HashSet<(bevy_ecs::Entity, crate::MainEntity)>` - The entities that we need to re-examine in this frame.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_render::camera::camera_system

*Function*

System in charge of updating a [`Camera`] when its window or projection changes.

The system detects window creation, resize, and scale factor change events to update the camera
[`Projection`] if needed.

## World Resources

[`Res<Assets<Image>>`](Assets<Image>) -- For cameras that render to an image, this resource is used to
inspect information about the render target. This system will not access any other image assets.

[`OrthographicProjection`]: bevy_camera::OrthographicProjection
[`PerspectiveProjection`]: bevy_camera::PerspectiveProjection

```rust
fn camera_system(window_resized_reader: bevy_ecs::message::MessageReader<bevy_window::WindowResized>, window_created_reader: bevy_ecs::message::MessageReader<bevy_window::WindowCreated>, window_scale_factor_changed_reader: bevy_ecs::message::MessageReader<bevy_window::WindowScaleFactorChanged>, image_asset_event_reader: bevy_ecs::message::MessageReader<bevy_asset::AssetEvent<bevy_image::Image>>, primary_window: bevy_ecs::Query<bevy_ecs::Entity, bevy_ecs::prelude::With<bevy_window::PrimaryWindow>>, windows: bevy_ecs::Query<(bevy_ecs::Entity, &bevy_window::Window)>, images: bevy_ecs::Res<bevy_asset::Assets<bevy_image::Image>>, manual_texture_views: bevy_ecs::Res<crate::ManualTextureViews>, cameras: bevy_ecs::Query<(& mut bevy_camera::Camera, &bevy_camera::RenderTarget, & mut bevy_camera::Projection)>) -> Result<(), bevy_ecs::error::BevyError>
```



## bevy_render::camera::clear_dirty_specializations

*Function*

Clears out the [`DirtySpecializations`] resource in preparation for a new
frame.

```rust
fn clear_dirty_specializations(dirty_specializations: bevy_ecs::ResMut<DirtySpecializations>)
```



## bevy_render::camera::clear_dirty_wireframe_specializations

*Function*

Clears out the [`DirtyWireframeSpecializations`] resource in preparation for
a new frame.

```rust
fn clear_dirty_wireframe_specializations(dirty_wireframe_specializations: bevy_ecs::ResMut<DirtyWireframeSpecializations>)
```



## bevy_render::camera::expire_specializations_for_views

*Function*

A system that removes views that don't exist any longer from
[`DirtySpecializations`].

```rust
fn expire_specializations_for_views(views: bevy_ecs::Query<&crate::ExtractedView>, dirty_specializations: bevy_ecs::ResMut<DirtySpecializations>)
```



## bevy_render::camera::expire_wireframe_specializations_for_views

*Function*

A system that removes views that don't exist any longer from
[`DirtyWireframeSpecializations`].

```rust
fn expire_wireframe_specializations_for_views(views: bevy_ecs::Query<&crate::ExtractedView>, dirty_wireframe_specializations: bevy_ecs::ResMut<DirtyWireframeSpecializations>)
```



## bevy_render::camera::extract_cameras

*Function*

```rust
fn extract_cameras(commands: bevy_ecs::Commands, main_pass_formats: bevy_ecs::ResMut<CameraMainPassTextureFormats>, query: crate::Extract<bevy_ecs::Query<(bevy_ecs::Entity, crate::RenderEntity, &bevy_camera::Camera, &bevy_camera::RenderTarget, &CameraRenderGraph, &bevy_transform::components::GlobalTransform, &bevy_camera::VisibleEntities, &bevy_camera::primitives::Frustum, (bevy_ecs::Has<bevy_camera::Hdr>, Option<&bevy_camera::CompositingSpace>, Option<&crate::ColorGrading>, Option<&bevy_camera::Exposure>, Option<&TemporalJitter>, Option<&MipBias>, Option<&bevy_camera::RenderLayers>, Option<&bevy_camera::Projection>, bevy_ecs::Has<crate::NoIndirectDrawing>))>>, primary_window: crate::Extract<bevy_ecs::Query<bevy_ecs::Entity, bevy_ecs::prelude::With<bevy_window::PrimaryWindow>>>, manual_texture_views: bevy_ecs::Res<crate::ManualTextureViews>, images: bevy_ecs::Res<crate::render_asset::RenderAssets<crate::GpuImage>>, existing_render_visible_entities_cpu_culling: bevy_ecs::Query<& mut crate::RenderExtractedVisibleEntities, bevy_ecs::prelude::With<crate::RenderVisibleEntities>>, gpu_preprocessing_support: bevy_ecs::Res<crate::GpuPreprocessingSupport>, visibility_extraction_system_param: crate::VisibilityExtractionSystemParam, extracted_swap_chains: bevy_ecs::Query<(crate::MainEntity, &crate::ExtractedWindow)>)
```



## bevy_render::camera::sort_cameras

*Function*

```rust
fn sort_cameras(sorted_cameras: bevy_ecs::ResMut<SortedCameras>, cameras: bevy_ecs::Query<(bevy_ecs::Entity, & mut ExtractedCamera)>)
```



