**bevy_ecs > schedule > error**

# Module: schedule::error

## Contents

**Enums**

- [`ScheduleBuildError`](#schedulebuilderror) - Category of errors encountered during [`Schedule::initialize`](crate::schedule::Schedule::initialize).
- [`ScheduleBuildWarning`](#schedulebuildwarning) - Category of warnings encountered during [`Schedule::initialize`](crate::schedule::Schedule::initialize).
- [`ScheduleError`](#scheduleerror) - Error returned from some `Schedule` methods

---

## bevy_ecs::schedule::error::ScheduleBuildError

*Enum*

Category of errors encountered during [`Schedule::initialize`](crate::schedule::Schedule::initialize).

**Variants:**
- `HierarchySort(crate::DiGraphToposortError<crate::NodeId>)` - Tried to topologically sort the hierarchy of system sets.
- `DependencySort(crate::DiGraphToposortError<crate::NodeId>)` - Tried to topologically sort the dependency graph.
- `FlatDependencySort(crate::DiGraphToposortError<crate::SystemKey>)` - Tried to topologically sort the flattened dependency graph.
- `CrossDependency(crate::DagCrossDependencyError<crate::NodeId>)` - Tried to order a system (set) relative to a system set it belongs to.
- `SetsHaveOrderButIntersect(crate::DagOverlappingGroupError<crate::SystemSetKey>)` - Tried to order system sets that share systems.
- `SystemTypeSetAmbiguity(crate::SystemTypeSetAmbiguityError)` - Tried to order a system (set) relative to all instances of some system function.
- `Uninitialized` - Tried to run a schedule before all of its systems have been initialized.
- `Elevated(ScheduleBuildWarning)` - A warning that was elevated to an error.

**Methods:**

- `fn to_string(self: &Self, graph: &ScheduleGraph, world: &World) -> String` - Renders the error as a human-readable string with node identifiers

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: DagOverlappingGroupError<SystemSetKey>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: SystemTypeSetAmbiguityError) -> Self`
- **From**
  - `fn from(source: DagCrossDependencyError<NodeId>) -> Self`
- **From**
  - `fn from(source: ScheduleBuildWarning) -> Self`



## bevy_ecs::schedule::error::ScheduleBuildWarning

*Enum*

Category of warnings encountered during [`Schedule::initialize`](crate::schedule::Schedule::initialize).

**Variants:**
- `HierarchyRedundancy(crate::DagRedundancyError<crate::NodeId>)` - The hierarchy of system sets contains redundant edges.
- `Ambiguity(crate::AmbiguousSystemConflictsWarning)` - Systems with conflicting access have indeterminate run order.

**Methods:**

- `fn to_string(self: &Self, graph: &ScheduleGraph, world: &World) -> String` - Renders the warning as a human-readable string with node identifiers

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: AmbiguousSystemConflictsWarning) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: DagRedundancyError<NodeId>) -> Self`



## bevy_ecs::schedule::error::ScheduleError

*Enum*

Error returned from some `Schedule` methods

**Variants:**
- `Uninitialized` - Operation cannot be completed because the schedule has changed and `Schedule::initialize` needs to be called
- `SetNotFound` - Method could not find set
- `ScheduleNotFound` - Schedule not found
- `ScheduleBuildError(ScheduleBuildError)` - Error initializing schedule

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(value: ScheduleBuildError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



