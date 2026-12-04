**bevy_ecs > query > access**

# Module: query::access

## Contents

**Structs**

- [`Access`](#access) - Tracks read and write access to specific elements in a collection.
- [`AccessFilters`](#accessfilters) - A clause in disjunctive normal form that filters entities by their components.
- [`ComponentIdIter`](#componentiditer) - An iterator of [`ComponentId`]s.
- [`ComponentIdSet`](#componentidset) - A set of [`ComponentId`]s.
- [`FilteredAccess`](#filteredaccess) - An [`Access`] that has been filtered to include and exclude certain combinations of elements.
- [`FilteredAccessSet`](#filteredaccessset) - A collection of [`FilteredAccess`] instances.
- [`UnboundedAccessError`](#unboundedaccesserror) - Error returned when attempting to iterate over items included in an [`Access`]

**Enums**

- [`AccessConflicts`](#accessconflicts) - Records how two accesses conflict with each other
- [`ComponentAccessKind`](#componentaccesskind) - Describes the level of access for a particular component as defined in an [`Access`].
- [`InvertibleComponentIdSet`](#invertiblecomponentidset) - A set of bits that is either a finite set, or the set complement of a finite set.

---

## bevy_ecs::query::access::Access

*Struct*

Tracks read and write access to specific elements in a collection.

Used internally to ensure soundness during system initialization and execution.
See the [`is_compatible`](Access::is_compatible) and [`get_conflicts`](Access::get_conflicts) functions.

**Methods:**

- `fn new() -> Self` - Creates an empty [`Access`] collection.
- `fn add_read(self: & mut Self, index: ComponentId)` - Adds access to the component given by `index`.
- `fn add_write(self: & mut Self, index: ComponentId)` - Adds exclusive access to the component given by `index`.
- `fn remove_read(self: & mut Self, index: ComponentId)` - Removes read access to the component given by `index`.
- `fn remove_write(self: & mut Self, index: ComponentId)` - Removes write access to the component given by `index`.
- `fn add_archetypal(self: & mut Self, index: ComponentId)` - Adds an archetypal (indirect) access to the component given by `index`.
- `fn has_read(self: &Self, index: ComponentId) -> bool` - Returns `true` if this can access the component given by `index`.
- `fn has_any_read(self: &Self) -> bool` - Returns `true` if this can access any component.
- `fn has_write(self: &Self, index: ComponentId) -> bool` - Returns `true` if this can exclusively access the component given by `index`.
- `fn has_any_write(self: &Self) -> bool` - Returns `true` if this accesses any component mutably.
- `fn has_archetypal(self: &Self, index: ComponentId) -> bool` - Returns true if this has an archetypal (indirect) access to the component given by `index`.
- `fn read_all(self: & mut Self)` - Sets this as having access to all components (i.e. `EntityRef` and `&World`).
- `fn write_all(self: & mut Self)` - Sets this as having mutable access to all components (i.e. `EntityMut` and `&mut World`).
- `fn has_read_all(self: &Self) -> bool` - Returns `true` if this has access to all components (i.e. `EntityRef` and `&World`).
- `fn has_write_all(self: &Self) -> bool` - Returns `true` if this has write access to all components (i.e. `EntityMut` and `&mut World`).
- `fn clear_writes(self: & mut Self)` - Removes all writes.
- `fn clear(self: & mut Self)` - Removes all accesses.
- `fn extend(self: & mut Self, other: &Access)` - Adds all access from `other`.
- `fn remove_conflicting_access(self: & mut Self, other: &Access)` - Removes any access from `self` that would conflict with `other`.
- `fn is_compatible(self: &Self, other: &Access) -> bool` - Returns `true` if the access and `other` can be active at the same time.
- `fn is_subset(self: &Self, other: &Access) -> bool` - Returns `true` if the set is a subset of another, i.e. `other` contains
- `fn get_conflicts(self: &Self, other: &Access) -> AccessConflicts` - Returns a vector of elements that the access and `other` cannot access at the same time.
- `fn archetypal(self: &Self) -> &ComponentIdSet` - Returns the indices of the components that this has an archetypal access to.
- `fn try_reads_and_writes(self: &Self) -> Result<&ComponentIdSet, UnboundedAccessError>` - Returns the set of components with read access,
- `fn reads(self: &Self) -> &InvertibleComponentIdSet` - Returns the set of components with read or write access.
- `fn try_writes(self: &Self) -> Result<&ComponentIdSet, UnboundedAccessError>` - Returns the set of components with write access,
- `fn writes(self: &Self) -> &InvertibleComponentIdSet` - Returns the set of components with write access.
- `fn try_iter_access(self: &Self) -> Result<impl Trait, UnboundedAccessError>` - Returns an iterator over the component IDs and their [`ComponentAccessKind`].

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::query::access::AccessConflicts

*Enum*

Records how two accesses conflict with each other

**Variants:**
- `All` - Conflict is for all indices
- `Individual(ComponentIdSet)` - There is a conflict for a subset of indices

**Methods:**

- `fn is_empty(self: &Self) -> bool` - Returns true if there are no conflicts present

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(value: ComponentIdSet) -> Self`
- **From**
  - `fn from(value: Vec<ComponentId>) -> Self`



## bevy_ecs::query::access::AccessFilters

*Struct*

A clause in disjunctive normal form that filters entities by their components.
An [`AccessFilters`] matches entities that have *all* the components in the
`with` filters and *none* of the components in the `without` filters.

**Methods:**

- `fn with(self: &Self) -> &ComponentIdSet` - The set of components that must all be present for this [`AccessFilters`] to match.
- `fn without(self: &Self) -> &ComponentIdSet` - The set of components that must all be absent for this [`AccessFilters`] to match.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`



## bevy_ecs::query::access::ComponentAccessKind

*Enum*

Describes the level of access for a particular component as defined in an [`Access`].

**Variants:**
- `Archetypal(crate::component::ComponentId)` - Archetypical access, such as `Has<Foo>`.
- `Shared(crate::component::ComponentId)` - Shared access, such as `&Foo`.
- `Exclusive(crate::component::ComponentId)` - Exclusive access, such as `&mut Foo`.

**Methods:**

- `fn index(self: &Self) -> &ComponentId` - Gets the index of this `ComponentAccessKind`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::query::access::ComponentIdIter

*Struct*

An iterator of [`ComponentId`]s.

This is equivalent to `map(ComponentId::new)`,
but is a named type to allow it to be used in associated types.

**Generic Parameters:**
- I

**Tuple Struct**: `()`

**Traits:** FusedIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## bevy_ecs::query::access::ComponentIdSet

*Struct*

A set of [`ComponentId`]s.

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Create a new empty `ComponentIdSet`.
- `fn insert(self: & mut Self, index: ComponentId)` - Adds a [`ComponentId`] to the set.
- `fn remove(self: & mut Self, index: ComponentId)` - Removes a [`ComponentId`] from the set.
- `fn clear(self: & mut Self)` - Removes all [`ComponentId`]s from the set.
- `fn contains(self: &Self, index: ComponentId) -> bool` - Returns `true` if the [`ComponentId`] is in the set.
- `fn is_disjoint(self: &Self, other: &ComponentIdSet) -> bool` - Returns `true` if `self` has no elements in common with `other`. This
- `fn is_subset(self: &Self, other: &ComponentIdSet) -> bool` - Returns `true` if the set is a subset of another, i.e. `other` contains
- `fn is_clear(self: &Self) -> bool` - Returns `true` if the set is empty.
- `fn iter(self: &Self) -> ComponentIdIter<Ones>` - Iterates the [`ComponentId`]s in the set.
- `fn union<'a>(self: &'a Self, other: &'a ComponentIdSet) -> ComponentIdIter<Union<'a>>` - Returns a lazy iterator over the union of two [`ComponentIdSet`]s.
- `fn intersection<'a>(self: &'a Self, other: &'a ComponentIdSet) -> ComponentIdIter<Intersection<'a>>` - Returns a lazy iterator over the intersection of two [`ComponentIdSet`]s.
- `fn difference<'a>(self: &'a Self, other: &'a ComponentIdSet) -> ComponentIdIter<Difference<'a>>` - Returns a lazy iterator over the difference of two [`ComponentIdSet`]s.
- `fn union_with(self: & mut Self, other: &ComponentIdSet)` - In-place union of two [`ComponentIdSet`]s.
- `fn intersect_with(self: & mut Self, other: &ComponentIdSet)` - In-place intersection of two [`ComponentIdSet`]s.
- `fn difference_with(self: & mut Self, other: &ComponentIdSet)` - In-place difference of two [`ComponentIdSet`]s.
- `fn difference_from(self: & mut Self, other: &ComponentIdSet)` - In-place reversed difference of two [`ComponentIdSet`]s.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromIterator**
  - `fn from_iter<T>(iter: T) -> Self`



## bevy_ecs::query::access::FilteredAccess

*Struct*

An [`Access`] that has been filtered to include and exclude certain combinations of elements.

Used internally to statically check if queries are disjoint.

Subtle: a `read` or `write` in `access` should not be considered to imply a
`with` access.

For example consider `Query<Option<&T>>` this only has a `read` of `T` as doing
otherwise would allow for queries to be considered disjoint when they shouldn't:
- `Query<(&mut T, Option<&U>)>` read/write `T`, read `U`, with `U`
- `Query<&mut T, Without<U>>` read/write `T`, without `U`
  from this we could reasonably conclude that the queries are disjoint but they aren't.

In order to solve this the actual access that `Query<(&mut T, Option<&U>)>` has
is read/write `T`, read `U`. It must still have a read `U` access otherwise the following
queries would be incorrectly considered disjoint:
- `Query<&mut T>`  read/write `T`
- `Query<Option<&T>>` accesses nothing

See comments the [`WorldQuery`](super::WorldQuery) impls of [`AnyOf`](super::AnyOf)/`Option`/[`Or`](super::Or) for more information.

**Methods:**

- `fn matches_everything() -> Self` - Returns a `FilteredAccess` which has no access and matches everything.
- `fn matches_nothing() -> Self` - Returns a `FilteredAccess` which has no access and matches nothing.
- `fn access(self: &Self) -> &Access` - Returns a reference to the underlying unfiltered access.
- `fn access_mut(self: & mut Self) -> & mut Access` - Returns a mutable reference to the underlying unfiltered access.
- `fn add_read(self: & mut Self, index: ComponentId)` - Adds access to the component given by `index`.
- `fn add_write(self: & mut Self, index: ComponentId)` - Adds exclusive access to the component given by `index`.
- `fn and_with(self: & mut Self, index: ComponentId)` - Adds a `With` filter: corresponds to a conjunction (AND) operation.
- `fn and_without(self: & mut Self, index: ComponentId)` - Adds a `Without` filter: corresponds to a conjunction (AND) operation.
- `fn append_or(self: & mut Self, other: &FilteredAccess)` - Appends an array of filters: corresponds to a disjunction (OR) operation.
- `fn extend_access(self: & mut Self, other: &FilteredAccess)` - Adds all of the accesses from `other` to `self`.
- `fn is_compatible(self: &Self, other: &FilteredAccess) -> bool` - Returns `true` if this and `other` can be active at the same time.
- `fn get_conflicts(self: &Self, other: &FilteredAccess) -> AccessConflicts` - Returns a vector of elements that this and `other` cannot access at the same time.
- `fn extend(self: & mut Self, other: &FilteredAccess)` - Adds all access and filters from `other`.
- `fn read_all(self: & mut Self)` - Sets the underlying unfiltered access as having access to all components.
- `fn write_all(self: & mut Self)` - Sets the underlying unfiltered access as having mutable access to all components.
- `fn is_subset(self: &Self, other: &FilteredAccess) -> bool` - Returns `true` if the set is a subset of another, i.e. `other` contains
- `fn required(self: &Self) -> &ComponentIdSet` - Returns the set of components that must be present for this access to match.
- `fn filter_sets(self: &Self) -> &[AccessFilters]` - The list of filters, expressed in disjunctive normal form.
- `fn with_filters(self: &Self) -> impl Trait` - Returns the indices of the elements that this access filters for.
- `fn without_filters(self: &Self) -> impl Trait` - Returns the indices of the elements that this access filters out.
- `fn contains(self: &Self, index: ComponentId) -> bool` - Returns true if the index is used by this `FilteredAccess` in filters or archetypal access.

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
  - `fn clone_from(self: & mut Self, source: &Self)`



## bevy_ecs::query::access::FilteredAccessSet

*Struct*

A collection of [`FilteredAccess`] instances.

Used internally to statically check if systems have conflicting access.

It stores multiple sets of accesses.
- A "combined" set, which is the access of all filters in this set combined.
- The set of access of each individual filters in this set.

**Methods:**

- `fn new() -> Self` - Creates an empty [`FilteredAccessSet`].
- `fn combined_access(self: &Self) -> &Access` - Returns a reference to the unfiltered access of the entire set.
- `fn filtered_accesses(self: &Self) -> &[FilteredAccess]` - Returns a reference to the filtered accesses of the set.
- `fn is_compatible(self: &Self, other: &FilteredAccessSet) -> bool` - Returns `true` if this and `other` can be active at the same time.
- `fn get_conflicts(self: &Self, other: &FilteredAccessSet) -> AccessConflicts` - Returns a vector of elements that this set and `other` cannot access at the same time.
- `fn get_conflicts_single(self: &Self, filtered_access: &FilteredAccess) -> AccessConflicts` - Returns a vector of elements that this set and `other` cannot access at the same time.
- `fn add(self: & mut Self, filtered_access: FilteredAccess)` - Adds the filtered access to the set.
- `fn add_resource_read(self: & mut Self, index: ComponentId)` - Adds a read access to a resource to the set.
- `fn add_unfiltered_component_read(self: & mut Self, index: ComponentId)` - Adds a read access to a component to the set.
- `fn add_unfiltered_read_all_components(self: & mut Self)` - Adds read access to all components to the set.
- `fn add_resource_write(self: & mut Self, index: ComponentId)` - Adds a write access to a resource to the set.
- `fn add_unfiltered_component_write(self: & mut Self, index: ComponentId)` - Adds a write access to a resource to the set.
- `fn add_unfiltered_write_all_components(self: & mut Self)` - Adds write access to all components to the set.
- `fn extend(self: & mut Self, filtered_access_set: FilteredAccessSet)` - Adds all of the accesses from the passed set to `self`.
- `fn read_all(self: & mut Self)` - Marks the set as reading all possible indices of type T.
- `fn write_all(self: & mut Self)` - Marks the set as writing all T.
- `fn clear(self: & mut Self)` - Removes all accesses stored in this set.

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(filtered_access: FilteredAccess) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`



## bevy_ecs::query::access::InvertibleComponentIdSet

*Enum*

A set of bits that is either a finite set, or the set complement of a finite set.

**Variants:**
- `Included(ComponentIdSet)` - A finite [`InvertibleComponentIdSet`] that includes all components in the inner set.
- `Excluded(ComponentIdSet)` - An unbounded [`InvertibleComponentIdSet`] that includes all components *not* in the inner set.

**Methods:**

- `fn new() -> Self` - Creates a new empty `InvertibleSet`.
- `fn new_all() -> Self` - Creates a new `InvertibleSet` that includes all components.
- `fn insert(self: & mut Self, index: ComponentId)` - Adds a [`ComponentId`] to the set.
- `fn remove(self: & mut Self, index: ComponentId)` - Removes a [`ComponentId`] from the set.
- `fn clear(self: & mut Self)` - Removes all [`ComponentId`]s from the set.
- `fn all(self: & mut Self)` - Adds all [`ComponentId`]s to the set.
- `fn contains(self: &Self, index: ComponentId) -> bool` - Returns `true` if the [`ComponentId`] is in the set.
- `fn is_clear(self: &Self) -> bool` - Returns `true` if the set is empty.
- `fn is_all(self: &Self) -> bool` - Returns `true` if the set contains all components.
- `fn is_unbounded(self: &Self) -> bool` - Returns `true` if this is an unbounded set, or `false` if it is a finite set.
- `fn into_finite_set(self: Self) -> Option<ComponentIdSet>` - If this is a finite set, returns the set.
- `fn as_finite_set(self: &Self) -> Option<&ComponentIdSet>` - If this is a finite set, returns the set.
- `fn as_exclusion_set(self: &Self) -> Option<&ComponentIdSet>` - If this is an unbounded set, returns the set of components
- `fn union_with(self: & mut Self, other: &Self)` - In-place union of two sets.
- `fn union(self: &Self, other: &Self) -> Self` - Returns the union of two sets.
- `fn difference_with(self: & mut Self, other: &Self)` - In-place difference of two sets.
- `fn difference(self: &Self, other: &Self) -> Self` - Returns the set difference of two sets.
- `fn intersect_with(self: & mut Self, other: &Self)` - In-place intersection of two sets.
- `fn intersection(self: &Self, other: &Self) -> Self` - Returns the intersection of two sets.
- `fn is_disjoint(self: &Self, other: &Self) -> bool` - Returns `true` if `self` has no elements in common with `other`.
- `fn is_subset(self: &Self, other: &Self) -> bool` - Returns `true` if the set is a subset of another, i.e. `other` contains at least all the values in `self`.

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



## bevy_ecs::query::access::UnboundedAccessError

*Struct*

Error returned when attempting to iterate over items included in an [`Access`]
if the access excludes items rather than including them.

**Fields:**
- `writes_inverted: bool` - [`Access`] is defined in terms of _excluding_ [exclusive](ComponentAccessKind::Exclusive)
- `reads_inverted: bool` - [`Access`] is defined in terms of _excluding_ [shared](ComponentAccessKind::Shared) and

**Traits:** Eq, Error, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



