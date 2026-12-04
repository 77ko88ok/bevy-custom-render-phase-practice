**bevy_tasks > slice**

# Module: slice

## Contents

**Traits**

- [`ParallelSlice`](#parallelslice) - Provides functions for mapping read-only slices across a provided [`TaskPool`].
- [`ParallelSliceMut`](#parallelslicemut) - Provides functions for mapping mutable slices across a provided [`TaskPool`].

---

## bevy_tasks::slice::ParallelSlice

*Trait*

Provides functions for mapping read-only slices across a provided [`TaskPool`].

**Methods:**

- `par_chunk_map`: Splits the slice in chunks of size `chunks_size` or less and maps the chunks
- `par_splat_map`: Splits the slice into a maximum of `max_tasks` chunks, and maps the chunks in parallel



## bevy_tasks::slice::ParallelSliceMut

*Trait*

Provides functions for mapping mutable slices across a provided [`TaskPool`].

**Methods:**

- `par_chunk_map_mut`: Splits the slice in chunks of size `chunks_size` or less and maps the chunks
- `par_splat_map_mut`: Splits the slice into a maximum of `max_tasks` chunks, and maps the chunks in parallel



