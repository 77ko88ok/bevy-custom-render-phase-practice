**bevy_tasks > iter > adapters**

# Module: iter::adapters

## Contents

**Structs**

- [`Chain`](#chain) - Chains two [`ParallelIterator`]s `T` and `U`, first returning
- [`Cloned`](#cloned) - Clones a [`ParallelIterator`] `P`'s returned values.
- [`Copied`](#copied) - Copies a [`ParallelIterator`] `P`'s returned values.
- [`Cycle`](#cycle) - Cycles a [`ParallelIterator`] `P` indefinitely.
- [`Filter`](#filter) - Filters a [`ParallelIterator`] `P` using the provided predicate `F`.
- [`FilterMap`](#filtermap) - Filter-maps a [`ParallelIterator`] `P` using the provided function `F`.
- [`FlatMap`](#flatmap) - Flat-maps a [`ParallelIterator`] `P` using the provided function `F`.
- [`Flatten`](#flatten) - Flattens a [`ParallelIterator`] `P`.
- [`Fuse`](#fuse) - Fuses a [`ParallelIterator`] `P`, ensuring once it returns [`None`] once, it always
- [`Inspect`](#inspect) - Inspects a [`ParallelIterator`] `P` using the provided function `F`.
- [`Map`](#map) - Maps a [`ParallelIterator`] `P` using the provided function `F`.

---

## bevy_tasks::iter::adapters::Chain

*Struct*

Chains two [`ParallelIterator`]s `T` and `U`, first returning
batches from `T`, and then from `U`.

**Generic Parameters:**
- T
- U



## bevy_tasks::iter::adapters::Cloned

*Struct*

Clones a [`ParallelIterator`] `P`'s returned values.

**Generic Parameters:**
- P



## bevy_tasks::iter::adapters::Copied

*Struct*

Copies a [`ParallelIterator`] `P`'s returned values.

**Generic Parameters:**
- P



## bevy_tasks::iter::adapters::Cycle

*Struct*

Cycles a [`ParallelIterator`] `P` indefinitely.

**Generic Parameters:**
- P



## bevy_tasks::iter::adapters::Filter

*Struct*

Filters a [`ParallelIterator`] `P` using the provided predicate `F`.

**Generic Parameters:**
- P
- F



## bevy_tasks::iter::adapters::FilterMap

*Struct*

Filter-maps a [`ParallelIterator`] `P` using the provided function `F`.

**Generic Parameters:**
- P
- F



## bevy_tasks::iter::adapters::FlatMap

*Struct*

Flat-maps a [`ParallelIterator`] `P` using the provided function `F`.

**Generic Parameters:**
- P
- F



## bevy_tasks::iter::adapters::Flatten

*Struct*

Flattens a [`ParallelIterator`] `P`.

**Generic Parameters:**
- P



## bevy_tasks::iter::adapters::Fuse

*Struct*

Fuses a [`ParallelIterator`] `P`, ensuring once it returns [`None`] once, it always
returns [`None`].

**Generic Parameters:**
- P



## bevy_tasks::iter::adapters::Inspect

*Struct*

Inspects a [`ParallelIterator`] `P` using the provided function `F`.

**Generic Parameters:**
- P
- F



## bevy_tasks::iter::adapters::Map

*Struct*

Maps a [`ParallelIterator`] `P` using the provided function `F`.

**Generic Parameters:**
- P
- F



