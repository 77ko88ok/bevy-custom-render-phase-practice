**bevy_world_serialization > world_filter**

# Module: world_filter

## Contents

**Enums**

- [`WorldFilter`](#worldfilter) - A filter used to control which types can be added to a [`DynamicWorld`].

---

## bevy_world_serialization::world_filter::WorldFilter

*Enum*

A filter used to control which types can be added to a [`DynamicWorld`].

This world filter _can_ be used more generically to represent a filter for any given type;
however, note that its intended usage with `DynamicWorld` only considers [components] and [resources].
Adding types that are not a component or resource will have no effect when used with `DynamicWorld`.

[`DynamicWorld`]: crate::DynamicWorld
[components]: bevy_ecs::prelude::Component
[resources]: bevy_ecs::prelude::Resource

**Variants:**
- `Unset` - Represents an unset filter.
- `Allowlist(bevy_platform::collections::HashSet<core::any::TypeId>)` - Contains the set of permitted types by their [`TypeId`].
- `Denylist(bevy_platform::collections::HashSet<core::any::TypeId>)` - Contains the set of prohibited types by their [`TypeId`].

**Methods:**

- `fn allow_all() -> Self` - Creates a filter where all types are allowed.
- `fn deny_all() -> Self` - Creates a filter where all types are denied.
- `fn allow<T>(self: Self) -> Self` - Allow the given type, `T`.
- `fn allow_by_id(self: Self, type_id: TypeId) -> Self` - Allow the given type.
- `fn deny<T>(self: Self) -> Self` - Deny the given type, `T`.
- `fn deny_by_id(self: Self, type_id: TypeId) -> Self` - Deny the given type.
- `fn is_allowed<T>(self: &Self) -> bool` - Returns true if the given type, `T`, is allowed by the filter.
- `fn is_allowed_by_id(self: &Self, type_id: TypeId) -> bool` - Returns true if the given type is allowed by the filter.
- `fn is_denied<T>(self: &Self) -> bool` - Returns true if the given type, `T`, is denied by the filter.
- `fn is_denied_by_id(self: &Self, type_id: TypeId) -> bool` - Returns true if the given type is denied by the filter.
- `fn iter(self: &Self) -> Box<dyn ExactSizeIterator>` - Returns an iterator over the items in the filter.
- `fn len(self: &Self) -> usize` - Returns the number of items in the filter.
- `fn is_empty(self: &Self) -> bool` - Returns true if there are zero items in the filter.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



