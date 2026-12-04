**bevy_ecs > schedule > node**

# Module: schedule::node

## Contents

**Structs**

- [`AmbiguousSystemConflictsWarning`](#ambiguoussystemconflictswarning) - Error returned when there are ambiguous system conflicts detected.
- [`CompactNodeIdAndDirection`](#compactnodeidanddirection) - Compact storage of a [`NodeId`] and a [`Direction`].
- [`CompactNodeIdPair`](#compactnodeidpair) - Compact storage of a [`NodeId`] pair.
- [`ConditionWithAccess`](#conditionwithaccess) - A [`BoxedCondition`] stored alongside the access returned from [`System::initialize`].
- [`ConflictingSystems`](#conflictingsystems) - Pairs of systems that conflict with each other along with the components
- [`SystemKey`](#systemkey) - A unique identifier for a system in a [`ScheduleGraph`].
- [`SystemSetKey`](#systemsetkey) - A unique identifier for a system set in a [`ScheduleGraph`].
- [`SystemSets`](#systemsets) - Container for system sets in a schedule.
- [`SystemTypeSetAmbiguityError`](#systemtypesetambiguityerror) - Error returned when calling [`SystemSets::check_type_set_ambiguity`].
- [`SystemWithAccess`](#systemwithaccess) - A [`ScheduleSystem`] stored alongside the access returned from [`System::initialize`].
- [`Systems`](#systems) - Container for systems in a schedule.

**Enums**

- [`NodeId`](#nodeid) - Unique identifier for a system or system set stored in a [`ScheduleGraph`].

---

## bevy_ecs::schedule::node::AmbiguousSystemConflictsWarning

*Struct*

Error returned when there are ambiguous system conflicts detected.

**Tuple Struct**: `(ConflictingSystems)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_ecs::schedule::node::CompactNodeIdAndDirection

*Struct*

Compact storage of a [`NodeId`] and a [`Direction`].

**Traits:** Copy

**Trait Implementations:**

- **From**
  - `fn from((id, direction): (NodeId, Direction)) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## bevy_ecs::schedule::node::CompactNodeIdPair

*Struct*

Compact storage of a [`NodeId`] pair.

**Traits:** Copy, Eq

**Trait Implementations:**

- **From**
  - `fn from((a, b): (NodeId, NodeId)) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## bevy_ecs::schedule::node::ConditionWithAccess

*Struct*

A [`BoxedCondition`] stored alongside the access returned from [`System::initialize`].

**Fields:**
- `condition: crate::BoxedCondition` - The condition itself.
- `access: crate::SystemAccess` - The access returned by [`System::initialize`].

**Methods:**

- `fn new(condition: BoxedCondition) -> Self` - Constructs a new [`ConditionWithAccess`] from a [`BoxedCondition`].

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn system_type(self: &Self) -> TypeId`
  - `fn flags(self: &Self) -> SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, input: SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut World)`
  - `fn queue_deferred(self: & mut Self, world: DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: CheckChangeTicks)`
  - `fn default_system_sets(self: &Self) -> Vec<InternedSystemSet>`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, last_run: Tick)`



## bevy_ecs::schedule::node::ConflictingSystems

*Struct*

Pairs of systems that conflict with each other along with the components
they conflict on, which prevents them from running in parallel. If the
component list is empty, the systems conflict on [`World`] access in general
(e.g. one of them is exclusive, or both systems have `Query<EntityMut>`).

**Tuple Struct**: `(alloc::vec::Vec<(SystemKey, SystemKey, alloc::boxed::Box<[crate::ComponentId]>)>)`

**Methods:**

- `fn check_if_not_empty(self: &Self) -> Result<(), AmbiguousSystemConflictsWarning>` - Checks if there are any conflicting systems, returning [`Ok`] if there
- `fn to_string(self: &Self, graph: &ScheduleGraph, components: &Components) -> impl Trait` - Converts the conflicting systems into an iterator of their system names

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_ecs::schedule::node::NodeId

*Enum*

Unique identifier for a system or system set stored in a [`ScheduleGraph`].

[`ScheduleGraph`]: crate::schedule::ScheduleGraph

**Variants:**
- `System(SystemKey)` - Identifier for a system.
- `Set(SystemSetKey)` - Identifier for a system set.

**Methods:**

- `fn is_system(self: &Self) -> bool` - Returns `true` if the identified node is a system.
- `fn is_set(self: &Self) -> bool` - Returns `true` if the identified node is a system set.
- `fn as_system(self: &Self) -> Option<SystemKey>` - Returns the system key if the node is a system, otherwise `None`.
- `fn as_set(self: &Self) -> Option<SystemSetKey>` - Returns the system set key if the node is a system set, otherwise `None`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **GraphNodeId**
  - `fn kind(self: &Self) -> &'static str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(system: SystemKey) -> Self`
- **From**
  - `fn from(set: SystemSetKey) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## bevy_ecs::schedule::node::SystemKey

*Struct*

A unique identifier for a system in a [`ScheduleGraph`].

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(k: $crate::KeyData) -> Self`
- **TryFrom**
  - `fn try_from(value: NodeId) -> Result<Self, <Self as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Key**
  - `fn data(self: &Self) -> $crate::KeyData`
- **GraphNodeId**
  - `fn kind(self: &Self) -> &'static str`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## bevy_ecs::schedule::node::SystemSetKey

*Struct*

A unique identifier for a system set in a [`ScheduleGraph`].

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(k: $crate::KeyData) -> Self`
- **GraphNodeId**
  - `fn kind(self: &Self) -> &'static str`
- **TryFrom**
  - `fn try_from(value: NodeId) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Key**
  - `fn data(self: &Self) -> $crate::KeyData`
- **Default**
  - `fn default() -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::schedule::node::SystemSets

*Struct*

Container for system sets in a schedule.

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of system sets in this container.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if this container is empty.
- `fn contains<impl SystemSet>(self: &Self, set: impl Trait) -> bool` - Returns `true` if the given set is present in this container.
- `fn get(self: &Self, key: SystemSetKey) -> Option<&dyn SystemSet>` - Returns a reference to the system set with the given key, if it exists.
- `fn get_key(self: &Self, set: InternedSystemSet) -> Option<SystemSetKey>` - Returns the key for the given system set, returns None if it does not exist.
- `fn get_key_or_insert(self: & mut Self, set: InternedSystemSet) -> SystemSetKey` - Returns the key for the given system set, inserting it into this
- `fn has_conditions(self: &Self, key: SystemSetKey) -> bool` - Returns `true` if the system set with the given key has conditions.
- `fn get_conditions(self: &Self, key: SystemSetKey) -> Option<&[ConditionWithAccess]>` - Returns a reference to the conditions for the system set with the given
- `fn get_conditions_mut(self: & mut Self, key: SystemSetKey) -> Option<& mut Vec<ConditionWithAccess>>` - Returns a mutable reference to the conditions for the system set with
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over all system sets in this container, along with
- `fn insert(self: & mut Self, set: InternedSystemSet, new_conditions: Vec<Box<dyn ReadOnlySystem>>) -> SystemSetKey` - Inserts conditions for a system set into the container, and queues the
- `fn is_initialized(self: &Self) -> bool` - Returns `true` if all system sets' conditions in this container have
- `fn initialize(self: & mut Self, world: & mut World)` - Initializes all system sets' conditions that have not been
- `fn check_type_set_ambiguity(self: &Self, set_systems: &DagGroups<SystemSetKey, SystemKey>, ambiguous_with: &UnGraph<NodeId>, dependency: &DiGraph<NodeId>) -> Result<(), SystemTypeSetAmbiguityError>` - Ensures that there are no edges to system-type sets that have multiple

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Index**
  - `fn index(self: &Self, key: SystemSetKey) -> &<Self as >::Output`



## bevy_ecs::schedule::node::SystemTypeSetAmbiguityError

*Struct*

Error returned when calling [`SystemSets::check_type_set_ambiguity`].

**Tuple Struct**: `(SystemSetKey)`

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::schedule::node::SystemWithAccess

*Struct*

A [`ScheduleSystem`] stored alongside the access returned from [`System::initialize`].

**Methods:**

- `fn new(system: ScheduleSystem) -> Self` - Constructs a new [`SystemWithAccess`] from a [`ScheduleSystem`].
- `fn system(self: &Self) -> &ScheduleSystem` - Returns the underlying [`ScheduleSystem`]
- `fn access(self: &Self) -> &SystemAccess` - Returns the underlying [`SystemAccess`]

**Trait Implementations:**

- **System**
  - `fn name(self: &Self) -> DebugName`
  - `fn system_type(self: &Self) -> TypeId`
  - `fn flags(self: &Self) -> SystemStateFlags`
  - `fn run_unsafe(self: & mut Self, input: SystemIn<Self>, world: UnsafeWorldCell) -> Result<<Self as >::Out, RunSystemError>`
  - `fn apply_deferred(self: & mut Self, world: & mut World)`
  - `fn queue_deferred(self: & mut Self, world: DeferredWorld)`
  - `fn initialize(self: & mut Self, world: & mut World) -> SystemAccess`
  - `fn check_change_tick(self: & mut Self, check: CheckChangeTicks)`
  - `fn default_system_sets(self: &Self) -> Vec<InternedSystemSet>`
  - `fn get_last_run(self: &Self) -> Tick`
  - `fn set_last_run(self: & mut Self, last_run: Tick)`



## bevy_ecs::schedule::node::Systems

*Struct*

Container for systems in a schedule.

**Methods:**

- `fn len(self: &Self) -> usize` - Returns the number of systems in this container.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if this container is empty.
- `fn get(self: &Self, key: SystemKey) -> Option<&SystemWithAccess>` - Returns a reference to the system with the given key, if it exists.
- `fn get_mut(self: & mut Self, key: SystemKey) -> Option<& mut SystemWithAccess>` - Returns a mutable reference to the system with the given key, if it exists.
- `fn has_conditions(self: &Self, key: SystemKey) -> bool` - Returns `true` if the system with the given key has conditions.
- `fn get_conditions(self: &Self, key: SystemKey) -> Option<&[ConditionWithAccess]>` - Returns a reference to the conditions for the system with the given key, if it exists.
- `fn get_conditions_mut(self: & mut Self, key: SystemKey) -> Option<& mut Vec<ConditionWithAccess>>` - Returns a mutable reference to the conditions for the system with the given key, if it exists.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over all systems and their conditions in this
- `fn insert(self: & mut Self, system: ScheduleSystem, conditions: Vec<Box<dyn ReadOnlySystem>>) -> SystemKey` - Inserts a new system into the container, along with its conditions,
- `fn is_initialized(self: &Self) -> bool` - Returns `true` if all systems in this container have been initialized.
- `fn initialize(self: & mut Self, world: & mut World)` - Initializes all systems and their conditions that have not been
- `fn get_conflicting_systems(self: &Self, flat_dependency_analysis: &DagAnalysis<SystemKey>, flat_ambiguous_with: &UnGraph<SystemKey>, ambiguous_with_all: &HashSet<NodeId>, ignored_ambiguities: &BTreeSet<ComponentId>) -> ConflictingSystems` - Calculates the list of systems that conflict with each other based on

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, key: SystemKey) -> &<Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, key: SystemKey) -> & mut <Self as >::Output`
- **Default**
  - `fn default() -> Self`



