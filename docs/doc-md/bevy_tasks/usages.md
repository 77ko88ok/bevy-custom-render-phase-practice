**bevy_tasks > usages**

# Module: usages

## Contents

**Structs**

- [`AsyncComputeTaskPool`](#asynccomputetaskpool) - A newtype for a task pool for CPU-intensive work that may span across multiple frames
- [`ComputeTaskPool`](#computetaskpool) - A newtype for a task pool for CPU-intensive work that must be completed to
- [`IoTaskPool`](#iotaskpool) - A newtype for a task pool for IO-intensive work (i.e. tasks that spend very little time in a

**Functions**

- [`tick_global_task_pools_on_main_thread`](#tick_global_task_pools_on_main_thread) - A function used by `bevy_app` to tick the global tasks pools on the main thread.

---

## bevy_tasks::usages::AsyncComputeTaskPool

*Struct*

A newtype for a task pool for CPU-intensive work that may span across multiple frames

See [`TaskPool`] documentation for details on Bevy tasks.
Use [`ComputeTaskPool`] if the work must be complete before advancing to the next frame.

**Tuple Struct**: `()`

**Methods:**

- `fn get_or_init<impl FnOnce() -> TaskPool>(f: impl Trait) -> &'static Self` - Gets the global [`AsyncComputeTaskPool`] instance, or initializes it with `f`.
- `fn try_get() -> Option<&'static Self>` - Attempts to get the global [`AsyncComputeTaskPool`] instance, or returns `None` if it is not initialized.
- `fn get() -> &'static Self` - Gets the global [`AsyncComputeTaskPool`] instance.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_tasks::usages::ComputeTaskPool

*Struct*

A newtype for a task pool for CPU-intensive work that must be completed to
deliver the next frame

See [`TaskPool`] documentation for details on Bevy tasks.
[`AsyncComputeTaskPool`] should be preferred if the work does not have to be
completed before the next frame.

**Tuple Struct**: `()`

**Methods:**

- `fn get_or_init<impl FnOnce() -> TaskPool>(f: impl Trait) -> &'static Self` - Gets the global [`ComputeTaskPool`] instance, or initializes it with `f`.
- `fn try_get() -> Option<&'static Self>` - Attempts to get the global [`ComputeTaskPool`] instance, or returns `None` if it is not initialized.
- `fn get() -> &'static Self` - Gets the global [`ComputeTaskPool`] instance.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_tasks::usages::IoTaskPool

*Struct*

A newtype for a task pool for IO-intensive work (i.e. tasks that spend very little time in a
"woken" state)

See [`TaskPool`] documentation for details on Bevy tasks.

**Tuple Struct**: `()`

**Methods:**

- `fn get_or_init<impl FnOnce() -> TaskPool>(f: impl Trait) -> &'static Self` - Gets the global [`IoTaskPool`] instance, or initializes it with `f`.
- `fn try_get() -> Option<&'static Self>` - Attempts to get the global [`IoTaskPool`] instance, or returns `None` if it is not initialized.
- `fn get() -> &'static Self` - Gets the global [`IoTaskPool`] instance.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_tasks::usages::tick_global_task_pools_on_main_thread

*Function*

A function used by `bevy_app` to tick the global tasks pools on the main thread.
This will run a maximum of 100 local tasks per executor per call to this function.

# Warning

This function *must* be called on the main thread, or the task pools will not be updated appropriately.

```rust
fn tick_global_task_pools_on_main_thread()
```



