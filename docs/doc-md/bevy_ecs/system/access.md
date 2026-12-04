**bevy_ecs > system > access**

# Module: system::access

## Contents

**Enums**

- [`SystemAccess`](#systemaccess) - Represents the access a [`System`] requires to the [`World`].

---

## bevy_ecs::system::access::SystemAccess

*Enum*

Represents the access a [`System`] requires to the [`World`].

[`System`]: crate::system::System
[`World`]: crate::world::World

**Variants:**
- `None` - The system does not access the world at all.
- `Shared(crate::FilteredAccessSet)` - The system requires shared access to the world, which means it can run
- `Exclusive` - The system requires exclusive access to the world, meaning no other

**Methods:**

- `fn is_none(self: &Self) -> bool` - Returns true if the system does not access the world at all, so it can run
- `fn is_shared(self: &Self) -> bool` - Returns true if the system requires shared access to the world, which
- `fn is_exclusive(self: &Self) -> bool` - Returns true if the system requires exclusive access to the world.
- `fn is_compatible(self: &Self, other: &Self) -> bool` - Returns true if this system's access is compatible with the other
- `fn get_conflicts_single(self: &Self, filtered_access: &FilteredAccess) -> AccessConflicts` - Returns the conflicts between the system's current access and the
- `fn get_conflicts(self: &Self, other: &Self) -> AccessConflicts` - Returns the conflicts between the system's current access and another
- `fn to_filtered_access_set(self: &Self) -> Cow<FilteredAccessSet>` - Converts the system's current access into a [`FilteredAccessSet`].
- `fn require_shared_access<T>(self: & mut Self, system_meta: &SystemMeta) -> & mut FilteredAccessSet` - Marks the system as requiring shared access to the world, which means it
- `fn require_exclusive_access<T>(self: & mut Self, system_meta: &SystemMeta)` - Marks the system as requiring exclusive access to the world, meaning no
- `fn try_add(self: & mut Self, filtered_access: FilteredAccess) -> Result<(), AccessConflicts>` - Attempts to add the provided [`FilteredAccess`] to the system's current access.
- `fn ensure_filtered_access(self: & mut Self, filtered_access: FilteredAccess)` - Marks the system as requiring access to certain or all components or
- `fn ensure_metadata_access(self: & mut Self)` - Marks the system as requiring access to [`World`] metadata
- `fn extend(self: & mut Self, other: Self)` - Merges the provided [`SystemAccess`] into the system's current access.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



