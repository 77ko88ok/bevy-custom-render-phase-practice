**bevy_extract > extract_plugin**

# Module: extract_plugin

## Contents

**Structs**

- [`ExtractPlugin`](#extractplugin) - Plugin that sets up the sub app for the [`AppLabel`] and handles extracting data from the
- [`ExtractSchedule`](#extractschedule) - Schedule in which data from the main world is 'extracted' into the sub world.
- [`MainWorld`](#mainworld) - The simulation [`World`] of the application, stored as a resource.

**Functions**

- [`extract`](#extract) - Executes the [`ExtractSchedule`] step of the processor.

---

## bevy_extract::extract_plugin::ExtractPlugin

*Struct*

Plugin that sets up the sub app for the [`AppLabel`] and handles extracting data from the
main world to the sub world.

**Generic Parameters:**
- L

**Fields:**
- `pre_extract: fn(...)` - Function that gets run at the beginning of each extraction.
- `base_schedule: fn(...)`
- `schedule_label: bevy_ecs::InternedScheduleLabel`
- `extract_set: bevy_ecs::InternedSystemSet`
- `despawn_set: bevy_ecs::InternedSystemSet`

**Methods:**

- `fn new(pre_extract: fn(...), base_schedule: fn(...), schedule_label: InternedScheduleLabel, extract_set: InternedSystemSet, despawn_set: InternedSystemSet) -> Self`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`



## bevy_extract::extract_plugin::ExtractSchedule

*Struct*

Schedule in which data from the main world is 'extracted' into the sub world.

This step should be kept as short as possible to increase the "pipelining potential" for
running the next frame while processing the current frame.

This schedule is run on the sub world, but it also has access to the main world.
See [`MainWorld`] and [`Extract`](crate::Extract) for details on how to access main world data from this schedule.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> alloc::boxed::Box<dyn bevy_ecs::schedule::ScheduleLabel>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_extract::extract_plugin::MainWorld

*Struct*

The simulation [`World`] of the application, stored as a resource.

This resource is only available during [`ExtractSchedule`] and not
during command application of that schedule.
See [`Extract`](crate::Extract) for more details.

**Tuple Struct**: `()`

**Traits:** Resource

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_extract::extract_plugin::extract

*Function*

Executes the [`ExtractSchedule`] step of the processor.
This updates the sub world with the extracted ECS data of the current frame.

```rust
fn extract(main_world: & mut bevy_ecs::World, sub_world: & mut bevy_ecs::World)
```



