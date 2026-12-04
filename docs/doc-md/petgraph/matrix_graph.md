**petgraph > matrix_graph**

# Module: matrix_graph

## Contents

**Structs**

- [`EdgeReferences`](#edgereferences) - Iterator over all edges of a graph.
- [`Edges`](#edges) - Iterator over the edges of from or to a node
- [`MatrixGraph`](#matrixgraph) - `MatrixGraph<N, E, Ty, Null>` is a graph datastructure using an adjacency matrix
- [`Neighbors`](#neighbors) - Iterator over the neighbors of a node.
- [`NodeIdentifiers`](#nodeidentifiers) - Iterator over the node identifiers of a graph.
- [`NodeReferences`](#nodereferences) - Iterator over all nodes of a graph.
- [`NotZero`](#notzero) - `NotZero` is used to optimize the memory usage of edge weights `E` in a

**Enums**

- [`MatrixError`](#matrixerror) - The error type for fallible `MatrixGraph` operations.

**Functions**

- [`node_index`](#node_index) - Short version of `NodeIndex::new` (with Ix = `DefaultIx`)

**Traits**

- [`Nullable`](#nullable) - Wrapper trait for an `Option`, allowing user-defined structs to be input as containers when
- [`Zero`](#zero) - Base trait for types that can be wrapped in a [`NotZero`](struct.NotZero.html).

**Type Aliases**

- [`DiMatrix`](#dimatrix) - A `MatrixGraph` with directed edges.
- [`NodeIndex`](#nodeindex) - Node identifier.
- [`UnMatrix`](#unmatrix) - A `MatrixGraph` with undirected edges.

---

## petgraph::matrix_graph::DiMatrix

*Type Alias*: `MatrixGraph<N, E, S, crate::Directed, Null, Ix>`

A `MatrixGraph` with directed edges.



## petgraph::matrix_graph::EdgeReferences

*Struct*

Iterator over all edges of a graph.

Created from a call to [`.edge_references()`][1] on a [`MatrixGraph`][2].

[1]: ../visit/trait.IntoEdgeReferences.html#tymethod.edge_references
[2]: struct.MatrixGraph.html

**Generic Parameters:**
- 'a
- Ty
- Null
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::matrix_graph::Edges

*Struct*

Iterator over the edges of from or to a node

Created with [`.edges()`][1], [`.edges_directed()`][2].

[1]: struct.MatrixGraph.html#method.edges
[2]: struct.MatrixGraph.html#method.edges_directed

**Generic Parameters:**
- 'a
- Ty
- Null
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::matrix_graph::MatrixError

*Enum*

The error type for fallible `MatrixGraph` operations.

**Variants:**
- `NodeIxLimit` - The `MatrixGraph` is at the maximum number of nodes for its index.
- `NodeMissed(usize)` - The node with the specified index is missing from the graph.

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::matrix_graph::MatrixGraph

*Struct*

`MatrixGraph<N, E, Ty, Null>` is a graph datastructure using an adjacency matrix
representation.

`MatrixGraph` is parameterized over:

- Associated data `N` for nodes and `E` for edges, called *weights*.
  The associated data can be of arbitrary type.
- Edge type `Ty` that determines whether the graph edges are directed or undirected.
- Nullable type `Null`, which denotes the edges' presence (defaults to `Option<E>`). You may
  specify [`NotZero<E>`](struct.NotZero.html) if you want to use a sentinel value (such as 0)
  to mark the absence of an edge.
- Index type `Ix` that sets the maximum size for the graph (defaults to `DefaultIx`).

The graph uses **O(|V^2|)** space, with fast edge insertion & amortized node insertion, as well
as efficient graph search and graph algorithms on dense graphs.

This graph is backed by a flattened 2D array. For undirected graphs, only the lower triangular
matrix is stored. Since the backing array stores edge weights, it is recommended to box large
edge weights.

**Generic Parameters:**
- N
- E
- S
- Ty
- Null
- Ix

**Methods:**

- `fn new_undirected() -> Self` - Create a new `MatrixGraph` with undirected edges.
- `fn with_capacity(node_capacity: usize) -> Self` - Create a new `MatrixGraph` with estimated capacity for nodes.
- `fn with_capacity_and_hasher(node_capacity: usize, hasher: S) -> Self` - Create a new `MatrixGraph` with estimated capacity for nodes and a provided hasher.
- `fn clear(self: & mut Self)` - Remove all nodes and edges.
- `fn node_count(self: &Self) -> usize` - Return the number of nodes (also called vertices) in the graph.
- `fn edge_count(self: &Self) -> usize` - Return the number of edges in the graph.
- `fn is_directed(self: &Self) -> bool` - Return whether the graph has directed edges or not.
- `fn add_node(self: & mut Self, weight: N) -> NodeIndex<Ix>` - Add a node (also called vertex) with associated data `weight` to the graph.
- `fn try_add_node(self: & mut Self, weight: N) -> Result<NodeIndex<Ix>, MatrixError>` - Try to add a node (also called vertex) with associated data `weight` to the graph.
- `fn remove_node(self: & mut Self, a: NodeIndex<Ix>) -> N` - Remove `a` from the graph.
- `fn update_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Option<E>` - Update the edge from `a` to `b` to the graph, with its associated data `weight`.
- `fn try_update_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Result<Option<E>, MatrixError>` - Try to update the edge from `a` to `b`, with its associated data `weight`.
- `fn add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E)` - Add an edge from `a` to `b` to the graph, with its associated
- `fn add_or_update_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Result<Option<E>, MatrixError>` - Add or update edge from `a` to `b` to the graph, with its associated
- `fn remove_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> E` - Remove the edge from `a` to `b` to the graph.
- `fn try_remove_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> Option<E>` - Try to remove the edge from `a` to `b`.
- `fn has_edge(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool` - Return `true` if there is an edge between `a` and `b`.
- `fn node_weight(self: &Self, a: NodeIndex<Ix>) -> &N` - Access the weight for node `a`.
- `fn get_node_weight(self: &Self, a: NodeIndex<Ix>) -> Option<&N>` - Try to access the weight for node `a`.
- `fn node_weight_mut(self: & mut Self, a: NodeIndex<Ix>) -> & mut N` - Access the weight for node `a`, mutably.
- `fn get_node_weight_mut(self: & mut Self, a: NodeIndex<Ix>) -> Option<& mut N>` - Try to access the weight for node `a`, mutably.
- `fn edge_weight(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> &E` - Access the weight for edge `e`.
- `fn get_edge_weight(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> Option<&E>` - Access the weight for edge from `a` to `b`.
- `fn edge_weight_mut(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> & mut E` - Access the weight for edge `e`, mutably.
- `fn get_edge_weight_mut(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> Option<& mut E>` - Access the weight for edge from `a` to `b`, mutably.
- `fn neighbors(self: &Self, a: NodeIndex<Ix>) -> Neighbors<Ty, Null, Ix>` - Return an iterator of all nodes with an edge starting from `a`.
- `fn edges(self: &Self, a: NodeIndex<Ix>) -> Edges<Ty, Null, Ix>` - Return an iterator of all edges of `a`.
- `fn from_edges<I>(iterable: I) -> Self` - Create a new `MatrixGraph` from an iterable of edges.
- `fn extend_with_edges<I>(self: & mut Self, iterable: I)` - Extend the graph from an iterable of edges.
- `fn neighbors_directed(self: &Self, a: NodeIndex<Ix>, d: Direction) -> Neighbors<Directed, Null, Ix>` - Return an iterator of all neighbors that have an edge between them and
- `fn edges_directed(self: &Self, a: NodeIndex<Ix>, d: Direction) -> Edges<Directed, Null, Ix>` - Return an iterator of all edges of `a`, in the specified direction.
- `fn new() -> Self` - Create a new `MatrixGraph` with directed edges.

**Traits:** GraphProp, GraphBase, Data

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, ax: NodeIndex<Ix>) -> &N`
- **IndexMut**
  - `fn index_mut(self: & mut Self, (ax, bx): (NodeIndex<Ix>, NodeIndex<Ix>)) -> & mut E`
- **FromGraph6**
  - `fn from_graph6_string(graph6_string: String) -> Self`
- **GetAdjacencyMatrix**
  - `fn adjacency_matrix(self: &Self) -> <Self as >::AdjMatrix`
  - `fn is_adjacent(self: &Self, _: &<Self as >::AdjMatrix, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool`
- **Visitable**
  - `fn visit_map(self: &Self) -> FixedBitSet`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, ix: NodeIndex<Ix>) -> usize`
  - `fn from_index(self: &Self, ix: usize) -> <Self as >::NodeId`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ToGraph6**
  - `fn graph6_string(self: &Self) -> String`
- **IndexMut**
  - `fn index_mut(self: & mut Self, ax: NodeIndex<Ix>) -> & mut N`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize`
- **Default**
  - `fn default() -> Self`
- **Index**
  - `fn index(self: &Self, (ax, bx): (NodeIndex<Ix>, NodeIndex<Ix>)) -> &E`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **Build**
  - `fn add_node(self: & mut Self, weight: <Self as >::NodeWeight) -> <Self as >::NodeId`
  - `fn add_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> Option<<Self as >::EdgeId>`
  - `fn update_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> <Self as >::EdgeId`



## petgraph::matrix_graph::Neighbors

*Struct*

Iterator over the neighbors of a node.

Iterator element type is `NodeIndex<Ix>`.

Created with [`.neighbors()`][1], [`.neighbors_directed()`][2].

[1]: struct.MatrixGraph.html#method.neighbors
[2]: struct.MatrixGraph.html#method.neighbors_directed

**Generic Parameters:**
- 'a
- Ty
- Null
- Ix

**Tuple Struct**: `()`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::matrix_graph::NodeIdentifiers

*Struct*

Iterator over the node identifiers of a graph.

Created from a call to [`.node_identifiers()`][1] on a [`MatrixGraph`][2].

[1]: ../visit/trait.IntoNodeIdentifiers.html#tymethod.node_identifiers
[2]: struct.MatrixGraph.html

**Generic Parameters:**
- 'a
- Ix
- S

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::matrix_graph::NodeIndex

*Type Alias*: `crate::graph::NodeIndex<Ix>`

Node identifier.



## petgraph::matrix_graph::NodeReferences

*Struct*

Iterator over all nodes of a graph.

Created from a call to [`.node_references()`][1] on a [`MatrixGraph`][2].

[1]: ../visit/trait.IntoNodeReferences.html#tymethod.node_references
[2]: struct.MatrixGraph.html

**Generic Parameters:**
- 'a
- N
- Ix
- S

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::matrix_graph::NotZero

*Struct*

`NotZero` is used to optimize the memory usage of edge weights `E` in a
[`MatrixGraph`](struct.MatrixGraph.html), replacing the default `Option<E>` sentinel.

Pre-requisite: edge weight should implement [`Zero`](trait.Zero.html).

Note that if you're already using the standard non-zero types (such as `NonZeroU32`), you don't
have to use this wrapper and can leave the default `Null` type argument.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Traits:** Nullable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## petgraph::matrix_graph::Nullable

*Trait*

Wrapper trait for an `Option`, allowing user-defined structs to be input as containers when
defining a null element.

Note: this trait is currently *sealed* and cannot be implemented for types outside this crate.



## petgraph::matrix_graph::UnMatrix

*Type Alias*: `MatrixGraph<N, E, S, crate::Undirected, Null, Ix>`

A `MatrixGraph` with undirected edges.



## petgraph::matrix_graph::Zero

*Trait*

Base trait for types that can be wrapped in a [`NotZero`](struct.NotZero.html).

Implementors must provide a singleton object that will be used to mark empty edges in a
[`MatrixGraph`](struct.MatrixGraph.html).

Note that this trait is already implemented for the base numeric types.

**Methods:**

- `zero`: Return the singleton object which can be used as a sentinel value.
- `is_zero`: Return true if `self` is equal to the sentinel value.



## petgraph::matrix_graph::node_index

*Function*

Short version of `NodeIndex::new` (with Ix = `DefaultIx`)

```rust
fn node_index(ax: usize) -> NodeIndex
```



