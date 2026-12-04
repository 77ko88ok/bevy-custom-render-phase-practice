**bevy_ecs > schedule > executor**

# Module: schedule::executor

## Contents

**Structs**

- [`ApplyDeferred`](#applydeferred) - A special [`System`] that instructs the executor to call
- [`SystemSchedule`](#systemschedule) - Holds systems and conditions of a [`Schedule`](super::Schedule) sorted in topological order

**Functions**

- [`default_executor`](#default_executor) - Returns the default executor for the current platform.

**Traits**

- [`SystemExecutor`](#systemexecutor) - Types that can run a [`SystemSchedule`] on a [`World`].

---

## bevy_ecs::schedule::executor::ApplyDeferred

*Struct*

A special [`System`] that instructs the executor to call
[`System::apply_deferred`] on the systems that have run but not applied
their [`Deferred`] system parameters (like [`Commands`]) or other system buffers.

## Scheduling

`ApplyDeferred` systems are scheduled *by default*
- later in the same schedule run (for example, if a system with `Commands` param
  is scheduled in `Update`, all the changes will be visible in `PostUpdate`)
- between systems with dependencies if the dependency [has deferred buffers]
  (if system `bar` directly or indirectly depends on `foo`, and `foo` uses
  `Commands` param, changes to the world in `foo` will be visible in `bar`)

## Notes
- This system (currently) does nothing if it's called manually or wrapped
  inside a [`PipeSystem`].
- Modifying a [`Schedule`] may change the order buffers are applied.

[`System::apply_deferred`]: crate::system::System::apply_deferred
[`Deferred`]: crate::system::Deferred
[`Commands`]: crate::prelude::Commands
[has deferred buffers]: crate::system::System::has_deferred
[`PipeSystem`]: crate::system::PipeSystem
[`Schedule`]: super::Schedule

**Unit Struct**

**Trait Implementations:**

- **IntoSystemSet**
  - `fn into_system_set(self: Self) -> <Self as >::Set`
- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn flags(self: &Self) -> SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, _input: SystemIn<Self>, _world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn run(self: & mut Self, _input: SystemIn<Self>, _world: & mut World) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, _world: & mut World)`
  - `fn queue_deferred(self: & mut Self, _world: DeferredWorld)`
  - `fn initialize(self: & mut Self, _world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, _check: CheckChangeTicks)`
  - `fn default_system_sets(self: &Self) -> Vec<InternedSystemSet>`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, _last_run: Tick)`



## bevy_ecs::schedule::executor::SystemExecutor

*Trait*

Types that can run a [`SystemSchedule`] on a [`World`].

**Methods:**

- `init`: Called once after the schedule is built or rebuilt.
- `run`: Runs the systems in the schedule.
- `set_apply_final_deferred`: Sets whether deferred system buffers should be applied after all systems have run.



## bevy_ecs::schedule::executor::SystemSchedule

*Struct*

Holds systems and conditions of a [`Schedule`](super::Schedule) sorted in topological order
(along with dependency information for `multi_threaded` execution).

Since the arrays are sorted in the same order, elements are referenced by their index.
[`FixedBitSet`] is used as a smaller, more efficient substitute of `HashSet<usize>`.

**Methods:**

- `fn new() -> Self` - Creates an empty [`SystemSchedule`].
- `fn systems_mut(self: & mut Self) -> & mut Vec<SystemWithAccess>` - Accessor to allow running systems from a custom executor

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::schedule::executor::default_executor

*Function*

Returns the default executor for the current platform.

On Wasm or when the `multi_threaded` feature is disabled, this returns a
[`SingleThreadedExecutor`]. Otherwise it returns a [`MultiThreadedExecutor`].

```rust
fn default_executor() -> alloc::boxed::Box<dyn SystemExecutor>
```



