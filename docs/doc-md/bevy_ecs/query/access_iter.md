**bevy_ecs > query > access_iter**

# Module: query::access_iter

## Contents

**Structs**

- [`AccessConflictError`](#accessconflicterror) - Error returned from [`EcsAccessType::is_compatible`]

**Enums**

- [`EcsAccessLevel`](#ecsaccesslevel) - The way the data will be accessed and whether we take access on all the components on
- [`EcsAccessType`](#ecsaccesstype) - The data storage type that is being accessed.
- [`QueryAccessError`](#queryaccesserror) - Error indicating the entity does not have all requested component ids.

**Functions**

- [`has_conflicts`](#has_conflicts) - Check `Q` for internal conflicts, panicking if there are any.

---

## bevy_ecs::query::access_iter::AccessConflictError

*Struct*

Error returned from [`EcsAccessType::is_compatible`]

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_ecs::query::access_iter::EcsAccessLevel

*Enum*

The way the data will be accessed and whether we take access on all the components on
an entity or just one component.

**Variants:**
- `Read(crate::ComponentId)` - Reads [`Component`](crate::prelude::Component) with [`ComponentId`]
- `Write(crate::ComponentId)` - Writes [`Component`](crate::prelude::Component) with [`ComponentId`]
- `ReadAll` - Potentially reads all [`Component`](crate::prelude::Component)'s in the [`World`](crate::prelude::World)
- `WriteAll` - Potentially writes all [`Component`](crate::prelude::Component)'s in the [`World`](crate::prelude::World)

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_ecs::query::access_iter::EcsAccessType

*Enum*

The data storage type that is being accessed.

**Generic Parameters:**
- 'a

**Variants:**
- `Component(EcsAccessLevel)` - Accesses [`Component`](crate::prelude::Component) data
- `Access(&'a crate::Access)` - borrowed access from [`WorldQuery::State`](crate::query::WorldQuery)
- `Empty` - Does not access any data that can conflict.

**Methods:**

- `fn is_compatible(self: &Self, other: Self) -> Result<(), AccessConflictError>` - Returns `Ok(())` if `self` and `other` are compatible. Returns a [`AccessConflictError`] otherwise.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::query::access_iter::QueryAccessError

*Enum*

Error indicating the entity does not have all requested component ids.

**Variants:**
- `ComponentNotRegistered` - Component was not registered on world
- `EntityDoesNotMatch` - Entity did not have the requested components

**Traits:** Copy, Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## bevy_ecs::query::access_iter::has_conflicts

*Function*

Check `Q` for internal conflicts, panicking if there are any.

Returns an error if not all components are registered.

```rust
fn has_conflicts<Q>(components: &crate::Components) -> Result<(), QueryAccessError>
```



