**bevy_render > view > visibility**

# Module: view::visibility

## Contents

**Structs**

- [`RenderExtractedShadowMapVisibleEntities`](#renderextractedshadowmapvisibleentities) - The entities that the CPU has determined are visible from a single
- [`RenderExtractedVisibleEntities`](#renderextractedvisibleentities) - The entities that the CPU has determined are visible from a single view or
- [`RenderExtractedVisibleEntitiesClass`](#renderextractedvisibleentitiesclass) - The entities that the CPU has determined are visible from a single view or
- [`RenderShadowMapVisibleEntities`](#rendershadowmapvisibleentities) - Collection of entities visible from a single light.
- [`RenderVisibleEntities`](#rendervisibleentities) - Stores a list of all entities that are visible from a single view or
- [`RenderVisibleEntitiesClass`](#rendervisibleentitiesclass) - Stores a list of all entities that are visible from a single view for a
- [`VisibilityExtractionSystemParam`](#visibilityextractionsystemparam) - A system parameter that goes on any render-world system that needs to

**Functions**

- [`collect_visible_cpu_culled_entities`](#collect_visible_cpu_culled_entities) - Updates the [`RenderVisibleEntities`] and [`RenderShadowMapVisibleEntities`]

**Type Aliases**

- [`VisibilityExtractionNoCpuCullingChangedQuery`](#visibilityextractionnocpucullingchangedquery) - The query, part of [`VisibilityExtractionSystemParam`], that searches for

---

## bevy_render::view::visibility::RenderExtractedShadowMapVisibleEntities

*Struct*

The entities that the CPU has determined are visible from a single
shadow-casting light.

This component contains one [`RenderExtractedVisibleEntities`] object per
subview.  Directional lights have one subview per cascade, point lights have
one subview per cubemap face, and spot lights only have a single subview.

Mesh entities that have [`NoCpuCulling`] components aren't in this list.
Instead, `collect_gpu_culled_meshes` fetches them directly
from the `RenderGpuCulledEntities` table.

The `extract_lights` system populates this component, and the
[`collect_visible_cpu_culled_entities`] system reads it.

**Fields:**
- `subviews: bevy_platform::collections::HashMap<crate::view::RetainedViewEntity, RenderExtractedVisibleEntities>` - A mapping from the subview to the list of entities that the CPU has

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_render::view::visibility::RenderExtractedVisibleEntities

*Struct*

The entities that the CPU has determined are visible from a single view or
subview.

This component is only placed directly on camera entities. Lights instead
have a [`RenderExtractedShadowMapVisibleEntities`] component that contains
one or more [`RenderExtractedVisibleEntities`] components, one for each
cascade or cubemap side.

Mesh entities with [`NoCpuCulling`] aren't present in this table. Instead,
`collect_gpu_culled_meshes` fetches them directly from the
`RenderGpuCulledEntities` list.

The [`crate::camera::extract_cameras`] and `extract_lights` systems populate
this object, and the [`collect_visible_cpu_culled_entities`] system reads it.

**Fields:**
- `classes: bevy_utils::TypeIdHashMap<RenderExtractedVisibleEntitiesClass>` - Entities that the CPU has determined to be visible from this view or

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::view::visibility::RenderExtractedVisibleEntitiesClass

*Struct*

The entities that the CPU has determined are visible from a single view or
subview, for a single [`VisibilityClass`].

Mesh entities that have [`NoCpuCulling`] components aren't in this list.
Instead, `collect_gpu_culled_meshes` fetches them directly
from the `RenderGpuCulledEntities` table in order to update the
[`RenderVisibleEntitiesClass`].

The [`crate::camera::extract_cameras`] and `extract_lights` systems populate
this object, and the [`collect_visible_cpu_culled_entities`] system reads it.

**Fields:**
- `entities: Vec<(bevy_ecs::entity::Entity, crate::MainEntity)>` - A sorted list of entities that don't have [`NoCpuCulling`] components

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_render::view::visibility::RenderShadowMapVisibleEntities

*Struct*

Collection of entities visible from a single light.

This component contains one [`RenderVisibleEntities`] object per subview.
Directional lights have one subview per cascade, point lights have one
subview per cubemap face, and spot lights only have a single subview.

The `extract_lights` system creates this component, but it doesn't populate
it. Instead, the [`collect_visible_cpu_culled_entities`] and
`collect_gpu_culled_meshes` systems are responsible for
updating this component from the lists of entities in
[`RenderExtractedShadowMapVisibleEntities`] and `RenderGpuCulledEntities`,
respectively.

**Fields:**
- `subviews: bevy_platform::collections::HashMap<crate::view::RetainedViewEntity, (bevy_ecs::change_detection::Tick, RenderVisibleEntities)>` - A mapping from each subview (cascade or cubemap face) to the entities

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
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
- **Default**
  - `fn default() -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`



## bevy_render::view::visibility::RenderVisibleEntities

*Struct*

Stores a list of all entities that are visible from a single view or
subview, as well as the change lists.

This component is only placed directly on camera entities. Lights instead
have a [`RenderShadowMapVisibleEntities`] component that contains one or
more [`RenderVisibleEntities`] components, one for each cascade or cubemap
side.

The [`crate::camera::extract_cameras`] and `extract_lights` systems create
this object, but they don't populate it. Instead, the
[`collect_visible_cpu_culled_entities`] and
`collect_gpu_culled_meshes` systems are responsible for
updating this component from the lists of entities in
[`RenderExtractedVisibleEntities`] and `RenderGpuCulledEntities`,
respectively.

**Fields:**
- `classes: bevy_utils::TypeIdHashMap<RenderVisibleEntitiesClass>` - Entities visible from this view or subview, sorted by

**Methods:**

- `fn get<QF>(self: &Self) -> Option<&RenderVisibleEntitiesClass>` - Returns the [`RenderVisibleEntitiesClass`] corresponding to the given

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_render::view::visibility::RenderVisibleEntitiesClass

*Struct*

Stores a list of all entities that are visible from a single view for a
single [`VisibilityClass`], as well as the change lists.

Note that all lists in this component are guaranteed to be sorted. Thus you
can test for the presence of an entity in these lists via binary search.

Note also that, for 3D meshes, the render-world [`Entity`] values will
always be [`Entity::PLACEHOLDER`]. The render-world entities are kept for
legacy systems that still need to process visibility of render-world
entities.

The [`collect_visible_cpu_culled_entities`] and `collect_gpu_culled_meshes`
systems populate this object from the corresponding
[`RenderExtractedVisibleEntitiesClass`] object and the
`RenderGpuCulledEntities` resource, respectively.

**Fields:**
- `entities_cpu_culling: Vec<(bevy_ecs::entity::Entity, crate::MainEntity)>` - A sorted list of all entities that don't have [`NoCpuCulling`]
- `entities_gpu_culling: crate::MainEntityHashMap<bevy_ecs::entity::Entity>` - A table of all entities that have [`NoCpuCulling`] components and have
- `added_entities: Vec<(bevy_ecs::entity::Entity, crate::MainEntity)>` - A sorted list of all entities that were invisible last frame (including
- `removed_entities: Vec<(bevy_ecs::entity::Entity, crate::MainEntity)>` - A sorted list of all entities that were visible last frame and became

**Methods:**

- `fn prepare_for_new_frame(self: & mut Self)` - Clears out the lists of added and removed entities in preparation for a
- `fn update_cpu_culled_entities(self: & mut Self, visible_mesh_entities_cpu_culling: &[(Entity, MainEntity)])` - Processes a list of visible entities for a new frame, computing the set
- `fn added_entities(self: &Self) -> &[(Entity, MainEntity)]` - Returns the list of newly-added entities.
- `fn entity_pair_is_visible(self: &Self, entity: Entity, main_entity: MainEntity) -> bool` - Returns true if the given entity pair is known to be visible.
- `fn iter_visible<'a>(self: &'a Self) -> impl Trait` - Iterates over all visible entities.
- `fn sort_added_entities(self: & mut Self)` - Sorts the [`Self::added_entities`] list.

**Trait Implementations:**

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
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Default**
  - `fn default() -> Self`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_render::view::visibility::VisibilityExtractionNoCpuCullingChangedQuery

*Type Alias*: `bevy_ecs::SQuery<(bevy_ecs::entity::Entity, bevy_ecs::Read<VisibilityClass>, bevy_ecs::Read<InheritedVisibility>), (bevy_ecs::Or<(bevy_ecs::Changed<NoCpuCulling>, bevy_ecs::Changed<InheritedVisibility>)>, bevy_ecs::With<NoCpuCulling>)>`

The query, part of [`VisibilityExtractionSystemParam`], that searches for
entities with [`NoCpuCulling`] that might have changed visibility.



## bevy_render::view::visibility::VisibilityExtractionSystemParam

*Struct*

A system parameter that goes on any render-world system that needs to
extract entities into [`RenderVisibleEntities`].

**Generic Parameters:**
- 'w
- 's

**Fields:**
- `mapper: crate::Extract<'w, 's, bevy_ecs::SQuery<bevy_ecs::Read<crate::RenderEntity>>>` - Maps entities in the main world to entities in the render world.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_render::view::visibility::collect_visible_cpu_culled_entities

*Function*

Updates the [`RenderVisibleEntities`] and [`RenderShadowMapVisibleEntities`]
components with the contents of the [`RenderExtractedVisibleEntities`] and
the [`RenderExtractedShadowMapVisibleEntities`] components respectively.

This system only handles CPU-culled entities (i.e. those without
[`NoCpuCulling`] components). The `collect_gpu_culled_meshes` system in
`bevy_pbr` handles GPU-culled entities.

```rust
fn collect_visible_cpu_culled_entities(cameras: bevy_ecs::Query<(& mut RenderVisibleEntities, Option<& mut RenderExtractedVisibleEntities>)>, lights: bevy_ecs::Query<(& mut RenderShadowMapVisibleEntities, Option<& mut RenderExtractedShadowMapVisibleEntities>)>, visibility_classes: bevy_ecs::Local<bevy_platform::collections::HashSet<core::any::TypeId>>)
```



