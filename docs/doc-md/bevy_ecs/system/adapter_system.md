**bevy_ecs > system > adapter_system**

# Module: system::adapter_system

## Contents

**Structs**

- [`AdapterSystem`](#adaptersystem) - A [`System`] that takes the output of `S` and transforms it by applying `Func` to it.
- [`IntoAdapterSystem`](#intoadaptersystem) - An [`IntoSystem`] creating an instance of [`AdapterSystem`].

**Traits**

- [`Adapt`](#adapt) - Customizes the behavior of an [`AdapterSystem`]

---

## bevy_ecs::system::adapter_system::Adapt

*Trait*

Customizes the behavior of an [`AdapterSystem`]

# Examples

```
# use bevy_ecs::prelude::*;
use bevy_ecs::system::{Adapt, AdapterSystem, RunSystemError};

// A system adapter that inverts the result of a system.
// NOTE: Instead of manually implementing this, you can just use `bevy_ecs::schedule::common_conditions::not`.
pub type NotSystem<S> = AdapterSystem<NotMarker, S>;

// This struct is used to customize the behavior of our adapter.
pub struct NotMarker;

impl<S> Adapt<S> for NotMarker
where
    S: System,
    S::Out: std::ops::Not,
{
    type In = S::In;
    type Out = <S::Out as std::ops::Not>::Output;

    fn adapt(
        &mut self,
        input: <Self::In as SystemInput>::Inner<'_>,
        run_system: impl FnOnce(SystemIn<'_, S>) -> Result<S::Out, RunSystemError>,
    ) -> Result<Self::Out, RunSystemError> {
        let result = run_system(input)?;
        Ok(!result)
    }
}
# let mut world = World::new();
# let mut system = NotSystem::new(NotMarker, IntoSystem::into_system(|| false), "".into());
# system.initialize(&mut world);
# assert!(system.run((), &mut world).unwrap());
```

**Methods:**

- `In`: The [input](System::In) type for an [`AdapterSystem`].
- `Out`: The [output](System::Out) type for an [`AdapterSystem`].
- `adapt`: When used in an [`AdapterSystem`], this function customizes how the system



## bevy_ecs::system::adapter_system::AdapterSystem

*Struct*

A [`System`] that takes the output of `S` and transforms it by applying `Func` to it.

**Generic Parameters:**
- Func
- S

**Methods:**

- `fn new(func: Func, system: S, name: DebugName) -> Self` - Creates a new [`System`] that uses `func` to adapt `system`, via the [`Adapt`] trait.

**Traits:** ReadOnlySystem

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn flags(self: &Self) -> super::SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, input: SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut crate::World)`
  - `fn queue_deferred(self: & mut Self, world: crate::world::DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut crate::World) -> crate::system::SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: crate::change_detection::CheckChangeTicks)`
  - `fn default_system_sets(self: &Self) -> Vec<InternedSystemSet>`
  - `fn get_last_run(self: &Self) -> crate::change_detection::Tick`
  - `fn set_last_run(self: & mut Self, last_run: crate::change_detection::Tick)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::system::adapter_system::IntoAdapterSystem

*Struct*

An [`IntoSystem`] creating an instance of [`AdapterSystem`].

**Generic Parameters:**
- Func
- S

**Methods:**

- `fn new(func: Func, system: S) -> Self` - Creates a new [`IntoSystem`] that uses `func` to adapt `system`, via the [`Adapt`] trait.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IntoSystem**
  - `fn into_system(this: Self) -> <Self as >::System`



