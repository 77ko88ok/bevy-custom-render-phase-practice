**bevy_ecs > schedule > executor > single_threaded**

# Module: schedule::executor::single_threaded

## Contents

**Structs**

- [`SingleThreadedExecutor`](#singlethreadedexecutor) - Runs the schedule using a single thread.

---

## bevy_ecs::schedule::executor::single_threaded::SingleThreadedExecutor

*Struct*

Runs the schedule using a single thread.

Useful if you're dealing with a single-threaded environment, saving your threads for
other things, or just trying minimize overhead.

**Methods:**

- `fn new() -> Self` - Creates a new single-threaded executor for use in a [`Schedule`].

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **SystemExecutor**
  - `fn init(self: & mut Self, schedule: &SystemSchedule)`
  - `fn run(self: & mut Self, schedule: & mut SystemSchedule, world: & mut World, _skip_systems: Option<&FixedBitSet>, error_handler: ErrorHandler)`
  - `fn set_apply_final_deferred(self: & mut Self, apply_final_deferred: bool)`



