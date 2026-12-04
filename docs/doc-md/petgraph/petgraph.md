**petgraph**

# Module: petgraph

## Contents

**Modules**

- [`acyclic`](#acyclic) - A wrapper around graph types that enforces an acyclicity invariant.
- [`adj`](#adj) - Simple adjacency list.
- [`algo`](#algo) - This module contains most of `petgraph`'s algorithms to operate on graphs. Some, very simple search
- [`csr`](#csr) - Compressed Sparse Row (CSR) is a sparse adjacency matrix graph.
- [`data`](#data) - Graph traits for associated data and graph construction.
- [`dot`](#dot) - Simple graphviz dot file format output.
- [`graph`](#graph) - `Graph<N, E, Ty, Ix>` is a graph datastructure using an adjacency list representation.
- [`graph6`](#graph6) - Traits related to [graph6 format](https://users.cecs.anu.edu.au/~bdm/data/formats.txt) for undirected graphs.
- [`graphmap`](#graphmap) - `GraphMap<N, E, Ty>` is a graph datastructure where node values are mapping
- [`matrix_graph`](#matrix_graph) - `MatrixGraph<N, E, Ty, NullN, NullE, Ix>` is a graph datastructure backed by an adjacency matrix.
- [`operator`](#operator) - Operators for creating new graphs from existing ones.
- [`prelude`](#prelude) - Commonly used items.
- [`unionfind`](#unionfind) - `UnionFind<K>` is a disjoint-set data structure.
- [`visit`](#visit) - Graph traits and graph traversals.

**Enums**

- [`Directed`](#directed) - Marker type for a directed graph.
- [`Direction`](#direction) - Edge direction.
- [`Undirected`](#undirected) - Marker type for an undirected graph.

**Traits**

- [`EdgeType`](#edgetype) - A graph's edge type determines whether it has directed edges or not.
- [`IntoWeightedEdge`](#intoweightededge) - Convert an element like `(i, j)` or `(i, j, w)` into

---

## petgraph::Directed

*Enum*

Marker type for a directed graph.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **EdgeType**
  - `fn is_directed() -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## petgraph::Direction

*Enum*

Edge direction.

**Variants:**
- `Outgoing` - An `Outgoing` edge is an outward edge *from* the current node.
- `Incoming` - An `Incoming` edge is an inbound edge *to* the current node.

**Methods:**

- `fn opposite(self: Self) -> Direction` - Return the opposite `Direction`.
- `fn index(self: Self) -> usize` - Return `0` for `Outgoing` and `1` for `Incoming`.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## petgraph::EdgeType

*Trait*

A graph's edge type determines whether it has directed edges or not.

**Methods:**

- `is_directed`



## petgraph::IntoWeightedEdge

*Trait*

Convert an element like `(i, j)` or `(i, j, w)` into
a triple of source, target, edge weight.

For `Graph::from_edges` and `GraphMap::from_edges`.

**Methods:**

- `NodeId`
- `into_weighted_edge`



## petgraph::Undirected

*Enum*

Marker type for an undirected graph.

**Traits:** Copy

**Trait Implementations:**

- **EdgeType**
  - `fn is_directed() -> bool`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`



## Module: acyclic

A wrapper around graph types that enforces an acyclicity invariant.



## Module: adj

Simple adjacency list.



## Module: algo

This module contains most of `petgraph`'s algorithms to operate on graphs. Some, very simple search
algorithms like depth-first search or breadth-first search are implemented in the
[`visit`](crate::visit) module.

The `algo` module contains multiple submodules, each implementing a specific algorithm or set of
algorithms. Some functions, like [`connected_components`], are implemented directly in this module.

It is a goal to gradually migrate the algorithms to be based on graph traits
so that they are generally applicable. For now, some of these still require
the `Graph` type.



## Module: csr

Compressed Sparse Row (CSR) is a sparse adjacency matrix graph.



## Module: data

Graph traits for associated data and graph construction.



## Module: dot

Simple graphviz dot file format output.



## Module: graph

`Graph<N, E, Ty, Ix>` is a graph datastructure using an adjacency list representation.



## Module: graph6

Traits related to [graph6 format](https://users.cecs.anu.edu.au/~bdm/data/formats.txt) for undirected graphs.



## Module: graphmap

`GraphMap<N, E, Ty>` is a graph datastructure where node values are mapping
keys.



## Module: matrix_graph

`MatrixGraph<N, E, Ty, NullN, NullE, Ix>` is a graph datastructure backed by an adjacency matrix.



## Module: operator

Operators for creating new graphs from existing ones.



## Module: prelude

Commonly used items.

```
use petgraph::prelude::*;
```



## Module: unionfind

`UnionFind<K>` is a disjoint-set data structure.



## Module: visit

Graph traits and graph traversals.

### The `Into-` Traits

Graph traits like [`IntoNeighbors`][in] create iterators and use the same
pattern that `IntoIterator` does: the trait takes a reference to a graph,
and produces an iterator. These traits are quite composable, but with the
limitation that they only use shared references to graphs.

### Graph Traversal

[`Dfs`](struct.Dfs.html), [`Bfs`][bfs], [`DfsPostOrder`][dfspo] and
[`Topo`][topo]  are basic visitors and they use “walker” methods: the
visitors don't hold the graph as borrowed during traversal, only for the
`.next()` call on the walker. They can be converted to iterators
through the [`Walker`][w] trait.

There is also the callback based traversal [`depth_first_search`][dfs].

[bfs]: struct.Bfs.html
[dfspo]: struct.DfsPostOrder.html
[topo]: struct.Topo.html
[dfs]: fn.depth_first_search.html
[w]: trait.Walker.html

### Other Graph Traits

The traits are rather loosely coupled at the moment (which is intentional,
but will develop a bit), and there are traits missing that could be added.

Not much is needed to be able to use the visitors on a graph. A graph
needs to define [`GraphBase`][gb], [`IntoNeighbors`][in] and
[`Visitable`][vis] as a minimum.

[gb]: trait.GraphBase.html
[in]: trait.IntoNeighbors.html
[vis]: trait.Visitable.html

### Graph Trait Implementations

The following table lists the traits that are implemented for each graph type:

|                       | Graph | StableGraph | GraphMap | MatrixGraph | Csr   | List  |
| --------------------- | :---: | :---------: | :------: | :---------: | :---: | :---: |
| GraphBase             | x     |  x          |    x     | x           | x     |  x    |
| GraphProp             | x     |  x          |    x     | x           | x     |  x    |
| NodeCount             | x     |  x          |    x     | x           | x     |  x    |
| NodeIndexable         | x     |  x          |    x     | x           | x     |  x    |
| NodeCompactIndexable  | x     |             |    x     |             | x     |  x    |
| EdgeCount             | x     |  x          |    x     | x           | x     |  x    |
| EdgeIndexable         | x     |  x          |    x     |             |       |       |
| Data                  | x     |  x          |    x     | x           | x     |  x    |
| IntoNodeIdentifiers   | x     |  x          |    x     | x           | x     |  x    |
| IntoNodeReferences    | x     |  x          |    x     | x           | x     |  x    |
| IntoEdgeReferences    | x     |  x          |    x     | x           | x     |  x    |
| IntoNeighbors         | x     |  x          |    x     | x           | x     |  x    |
| IntoNeighborsDirected | x     |  x          |    x     | x           |       |       |
| IntoEdges             | x     |  x          |    x     | x           | x     |  x    |
| IntoEdgesDirected     | x     |  x          |    x     | x           |       |       |
| Visitable             | x     |  x          |    x     | x           | x     |  x    |
| GetAdjacencyMatrix    | x     |  x          |    x     | x           | x     |  x    |



