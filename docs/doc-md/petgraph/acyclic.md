**petgraph > acyclic**

# Module: acyclic

## Contents

**Structs**

- [`Acyclic`](#acyclic) - A directed acyclic graph.

**Enums**

- [`AcyclicEdgeError`](#acyclicedgeerror) - An error that can occur during edge addition for acyclic graphs.

---

## petgraph::acyclic::Acyclic

*Struct*

A directed acyclic graph.

Wrap directed acyclic graphs and expose an API that ensures the invariant
is maintained, i.e. no cycles can be created. This uses a topological order
that is dynamically updated when edges are added. In the worst case, the
runtime may be linear in the number of vertices, but it has been shown to
be fast in practice, particularly on sparse graphs (Pierce and Kelly, 2004).

To be modifiable (and hence to be useful), the graphs of generic type `G`
should implement the [`Build`] trait. Good candidates for `G` are thus
[`crate::graph::DiGraph`] and [`crate::stable_graph::StableDiGraph`].

## Algorithm
This implements the PK algorithm for dynamic topological sort described in
"A Dynamic Topological Sort Algorithm for Directed Acyclic Graphs" by
D. Pierce and P. Kelly, JEA, 2004. It maintains a topological order of the
nodes that can be efficiently updated when edges are added. Achieves a good
balance between simplicity and performance in practice, see the paper for
discussions of the running time.

## Graph traits
All graph traits are delegated to the inner graph, with the exception of
the graph construction trait [`Build`]. The wrapped graph can thus only
be modified through the wrapped API that ensures no cycles are created.

## Behaviour on cycles
By design, edge additions to this datatype may fail. It is recommended to
prefer the dedicated [`Acyclic::try_add_edge`] and
[`Acyclic::try_update_edge`] methods whenever possible. The
[`Build::update_edge`] methods will panic if it is attempted to add an edge
that would create a cycle. The [`Build::add_edge`] on the other hand method
will return `None` if the edge cannot be added (either it already exists on
a graph type that does not support it or would create a cycle).

**Generic Parameters:**
- G

**Methods:**

- `fn get_position<'a>(self: &'a Self, id: <G as >::NodeId) -> TopologicalPosition` - Get the position of a node in the topological sort.
- `fn at_position(self: &Self, pos: TopologicalPosition) -> Option<<G as >::NodeId>` - Get the node at a given position in the topological sort, if it exists.
- `fn try_from_graph(graph: G) -> Result<Self, Cycle<<G as >::NodeId>>` - Wrap a graph into an acyclic graph.
- `fn try_add_edge(self: & mut Self, a: <G as >::NodeId, b: <G as >::NodeId, weight: <G as >::EdgeWeight) -> Result<<G as >::EdgeId, AcyclicEdgeError<<G as >::NodeId>>` - Add an edge to the graph using [`Build::add_edge`].
- `fn try_update_edge(self: & mut Self, a: <G as >::NodeId, b: <G as >::NodeId, weight: <G as >::EdgeWeight) -> Result<<G as >::EdgeId, AcyclicEdgeError<<G as >::NodeId>>` - Add or update an edge in a graph using [`Build::update_edge`].
- `fn is_valid_edge(self: &Self, a: <G as >::NodeId, b: <G as >::NodeId) -> bool` - Check if an edge would be valid, i.e. adding it would not create a cycle.
- `fn remove_edge(self: & mut Self, e: <DiGraph<N, E, Ix> as GraphBase>::EdgeId) -> Option<E>` - Remove an edge and return its edge weight, or None if it didn't exist.
- `fn remove_node(self: & mut Self, n: <DiGraph<N, E, Ix> as GraphBase>::NodeId) -> Option<N>` - Remove a node from the graph if it exists, and return its
- `fn remove_edge(self: & mut Self, e: <StableDiGraph<N, E, Ix> as GraphBase>::EdgeId) -> Option<E>` - Remove an edge and return its edge weight, or None if it didn't exist.
- `fn remove_node(self: & mut Self, n: <StableDiGraph<N, E, Ix> as GraphBase>::NodeId) -> Option<N>` - Remove a node from the graph if it exists, and return its
- `fn new() -> Self` - Create a new empty acyclic graph.
- `fn nodes_iter(self: &Self) -> impl Trait` - Get an iterator over the nodes, ordered by their position.
- `fn range<'r, impl RangeBounds<TopologicalPosition> + 'r>(self: &'r Self, range: impl Trait) -> impl Trait` - Get an iterator over the nodes within the range of positions.
- `fn inner(self: &Self) -> &G` - Get the underlying graph.
- `fn into_inner(self: Self) -> G` - Consume the `Acyclic` wrapper and return the underlying graph.

**Traits:** NodeCompactIndexable, GraphProp, GraphBase, Data

**Trait Implementations:**

- **Visitable**
  - `fn visit_map(self: &Self) -> <Self as >::Map`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::NodeId`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Build**
  - `fn add_node(self: & mut Self, weight: <Self as >::NodeWeight) -> <Self as >::NodeId`
  - `fn add_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> Option<<Self as >::EdgeId>`
  - `fn update_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> <Self as >::EdgeId`
- **TryFrom**
  - `fn try_from(graph: DiGraph<N, E, Ix>) -> Result<Self, <Self as >::Error>`
- **TryFrom**
  - `fn try_from(graph: StableDiGraph<N, E, Ix>) -> Result<Self, <Self as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DataMapMut**
  - `fn node_weight_mut(self: & mut Self, id: <Self as >::NodeId) -> Option<& mut <Self as >::NodeWeight>`
  - `fn edge_weight_mut(self: & mut Self, id: <Self as >::EdgeId) -> Option<& mut <Self as >::EdgeWeight>`
- **Create**
  - `fn with_capacity(nodes: usize, edges: usize) -> Self`
- **DataMap**
  - `fn node_weight(self: &Self, id: <Self as >::NodeId) -> Option<&<Self as >::NodeWeight>`
  - `fn edge_weight(self: &Self, id: <Self as >::EdgeId) -> Option<&<Self as >::EdgeWeight>`
- **GetAdjacencyMatrix**
  - `fn adjacency_matrix(self: &Self) -> <Self as >::AdjMatrix`
  - `fn is_adjacent(self: &Self, matrix: &<Self as >::AdjMatrix, a: <Self as >::NodeId, b: <Self as >::NodeId) -> bool`
- **EdgeIndexable**
  - `fn edge_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::EdgeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::EdgeId`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::acyclic::AcyclicEdgeError

*Enum*

An error that can occur during edge addition for acyclic graphs.

**Generic Parameters:**
- N

**Variants:**
- `Cycle(crate::algo::Cycle<N>)` - The edge would create a cycle.
- `SelfLoop` - The edge would create a self-loop.
- `InvalidEdge` - Could not successfully add the edge to the underlying graph.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(cycle: Cycle<N>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



