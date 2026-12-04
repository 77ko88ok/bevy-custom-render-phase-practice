**bevy_ecs > schedule > graph > graph_map**

# Module: schedule::graph::graph_map

## Contents

**Structs**

- [`Graph`](#graph) - `Graph<DIRECTED>` is a graph datastructure using an associative array

**Enums**

- [`DiGraphToposortError`](#digraphtoposorterror) - Error returned when topologically sorting a directed graph fails.
- [`Direction`](#direction) - Edge direction.

**Traits**

- [`GraphNodeId`](#graphnodeid) - Types that can be used as node identifiers in a [`DiGraph`]/[`UnGraph`].

**Type Aliases**

- [`DiGraph`](#digraph) - A `Graph` with directed edges of some [`GraphNodeId`] `N`.
- [`UnGraph`](#ungraph) - A `Graph` with undirected edges of some [`GraphNodeId`] `N`.

---

## bevy_ecs::schedule::graph::graph_map::DiGraph

*Type Alias*: `Graph<true, N, S>`

A `Graph` with directed edges of some [`GraphNodeId`] `N`.

For example, an edge from *1* to *2* is distinct from an edge from *2* to
*1*.



## bevy_ecs::schedule::graph::graph_map::DiGraphToposortError

*Enum*

Error returned when topologically sorting a directed graph fails.

**Generic Parameters:**
- N

**Variants:**
- `Loop(N)` - A self-loop was detected.
- `Cycle(alloc::vec::Vec<alloc::vec::Vec<N>>)` - Cycles were detected.

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ecs::schedule::graph::graph_map::Direction

*Enum*

Edge direction.

**Variants:**
- `Outgoing` - An `Outgoing` edge is an outward edge *from* the current node.
- `Incoming` - An `Incoming` edge is an inbound edge *to* the current node.

**Methods:**

- `fn opposite(self: Self) -> Self` - Return the opposite `Direction`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## bevy_ecs::schedule::graph::graph_map::Graph

*Struct*

`Graph<DIRECTED>` is a graph datastructure using an associative array
of its node weights of some [`GraphNodeId`].

It uses a combined adjacency list and sparse adjacency matrix
representation, using **O(|N| + |E|)** space, and allows testing for edge
existence in constant time.

`Graph` is parameterized over:

- Constant generic bool `DIRECTED` determines whether the graph edges are directed or
  undirected.
- The `GraphNodeId` type `N`, which is used as the node weight.
- The `BuildHasher` `S`.

You can use the type aliases `UnGraph` and `DiGraph` for convenience.

`Graph` does not allow parallel edges, but self loops are allowed.

**Generic Parameters:**
- const DIRECTED
- N
- S



## bevy_ecs::schedule::graph::graph_map::GraphNodeId

*Trait*

Types that can be used as node identifiers in a [`DiGraph`]/[`UnGraph`].

[`DiGraph`]: crate::schedule::graph::DiGraph
[`UnGraph`]: crate::schedule::graph::UnGraph

**Methods:**

- `Adjacent`: The type that packs and unpacks this [`GraphNodeId`] with a [`Direction`].
- `Edge`: The type that packs and unpacks this [`GraphNodeId`] with another
- `kind`: Name of the kind of this node id.



## bevy_ecs::schedule::graph::graph_map::UnGraph

*Type Alias*: `Graph<false, N, S>`

A `Graph` with undirected edges of some [`GraphNodeId`] `N`.

For example, an edge between *1* and *2* is equivalent to an edge between
*2* and *1*.



