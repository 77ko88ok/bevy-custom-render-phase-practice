**bevy_ecs > schedule > executor > multi_threaded**

# Module: schedule::executor::multi_threaded

## Contents

**Structs**

- [`MainThreadExecutor`](#mainthreadexecutor) - New-typed [`ThreadExecutor`] [`Resource`] that is used to run systems on the main thread
- [`MultiThreadedExecutor`](#multithreadedexecutor) - Runs the schedule using a thread pool. Non-conflicting systems can run in parallel.

---

## bevy_ecs::schedule::executor::multi_threaded::MainThreadExecutor

*Struct*

New-typed [`ThreadExecutor`] [`Resource`] that is used to run systems on the main thread

**Tuple Struct**: `(bevy_platform::sync::Arc<bevy_tasks::ThreadExecutor<'static>>)`

**Methods:**

- `fn new() -> Self` - Creates a new executor that can be used to run systems on the main thread.

**Traits:** Resource

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_ecs::schedule::executor::multi_threaded::MultiThreadedExecutor

*Struct*

Runs the schedule using a thread pool. Non-conflicting systems can run in parallel.

**Methods:**

- `fn new() -> Self` - Creates a new `multi_threaded` executor for use with a [`Schedule`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **SystemExecutor**
  - `fn init(self: & mut Self, schedule: &SystemSchedule)`
  - `fn run(self: & mut Self, schedule: & mut SystemSchedule, world: & mut World, _skip_systems: Option<&FixedBitSet>, error_handler: ErrorHandler)`
  - `fn set_apply_final_deferred(self: & mut Self, value: bool)`



