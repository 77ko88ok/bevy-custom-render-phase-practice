**bevy_app > task_pool_plugin**

# Module: task_pool_plugin

## Contents

**Structs**

- [`TaskPoolOptions`](#taskpooloptions) - Helper for configuring and creating the default task pools. For end-users who want full control,
- [`TaskPoolPlugin`](#taskpoolplugin) - Setup of default task pools: [`AsyncComputeTaskPool`], [`ComputeTaskPool`], [`IoTaskPool`].
- [`TaskPoolThreadAssignmentPolicy`](#taskpoolthreadassignmentpolicy) - Defines a simple way to determine how many threads to use given the number of remaining cores

---

## bevy_app::task_pool_plugin::TaskPoolOptions

*Struct*

Helper for configuring and creating the default task pools. For end-users who want full control,
set up [`TaskPoolPlugin`]

**Fields:**
- `min_total_threads: usize` - If the number of physical cores is less than `min_total_threads`, force using
- `max_total_threads: usize` - If the number of physical cores is greater than `max_total_threads`, force using
- `io: TaskPoolThreadAssignmentPolicy` - Used to determine number of IO threads to allocate
- `async_compute: TaskPoolThreadAssignmentPolicy` - Used to determine number of async compute threads to allocate
- `compute: TaskPoolThreadAssignmentPolicy` - Used to determine number of compute threads to allocate

**Methods:**

- `fn with_num_threads(thread_count: usize) -> Self` - Create a configuration that forces using the given number of threads.
- `fn create_default_pools(self: &Self)` - Inserts the default thread pools into the given resource map based on the configured values

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_app::task_pool_plugin::TaskPoolPlugin

*Struct*

Setup of default task pools: [`AsyncComputeTaskPool`], [`ComputeTaskPool`], [`IoTaskPool`].

**Fields:**
- `task_pool_options: TaskPoolOptions` - Options for the [`TaskPool`](bevy_tasks::TaskPool) created at application start.

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, _app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_app::task_pool_plugin::TaskPoolThreadAssignmentPolicy

*Struct*

Defines a simple way to determine how many threads to use given the number of remaining cores
and number of total cores

**Fields:**
- `min_threads: usize` - Force using at least this many threads
- `max_threads: usize` - Under no circumstance use more than this many threads for this pool
- `percent: f32` - Target using this percentage of total cores, clamped by `min_threads` and `max_threads`. It is
- `on_thread_spawn: Option<bevy_platform::sync::Arc<dyn Fn>>` - Callback that is invoked once for every created thread as it starts.
- `on_thread_destroy: Option<bevy_platform::sync::Arc<dyn Fn>>` - Callback that is invoked once for every created thread as it terminates

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



