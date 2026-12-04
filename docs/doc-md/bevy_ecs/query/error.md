**bevy_ecs > query > error**

# Module: query::error

## Contents

**Structs**

- [`QueryNotDenseError`](#querynotdenseerror) - An error that occurs when creating a contiguous iterator from a non-dense [`Query`](crate::system::Query) or [`QueryState`](crate::query::QueryState) via

**Enums**

- [`QueryEntityError`](#queryentityerror) - An error that occurs when retrieving a specific [`Entity`]'s query result from [`Query`](crate::system::Query) or [`QueryState`](crate::query::QueryState).
- [`QuerySingleError`](#querysingleerror) - An error that occurs when evaluating a [`Query`](crate::system::Query) or [`QueryState`](crate::query::QueryState) as a single expected result via

---

## bevy_ecs::query::error::QueryEntityError

*Enum*

An error that occurs when retrieving a specific [`Entity`]'s query result from [`Query`](crate::system::Query) or [`QueryState`](crate::query::QueryState).

**Variants:**
- `QueryDoesNotMatch(crate::Entity, crate::archetype::ArchetypeId)` - The given [`Entity`]'s components do not match the query.
- `NotSpawned(crate::EntityNotSpawnedError)` - The given [`Entity`] is not spawned.
- `AliasedMutability(crate::Entity)` - The [`Entity`] was requested mutably more than once.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(source: EntityNotSpawnedError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_ecs::query::error::QueryNotDenseError

*Struct*

An error that occurs when creating a contiguous iterator from a non-dense [`Query`](crate::system::Query) or [`QueryState`](crate::query::QueryState) via
[`contiguous_iter`](crate::system::Query::contiguous_iter) or [`contiguous_iter_mut`](crate::system::Query::contiguous_iter_mut).

**Tuple Struct**: `(bevy_utils::prelude::DebugName)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_ecs::query::error::QuerySingleError

*Enum*

An error that occurs when evaluating a [`Query`](crate::system::Query) or [`QueryState`](crate::query::QueryState) as a single expected result via
[`single`](crate::system::Query::single) or [`single_mut`](crate::system::Query::single_mut).

**Variants:**
- `NoEntities(bevy_utils::prelude::DebugName)` - No entity fits the query.
- `MultipleEntities(bevy_utils::prelude::DebugName)` - Multiple entities fit the query.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



