**bevy_ecs > system > schedule_system**

# Module: system::schedule_system

## Contents

**Structs**

- [`WithInputFromWrapper`](#withinputfromwrapper) - Constructed in [`IntoSystem::with_input_from`].
- [`WithInputWrapper`](#withinputwrapper) - See [`IntoSystem::with_input`] for details.

**Type Aliases**

- [`ScheduleSystem`](#schedulesystem) - Type alias for a `BoxedSystem` that a `Schedule` can store.

---

## bevy_ecs::system::schedule_system::ScheduleSystem

*Type Alias*: `crate::BoxedSystem<(), ()>`

Type alias for a `BoxedSystem` that a `Schedule` can store.



## bevy_ecs::system::schedule_system::WithInputFromWrapper

*Struct*

Constructed in [`IntoSystem::with_input_from`].

**Generic Parameters:**
- S
- T

**Methods:**

- `fn new<M, impl IntoSystem<S::In, S::Out, M, System = S>>(system: impl Trait) -> Self` - Wraps the given system.
- `fn value(self: &Self) -> Option<&T>` - Returns a reference to the input value, if it has been initialized.
- `fn value_mut(self: & mut Self) -> Option<& mut T>` - Returns a mutable reference to the input value, if it has been initialized.

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn flags(self: &Self) -> SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, _input: SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut World)`
  - `fn queue_deferred(self: & mut Self, world: DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: CheckChangeTicks)`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, last_run: Tick)`



## bevy_ecs::system::schedule_system::WithInputWrapper

*Struct*

See [`IntoSystem::with_input`] for details.

**Generic Parameters:**
- S
- T

**Methods:**

- `fn new<M, impl IntoSystem<S::In, S::Out, M, System = S>>(system: impl Trait, value: T) -> Self` - Wraps the given system with the given input value.
- `fn value(self: &Self) -> &T` - Returns a reference to the input value.
- `fn value_mut(self: & mut Self) -> & mut T` - Returns a mutable reference to the input value.

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn flags(self: &Self) -> SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, _input: SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut World)`
  - `fn queue_deferred(self: & mut Self, world: DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: CheckChangeTicks)`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, last_run: Tick)`



