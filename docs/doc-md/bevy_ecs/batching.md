**bevy_ecs > batching**

# Module: batching

## Contents

**Structs**

- [`BatchingStrategy`](#batchingstrategy) - Dictates how a parallel operation chunks up large quantities

---

## bevy_ecs::batching::BatchingStrategy

*Struct*

Dictates how a parallel operation chunks up large quantities
during iteration.

A parallel query will chunk up large tables and archetypes into
chunks of at most a certain batch size. Similarly, a parallel event
reader will chunk up the remaining events.

By default, this batch size is automatically determined by dividing
the size of the largest matched archetype by the number
of threads (rounded up). This attempts to minimize the overhead of scheduling
tasks onto multiple threads, but assumes each entity has roughly the
same amount of work to be done, which may not hold true in every
workload.

See [`Query::par_iter`], [`MessageReader::par_read`] for more information.

[`Query::par_iter`]: crate::system::Query::par_iter
[`MessageReader::par_read`]: crate::message::MessageReader::par_read

**Fields:**
- `batch_size_limits: core::ops::Range<usize>` - The upper and lower limits for a batch of items.
- `batches_per_thread: usize` - The number of batches per thread in the [`ComputeTaskPool`].

**Methods:**

- `fn new() -> Self` - Creates a new unconstrained default batching strategy.
- `fn fixed(batch_size: usize) -> Self` - Declares a batching strategy with a fixed batch size.
- `fn min_batch_size(self: Self, batch_size: usize) -> Self` - Configures the minimum allowed batch size of this instance.
- `fn max_batch_size(self: Self, batch_size: usize) -> Self` - Configures the maximum allowed batch size of this instance.
- `fn batches_per_thread(self: Self, batches_per_thread: usize) -> Self` - Configures the number of batches to assign to each thread for this instance.
- `fn calc_batch_size<impl FnOnce() -> usize>(self: &Self, max_items: impl Trait, thread_count: usize) -> usize` - Calculate the batch size according to the given thread count and max item count.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



