**bevy_ecs > schedule > graph > dag**

# Module: schedule::graph::dag

## Contents

**Structs**

- [`Dag`](#dag) - A directed acyclic graph structure.
- [`DagAnalysis`](#daganalysis) - Stores the results of a call to [`Dag::analyze`].
- [`DagCrossDependencyError`](#dagcrossdependencyerror) - Error indicating that two graphs both have a dependency between the same nodes.
- [`DagGroups`](#daggroups) - A mapping of keys to groups of values in a [`Dag`].
- [`DagOverlappingGroupError`](#dagoverlappinggrouperror) - Error indicating that the graph has overlapping groups between two keys.
- [`DagRedundancyError`](#dagredundancyerror) - Error indicating that the graph has redundant edges.

---

## bevy_ecs::schedule::graph::dag::Dag

*Struct*

A directed acyclic graph structure.

**Generic Parameters:**
- N
- S

**Methods:**

- `fn new() -> Self` - Creates a new directed acyclic graph.
- `fn graph(self: &Self) -> &DiGraph<N, S>` - Read-only access to the underlying directed graph.
- `fn graph_mut(self: & mut Self) -> & mut DiGraph<N, S>` - Mutable access to the underlying directed graph. Marks the graph as dirty.
- `fn is_dirty(self: &Self) -> bool` - Returns whether the graph is dirty (i.e., has been modified since the
- `fn is_toposorted(self: &Self) -> bool` - Returns whether the graph is topologically sorted (i.e., not dirty).
- `fn ensure_toposorted(self: & mut Self) -> Result<(), DiGraphToposortError<N>>` - Ensures the graph is topologically sorted, recomputing the toposort if
- `fn get_toposort(self: &Self) -> Option<&[N]>` - Returns the cached toposort if the graph is not dirty, otherwise returns
- `fn toposort(self: & mut Self) -> Result<&[N], DiGraphToposortError<N>>` - Returns a topological ordering of the graph, computing it if the graph
- `fn toposort_and_graph(self: & mut Self) -> Result<(&[N], &DiGraph<N, S>), DiGraphToposortError<N>>` - Returns both the topological ordering and the underlying graph,
- `fn analyze(self: & mut Self) -> Result<DagAnalysis<N, S>, DiGraphToposortError<N>>` - Processes a DAG and computes various properties about it.
- `fn remove_redundant_edges(self: & mut Self, analysis: &DagAnalysis<N, S>)` - Replaces the current graph with its transitive reduction based on the
- `fn group_by_key<K, V>(self: & mut Self, num_groups: usize) -> Result<DagGroups<K, V, S>, DiGraphToposortError<N>>` - Groups nodes in this DAG by a key type `K`, collecting value nodes `V`
- `fn try_convert<T>(self: Self) -> Result<Dag<T, S>, <N as >::Error>` - Converts from one [`GraphNodeId`] type to another. If the conversion fails,

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



## bevy_ecs::schedule::graph::dag::DagAnalysis

*Struct*

Stores the results of a call to [`Dag::analyze`].

**Generic Parameters:**
- N
- S

**Methods:**

- `fn new(graph: &DiGraph<N, S>, topological_order: &[N]) -> Self` - Processes a DAG and computes its:
- `fn reachable(self: &Self) -> &FixedBitSet` - Returns the reachability matrix.
- `fn connected(self: &Self) -> &HashSet<(N, N), S>` - Returns the set of node pairs that are connected by a path.
- `fn disconnected(self: &Self) -> &[(N, N)]` - Returns the list of node pairs that are not connected by a path.
- `fn transitive_edges(self: &Self) -> &[(N, N)]` - Returns the list of redundant edges because a longer path exists.
- `fn transitive_reduction(self: &Self) -> &DiGraph<N, S>` - Returns the transitive reduction of the graph.
- `fn transitive_closure(self: &Self) -> &DiGraph<N, S>` - Returns the transitive closure of the graph.
- `fn check_for_redundant_edges(self: &Self) -> Result<(), DagRedundancyError<N>>` - Checks if the graph has any redundant (transitive) edges.
- `fn check_for_cross_dependencies(self: &Self, other: &Self) -> Result<(), DagCrossDependencyError<N>>` - Checks if there are any pairs of nodes that have a path in both this
- `fn check_for_overlapping_groups<K, V>(self: &Self, groups: &DagGroups<K, V>) -> Result<(), DagOverlappingGroupError<K>>` - Checks if any connected node pairs that are both keys have overlapping

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## bevy_ecs::schedule::graph::dag::DagCrossDependencyError

*Struct*

Error indicating that two graphs both have a dependency between the same nodes.

**Generic Parameters:**
- N

**Tuple Struct**: `(N, N)`

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::schedule::graph::dag::DagGroups

*Struct*

A mapping of keys to groups of values in a [`Dag`].

**Generic Parameters:**
- K
- V
- S

**Tuple Struct**: `()`

**Methods:**

- `fn new<N>(graph: &DiGraph<N, S>, toposort: &[N]) -> Self` - Groups nodes in this DAG by a key type `K`, collecting value nodes `V`
- `fn with_capacity<N>(capacity: usize, graph: &DiGraph<N, S>, toposort: &[N]) -> Self` - Groups nodes in this DAG by a key type `K`, collecting value nodes `V`
- `fn flatten<N, impl FnMut(K, &IndexSet<V, S>, &Dag<N>, &mut Vec<(N, N)>)>(self: &Self, dag: Dag<N>, collapse_group: impl Trait) -> Dag<V>` - Converts the given [`Dag`] into a flattened version where key nodes
- `fn flatten_undirected<N>(self: &Self, graph: &UnGraph<N>) -> UnGraph<V>` - Converts an undirected graph by replacing key nodes (`K`) with their

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`



## bevy_ecs::schedule::graph::dag::DagOverlappingGroupError

*Struct*

Error indicating that the graph has overlapping groups between two keys.

**Generic Parameters:**
- K

**Tuple Struct**: `(K, K)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## bevy_ecs::schedule::graph::dag::DagRedundancyError

*Struct*

Error indicating that the graph has redundant edges.

**Generic Parameters:**
- N

**Tuple Struct**: `(alloc::vec::Vec<(N, N)>)`

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



