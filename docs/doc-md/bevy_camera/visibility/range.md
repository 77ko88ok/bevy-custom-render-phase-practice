**bevy_camera > visibility > range**

# Module: visibility::range

## Contents

**Structs**

- [`VisibilityRange`](#visibilityrange) - Specifies the range of distances that this entity must be from the camera in
- [`VisibilityRangePlugin`](#visibilityrangeplugin) - A plugin that enables [`VisibilityRange`]s, which allow entities to be
- [`VisibleEntityRanges`](#visibleentityranges) - Stores which entities are in within the [`VisibilityRange`]s of views.

**Functions**

- [`check_visibility_ranges`](#check_visibility_ranges) - Checks all entities against all views in order to determine which entities

---

## bevy_camera::visibility::range::VisibilityRange

*Struct*

Specifies the range of distances that this entity must be from the camera in
order to be rendered.

This is also known as *hierarchical level of detail* or *HLOD*.

Use this component when you want to render a high-polygon mesh when the
camera is close and a lower-polygon mesh when the camera is far away. This
is a common technique for improving performance, because fine details are
hard to see in a mesh at a distance. To avoid an artifact known as *popping*
between levels, each level has a *margin*, within which the object
transitions gradually from invisible to visible using a dithering effect.

You can also use this feature to replace multiple meshes with a single mesh
when the camera is distant. This is the reason for the term "*hierarchical*
level of detail". Reducing the number of meshes can be useful for reducing
drawcall count. Note that you must place the [`VisibilityRange`] component
on each entity you want to be part of a LOD group, as [`VisibilityRange`]
isn't automatically propagated down to children.

A typical use of this feature might look like this:

| Entity                  | `start_margin` | `end_margin` |
|-------------------------|----------------|--------------|
| Root                    | N/A            | N/A          |
| ├─ High-poly mesh       | [0, 0)         | [20, 25)     |
| ├─ Low-poly mesh        | [20, 25)       | [70, 75)     |
| └─ Billboard *imposter* | [70, 75)       | [150, 160)   |

With this setup, the user will see a high-poly mesh when the camera is
closer than 20 units. As the camera zooms out, between 20 units to 25 units,
the high-poly mesh will gradually fade to a low-poly mesh. When the camera
is 70 to 75 units away, the low-poly mesh will fade to a single textured
quad. And between 150 and 160 units, the object fades away entirely. Note
that the `end_margin` of a higher LOD is always identical to the
`start_margin` of the next lower LOD; this is important for the crossfade
effect to function properly.

**Fields:**
- `start_margin: core::ops::Range<f32>` - The range of distances, in world units, between which this entity will
- `end_margin: core::ops::Range<f32>` - The range of distances, in world units, between which this entity will
- `use_aabb: bool` - If set to true, Bevy will use the center of the axis-aligned bounding

**Methods:**

- `fn abrupt(start: f32, end: f32) -> Self` - Creates a new *abrupt* visibility range, with no crossfade.
- `fn is_abrupt(self: &Self) -> bool` - Returns true if both the start and end transitions for this range are
- `fn is_visible_at_all(self: &Self, camera_distance: f32) -> bool` - Returns true if the object will be visible at all, given a camera
- `fn is_culled(self: &Self, camera_distance: f32) -> bool` - Returns true if the object is completely invisible, given a camera

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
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
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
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
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_camera::visibility::range::VisibilityRangePlugin

*Struct*

A plugin that enables [`VisibilityRange`]s, which allow entities to be
hidden or shown based on distance to the camera.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_camera::visibility::range::VisibleEntityRanges

*Struct*

Stores which entities are in within the [`VisibilityRange`]s of views.

This doesn't store the results of frustum or occlusion culling; use
[`ViewVisibility`](`super::ViewVisibility`) for that. Thus entities in this list may not
actually be visible.

For efficiency, these tables only store entities that have
[`VisibilityRange`] components. Entities without such a component won't be
in these tables at all.

The table is indexed by entity and stores a 32-bit bitmask with one bit for
each camera, where a 0 bit corresponds to "out of range" and a 1 bit
corresponds to "in range". Hence it's limited to storing information for 32
views.

**Methods:**

- `fn entity_is_in_range_of_view(self: &Self, entity: Entity, view: Entity) -> bool` - Returns true if the entity is in range of the given camera.

**Traits:** Resource

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_camera::visibility::range::check_visibility_ranges

*Function*

Checks all entities against all views in order to determine which entities
with [`VisibilityRange`]s are potentially visible.

This only checks distance from the camera and doesn't frustum or occlusion
cull.

```rust
fn check_visibility_ranges(visible_entity_ranges: bevy_ecs::ResMut<VisibleEntityRanges>, view_query: bevy_ecs::Query<(bevy_ecs::Entity, &bevy_transform::components::GlobalTransform), bevy_ecs::Or<(bevy_ecs::With<crate::camera::Camera>, bevy_ecs::With<crate::ShadowLodOrigin>)>>, par_local: bevy_ecs::Local<bevy_utils::Parallel<Vec<(bevy_ecs::Entity, u32)>>>, entity_query: bevy_ecs::Query<(bevy_ecs::Entity, &bevy_transform::components::GlobalTransform, Option<&crate::primitives::Aabb>, &VisibilityRange), bevy_ecs::Without<crate::visibility::NoCpuCulling>>)
```



