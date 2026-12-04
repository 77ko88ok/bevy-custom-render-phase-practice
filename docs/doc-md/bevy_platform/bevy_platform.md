**bevy_platform**

# Module: bevy_platform

## Contents

**Modules**

- [`cell`](#cell) - Provides cell primitives.
- [`cfg`](#cfg) - Provides helpful configuration macros, allowing detection of platform features such as
- [`collections`](#collections) - Provides [`HashMap`] and [`HashSet`] from [`hashbrown`] with some customized defaults.
- [`dirs`](#dirs) - APIs that return the location of standard user directories.
- [`future`](#future) - Platform-aware future utilities.
- [`hash`](#hash) - Provides replacements for `std::hash` items using [`foldhash`].
- [`prelude`](#prelude) - Frequently used items which would typically be included in most contexts.
- [`sync`](#sync) - Provides various synchronization alternatives to language primitives.
- [`thread`](#thread) - Provides `sleep` for all platforms.
- [`time`](#time) - Provides `Instant` for all platforms.

---

## Module: cell

Provides cell primitives.

This is a drop-in replacement for `std::cell::SyncCell`/`std::cell::SyncUnsafeCell`.



## Module: cfg

Provides helpful configuration macros, allowing detection of platform features such as
[`alloc`](crate::cfg::alloc) or [`std`](crate::cfg::std) without explicit features.



## Module: collections

Provides [`HashMap`] and [`HashSet`] from [`hashbrown`] with some customized defaults.

Also provides the [`HashTable`] type, which is specific to [`hashbrown`].

Provides [`AlignedVec`] based on [rkyv::util::AlignedVec](https://github.com/rkyv/rkyv/blob/main/rkyv/src/util/alloc/aligned_vec.rs)'s implementation but the alignment can be set at runtime.



## Module: dirs

APIs that return the location of standard user directories.



## Module: future

Platform-aware future utilities.



## Module: hash

Provides replacements for `std::hash` items using [`foldhash`].

Also provides some additional items beyond the standard library.



## Module: prelude

Frequently used items which would typically be included in most contexts.

When adding `no_std` support to a crate for the first time, often there's a substantial refactor
required due to the change in implicit prelude from `std::prelude` to `core::prelude`.
This unfortunately leaves out many items from `alloc`, even if the crate unconditionally
includes that crate.

This prelude aims to ease the transition by re-exporting items from `alloc` which would
otherwise be included in the `std` implicit prelude.



## Module: sync

Provides various synchronization alternatives to language primitives.

Currently missing from this module are the following items:
* `Condvar`
* `WaitTimeoutResult`
* `mpsc`

Otherwise, this is a drop-in replacement for `std::sync`.



## Module: thread

Provides `sleep` for all platforms.



## Module: time

Provides `Instant` for all platforms.



