**bevy_extract > extract_instances**

# Module: extract_instances

## Contents

**Structs**

- [`ExtractInstancesPlugin`](#extractinstancesplugin) - This plugin extracts one or more components into the "sub world" as
- [`ExtractedInstances`](#extractedinstances) - Stores all extract instances of a type in the sub world.

**Traits**

- [`ExtractInstance`](#extractinstance) - Describes how to extract data needed for processing from a component or

---

## bevy_extract::extract_instances::ExtractInstance

*Trait*

Describes how to extract data needed for processing from a component or
components.

Before processing, any applicable components will be transferred from the
main world to the sub world in the [`ExtractSchedule`] step.

This is essentially the same as
[`ExtractComponent`](crate::extract_component::ExtractComponent), but
higher-performance because it avoids the ECS overhead.

**Methods:**

- `QueryData`: ECS [`ReadOnlyQueryData`] to fetch the components to extract.
- `QueryFilter`: Filters the entities with additional constraints.
- `extract`: Defines how the component is transferred into the "sub world".



## bevy_extract::extract_instances::ExtractInstancesPlugin

*Struct*

This plugin extracts one or more components into the "sub world" as
extracted instances.

Therefore it sets up the [`ExtractSchedule`] step for the specified
[`ExtractedInstances`].

**Generic Parameters:**
- EI
- L

**Methods:**

- `fn new() -> Self` - Creates a new [`ExtractInstancesPlugin`] that unconditionally extracts to
- `fn extract_visible() -> Self` - Creates a new [`ExtractInstancesPlugin`] that extracts to the sub world

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_extract::extract_instances::ExtractedInstances

*Struct*

Stores all extract instances of a type in the sub world.

**Generic Parameters:**
- EI
- L

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



