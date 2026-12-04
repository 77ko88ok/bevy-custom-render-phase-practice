**petgraph > graph_impl**

# Module: graph_impl

## Contents

**Modules**

- [`stable_graph`](#stable_graph) - `StableGraph` keeps indices stable across removals.

**Structs**

- [`Edge`](#edge) - The graph's edge type.
- [`EdgeIndex`](#edgeindex) - Edge identifier.
- [`EdgeIndices`](#edgeindices) - Iterator over the edge indices of a graph.
- [`EdgeReference`](#edgereference) - Reference to a `Graph` edge.
- [`EdgeReferences`](#edgereferences) - Iterator over all edges of a graph.
- [`EdgeWeights`](#edgeweights) - Iterator yielding immutable access to all edge weights.
- [`EdgeWeightsMut`](#edgeweightsmut) - Iterator yielding mutable access to all edge weights.
- [`Edges`](#edges) - Iterator over the edges of from or to a node
- [`EdgesConnecting`](#edgesconnecting) - Iterator over the multiple directed edges connecting a source node to a target node
- [`Externals`](#externals) - An iterator over either the nodes without edges to them or from them.
- [`Frozen`](#frozen) - `Frozen` is a graph wrapper.
- [`Graph`](#graph) - `Graph<N, E, Ty, Ix>` is a graph datastructure using an adjacency list representation.
- [`Neighbors`](#neighbors) - Iterator over the neighbors of a node.
- [`Node`](#node) - The graph's node type.
- [`NodeIndex`](#nodeindex) - Node identifier.
- [`NodeIndices`](#nodeindices) - Iterator over the node indices of a graph.
- [`NodeReferences`](#nodereferences) - Iterator over all nodes of a graph.
- [`NodeWeights`](#nodeweights) - Iterator yielding immutable access to all node weights.
- [`NodeWeightsMut`](#nodeweightsmut) - Iterator yielding mutable access to all node weights.
- [`WalkNeighbors`](#walkneighbors) - A “walker” object that can be used to step through the edge list of a node.

**Enums**

- [`GraphError`](#grapherror) - The error type for fallible `Graph` & `StableGraph` operations.

**Functions**

- [`edge_index`](#edge_index) - Short version of `EdgeIndex::new`
- [`node_index`](#node_index) - Short version of `NodeIndex::new`

**Traits**

- [`GraphIndex`](#graphindex) - A `GraphIndex` is a node or edge index.
- [`IndexType`](#indextype) - Trait for the unsigned integer type used for node and edge indices.

**Type Aliases**

- [`DefaultIx`](#defaultix) - The default integer type for graph indices.
- [`DiGraph`](#digraph) - A `Graph` with directed edges.
- [`UnGraph`](#ungraph) - A `Graph` with undirected edges.

---

## petgraph::graph_impl::DefaultIx

*Type Alias*: `u32`

The default integer type for graph indices.
`u32` is the default to reduce the size of the graph's data and improve
performance in the common case.

Used for node and edge indices in `Graph` and `StableGraph`, used
for node indices in `Csr`.



## petgraph::graph_impl::DiGraph

*Type Alias*: `Graph<N, E, crate::Directed, Ix>`

A `Graph` with directed edges.

For example, an edge from *1* to *2* is distinct from an edge from *2* to
*1*.



## petgraph::graph_impl::Edge

*Struct*

The graph's edge type.

**Generic Parameters:**
- E
- Ix

**Fields:**
- `weight: E` - Associated edge data.

**Methods:**

- `fn next_edge(self: &Self, dir: Direction) -> EdgeIndex<Ix>` - Accessor for data structure internals: the next edge for the given direction.
- `fn source(self: &Self) -> NodeIndex<Ix>` - Return the source node index.
- `fn target(self: &Self) -> NodeIndex<Ix>` - Return the target node index.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graph_impl::EdgeIndex

*Struct*

Edge identifier.

**Generic Parameters:**
- Ix

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: usize) -> Self`
- `fn index(self: Self) -> usize`
- `fn end() -> Self` - An invalid `EdgeIndex` used to denote absence of an edge, for example

**Traits:** GraphIndex, Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **From**
  - `fn from(ix: Ix) -> Self`



## petgraph::graph_impl::EdgeIndices

*Struct*

Iterator over the edge indices of a graph.

**Generic Parameters:**
- Ix

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::graph_impl::EdgeReference

*Struct*

Reference to a `Graph` edge.

**Generic Parameters:**
- 'a
- E
- Ix

**Methods:**

- `fn weight(self: &Self) -> &'a E` - Access the edge’s weight.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **EdgeRef**
  - `fn source(self: &Self) -> <Self as >::NodeId`
  - `fn target(self: &Self) -> <Self as >::NodeId`
  - `fn weight(self: &Self) -> &E`
  - `fn id(self: &Self) -> <Self as >::EdgeId`



## petgraph::graph_impl::EdgeReferences

*Struct*

Iterator over all edges of a graph.

**Generic Parameters:**
- 'a
- E
- Ix

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graph_impl::EdgeWeights

*Struct*

Iterator yielding immutable access to all edge weights.

**Generic Parameters:**
- 'a
- E
- Ix



## petgraph::graph_impl::EdgeWeightsMut

*Struct*

Iterator yielding mutable access to all edge weights.

**Generic Parameters:**
- 'a
- E
- Ix

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a  mut E>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::graph_impl::Edges

*Struct*

Iterator over the edges of from or to a node

**Generic Parameters:**
- 'a
- E
- Ty
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graph_impl::EdgesConnecting

*Struct*

Iterator over the multiple directed edges connecting a source node to a target node

**Generic Parameters:**
- 'a
- E
- Ty
- Ix

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<EdgeReference<'a, E, Ix>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::graph_impl::Externals

*Struct*

An iterator over either the nodes without edges to them or from them.

**Generic Parameters:**
- 'a
- N
- Ty
- Ix

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<NodeIndex<Ix>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::graph_impl::Frozen

*Struct*

`Frozen` is a graph wrapper.

The `Frozen` only allows shared access (read-only) to the
underlying graph `G`, but it allows mutable access to its
node and edge weights.

This is used to ensure immutability of the graph's structure
while permitting weights to be both read and written.

See indexing implementations and the traits `Data` and `DataMap`
for read-write access to the graph's weights.

**Generic Parameters:**
- 'a
- G

**Tuple Struct**: `()`

**Methods:**

- `fn index_twice_mut<T, U>(self: & mut Self, i: T, j: U) -> (& mut <Graph<N, E, Ty, Ix> as Index>::Output, & mut <Graph<N, E, Ty, Ix> as Index>::Output)` - Index the `Graph` by two indices, any combination of
- `fn new(gr: &'a  mut G) -> Self` - Create a new `Frozen` from a mutable reference to a graph.

**Traits:** NodeCompactIndexable, GraphProp, Data, GraphBase

**Trait Implementations:**

- **Visitable**
  - `fn visit_map(self: &Self) -> <Self as >::Map`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::NodeId`
- **IndexMut**
  - `fn index_mut(self: & mut Self, i: I) -> & mut <G as >::Output`
- **EdgeIndexable**
  - `fn edge_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::EdgeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::EdgeId`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize`
- **DataMapMut**
  - `fn node_weight_mut(self: & mut Self, id: <Self as >::NodeId) -> Option<& mut <Self as >::NodeWeight>`
  - `fn edge_weight_mut(self: & mut Self, id: <Self as >::EdgeId) -> Option<& mut <Self as >::EdgeWeight>`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **Deref**
  - `fn deref(self: &Self) -> &G`
- **GetAdjacencyMatrix**
  - `fn adjacency_matrix(self: &Self) -> <Self as >::AdjMatrix`
  - `fn is_adjacent(self: &Self, matrix: &<Self as >::AdjMatrix, a: <Self as >::NodeId, b: <Self as >::NodeId) -> bool`
- **Index**
  - `fn index(self: &Self, i: I) -> &<G as >::Output`
- **DataMap**
  - `fn node_weight(self: &Self, id: <Self as >::NodeId) -> Option<&<Self as >::NodeWeight>`
  - `fn edge_weight(self: &Self, id: <Self as >::EdgeId) -> Option<&<Self as >::EdgeWeight>`



## petgraph::graph_impl::Graph

*Struct*

`Graph<N, E, Ty, Ix>` is a graph datastructure using an adjacency list representation.

`Graph` is parameterized over:

- Associated data `N` for nodes and `E` for edges, called *weights*.
  The associated data can be of arbitrary type.
- Edge type `Ty` that determines whether the graph edges are directed or undirected.
- Index type `Ix`, which determines the maximum size of the graph.

The `Graph` is a regular Rust collection and is `Send` and `Sync` (as long
as associated data `N` and `E` are).

The graph uses **O(|V| + |E|)** space where V is the set of nodes and E is the number
of edges, and allows fast node and edge insert,
efficient graph search and graph algorithms.
It implements **O(e')** edge lookup and edge and node removals, where **e'**
is some local measure of edge count.
Based on the graph datastructure used in rustc.

Here's an example of building a graph with directed edges, and below
an illustration of how it could be rendered with graphviz (see
[`Dot`](../dot/struct.Dot.html)):

```
use petgraph::Graph;

let mut deps = Graph::<&str, &str>::new();
let pg = deps.add_node("petgraph");
let fb = deps.add_node("fixedbitset");
let qc = deps.add_node("quickcheck");
let rand = deps.add_node("rand");
let libc = deps.add_node("libc");
deps.extend_with_edges(&[
    (pg, fb), (pg, qc),
    (qc, rand), (rand, libc), (qc, libc),
]);
```

![graph-example](https://bluss.github.io/ndarray/images/graph-example.svg)

### Graph Indices

The graph maintains indices for nodes and edges, and node and edge
weights may be accessed mutably. Indices range in a compact interval, for
example for *n* nodes indices are 0 to *n* - 1 inclusive.

`NodeIndex` and `EdgeIndex` are types that act as references to nodes and edges,
but these are only stable across certain operations:

* **Removing nodes or edges may shift other indices.** Removing a node will
  force the last node to shift its index to take its place. Similarly,
  removing an edge shifts the index of the last edge.
* Adding nodes or edges keeps indices stable.

The `Ix` parameter is `u32` by default. The goal is that you can ignore this parameter
completely unless you need a very big graph -- then you can use `usize`.

* The fact that the node and edge indices in the graph each are numbered in compact
  intervals (from 0 to *n* - 1 for *n* nodes) simplifies some graph algorithms.

* You can select graph index integer type after the size of the graph. A smaller
  size may have better performance.

* Using indices allows mutation while traversing the graph, see `Dfs`,
  and `.neighbors(a).detach()`.

* You can create several graphs using the equal node indices but with
  differing weights or differing edges.

* Indices don't allow as much compile time checking as references.


**Generic Parameters:**
- N
- E
- Ty
- Ix

**Methods:**

- `fn new() -> Self` - Create a new `Graph` with directed edges.
- `fn new_undirected() -> Self` - Create a new `Graph` with undirected edges.
- `fn with_capacity(nodes: usize, edges: usize) -> Self` - Create a new `Graph` with estimated capacity.
- `fn node_count(self: &Self) -> usize` - Return the number of nodes (also called vertices) in the graph.
- `fn edge_count(self: &Self) -> usize` - Return the number of edges in the graph.
- `fn is_directed(self: &Self) -> bool` - Whether the graph has directed edges or not.
- `fn add_node(self: & mut Self, weight: N) -> NodeIndex<Ix>` - Add a node (also called vertex) with associated data `weight` to the graph.
- `fn try_add_node(self: & mut Self, weight: N) -> Result<NodeIndex<Ix>, GraphError>` - Try to add a node (also called vertex) with associated data `weight` to the graph.
- `fn node_weight(self: &Self, a: NodeIndex<Ix>) -> Option<&N>` - Access the weight for node `a`.
- `fn node_weight_mut(self: & mut Self, a: NodeIndex<Ix>) -> Option<& mut N>` - Access the weight for node `a`, mutably.
- `fn add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> EdgeIndex<Ix>` - Add an edge from `a` to `b` to the graph, with its associated
- `fn try_add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Result<EdgeIndex<Ix>, GraphError>` - Try to add an edge from a to b to the graph, with its associated
- `fn update_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> EdgeIndex<Ix>` - Add or update an edge from `a` to `b`.
- `fn try_update_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Result<EdgeIndex<Ix>, GraphError>` - Try to add or update an edge from `a` to `b`.
- `fn edge_weight(self: &Self, e: EdgeIndex<Ix>) -> Option<&E>` - Access the weight for edge `e`.
- `fn edge_weight_mut(self: & mut Self, e: EdgeIndex<Ix>) -> Option<& mut E>` - Access the weight for edge `e`, mutably.
- `fn edge_endpoints(self: &Self, e: EdgeIndex<Ix>) -> Option<(NodeIndex<Ix>, NodeIndex<Ix>)>` - Access the source and target nodes for `e`.
- `fn remove_node(self: & mut Self, a: NodeIndex<Ix>) -> Option<N>` - Remove `a` from the graph if it exists, and return its weight.
- `fn remove_edge(self: & mut Self, e: EdgeIndex<Ix>) -> Option<E>` - Remove an edge and return its edge weight, or `None` if it didn't exist.
- `fn neighbors(self: &Self, a: NodeIndex<Ix>) -> Neighbors<E, Ix>` - Return an iterator of all nodes with an edge starting from `a`.
- `fn neighbors_directed(self: &Self, a: NodeIndex<Ix>, dir: Direction) -> Neighbors<E, Ix>` - Return an iterator of all neighbors that have an edge between them and
- `fn neighbors_undirected(self: &Self, a: NodeIndex<Ix>) -> Neighbors<E, Ix>` - Return an iterator of all neighbors that have an edge between them and
- `fn edges(self: &Self, a: NodeIndex<Ix>) -> Edges<E, Ty, Ix>` - Return an iterator of all edges of `a`.
- `fn edges_directed(self: &Self, a: NodeIndex<Ix>, dir: Direction) -> Edges<E, Ty, Ix>` - Return an iterator of all edges of `a`, in the specified direction.
- `fn edges_connecting(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> EdgesConnecting<E, Ty, Ix>` - Return an iterator over all the edges connecting `a` and `b`.
- `fn contains_edge(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool` - Lookup if there is an edge from `a` to `b`.
- `fn find_edge(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> Option<EdgeIndex<Ix>>` - Lookup an edge from `a` to `b`.
- `fn find_edge_undirected(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> Option<(EdgeIndex<Ix>, Direction)>` - Lookup an edge between `a` and `b`, in either direction.
- `fn externals(self: &Self, dir: Direction) -> Externals<N, Ty, Ix>` - Return an iterator over either the nodes without edges to them
- `fn node_indices(self: &Self) -> NodeIndices<Ix>` - Return an iterator over the node indices of the graph.
- `fn node_weights_mut(self: & mut Self) -> NodeWeightsMut<N, Ix>` - Return an iterator yielding mutable access to all node weights.
- `fn node_weights(self: &Self) -> NodeWeights<N, Ix>` - Return an iterator yielding immutable access to all node weights.
- `fn edge_indices(self: &Self) -> EdgeIndices<Ix>` - Return an iterator over the edge indices of the graph
- `fn edge_references(self: &Self) -> EdgeReferences<E, Ix>` - Create an iterator over all edges, in indexed order.
- `fn edge_weights(self: &Self) -> EdgeWeights<E, Ix>` - Return an iterator yielding immutable access to all edge weights.
- `fn edge_weights_mut(self: & mut Self) -> EdgeWeightsMut<E, Ix>` - Return an iterator yielding mutable access to all edge weights.
- `fn raw_nodes(self: &Self) -> &[Node<N, Ix>]` - Access the internal node array.
- `fn raw_edges(self: &Self) -> &[Edge<E, Ix>]` - Access the internal edge array.
- `fn into_nodes_edges(self: Self) -> (Vec<Node<N, Ix>>, Vec<Edge<E, Ix>>)` - Convert the graph into a vector of Nodes and a vector of Edges
- `fn first_edge(self: &Self, a: NodeIndex<Ix>, dir: Direction) -> Option<EdgeIndex<Ix>>` - Accessor for data structure internals: the first edge in the given direction.
- `fn next_edge(self: &Self, e: EdgeIndex<Ix>, dir: Direction) -> Option<EdgeIndex<Ix>>` - Accessor for data structure internals: the next edge for the given direction.
- `fn index_twice_mut<T, U>(self: & mut Self, i: T, j: U) -> (& mut <Self as Index>::Output, & mut <Self as Index>::Output)` - Index the `Graph` by two indices, any combination of
- `fn reverse(self: & mut Self)` - Reverse the direction of all edges
- `fn clear(self: & mut Self)` - Remove all nodes and edges
- `fn clear_edges(self: & mut Self)` - Remove all edges
- `fn capacity(self: &Self) -> (usize, usize)` - Return the current node and edge capacity of the graph.
- `fn reserve_nodes(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more nodes to be inserted in
- `fn reserve_edges(self: & mut Self, additional: usize)` - Reserves capacity for at least `additional` more edges to be inserted in
- `fn reserve_exact_nodes(self: & mut Self, additional: usize)` - Reserves the minimum capacity for exactly `additional` more nodes to be
- `fn reserve_exact_edges(self: & mut Self, additional: usize)` - Reserves the minimum capacity for exactly `additional` more edges to be
- `fn shrink_to_fit_nodes(self: & mut Self)` - Shrinks the capacity of the underlying nodes collection as much as possible.
- `fn shrink_to_fit_edges(self: & mut Self)` - Shrinks the capacity of the underlying edges collection as much as possible.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the graph as much as possible.
- `fn retain_nodes<F>(self: & mut Self, visit: F)` - Keep all nodes that return `true` from the `visit` closure,
- `fn retain_edges<F>(self: & mut Self, visit: F)` - Keep all edges that return `true` from the `visit` closure,
- `fn from_edges<I>(iterable: I) -> Self` - Create a new `Graph` from an iterable of edges.
- `fn extend_with_edges<I>(self: & mut Self, iterable: I)` - Extend the graph from an iterable of edges.
- `fn map<'a, F, G, N2, E2>(self: &'a Self, node_map: F, edge_map: G) -> Graph<N2, E2, Ty, Ix>` - Create a new `Graph` by mapping node and
- `fn map_owned<F, G, N2, E2>(self: Self, node_map: F, edge_map: G) -> Graph<N2, E2, Ty, Ix>` - Create a new `Graph` by mapping node and edge weights to new values,
- `fn filter_map<'a, F, G, N2, E2>(self: &'a Self, node_map: F, edge_map: G) -> Graph<N2, E2, Ty, Ix>` - Create a new `Graph` by mapping nodes and edges.
- `fn filter_map_owned<F, G, N2, E2>(self: Self, node_map: F, edge_map: G) -> Graph<N2, E2, Ty, Ix>` - Create a new `Graph` by mapping nodes and edges,
- `fn into_edge_type<NewTy>(self: Self) -> Graph<N, E, NewTy, Ix>` - Convert the graph into either undirected or directed. No edge adjustments

**Traits:** GraphBase, GraphProp, NodeCompactIndexable, Data

**Trait Implementations:**

- **GetAdjacencyMatrix**
  - `fn adjacency_matrix(self: &Self) -> FixedBitSet`
  - `fn is_adjacent(self: &Self, matrix: &FixedBitSet, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool`
- **Index**
  - `fn index(self: &Self, index: NodeIndex<Ix>) -> &N`
- **FromGraph6**
  - `fn from_graph6_string(graph6_string: String) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Build**
  - `fn add_node(self: & mut Self, weight: <Self as >::NodeWeight) -> <Self as >::NodeId`
  - `fn add_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> Option<<Self as >::EdgeId>`
  - `fn update_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> <Self as >::EdgeId`
- **Index**
  - `fn index(self: &Self, index: EdgeIndex<Ix>) -> &E`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **ToGraph6**
  - `fn graph6_string(self: &Self) -> String`
- **Visitable**
  - `fn visit_map(self: &Self) -> FixedBitSet`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, ix: NodeIndex<Ix>) -> usize`
  - `fn from_index(self: &Self, ix: usize) -> <Self as >::NodeId`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: NodeIndex<Ix>) -> & mut N`
- **FromElements**
  - `fn from_elements<I>(iterable: I) -> Self`
- **Default**
  - `fn default() -> Self`
- **DataMapMut**
  - `fn node_weight_mut(self: & mut Self, id: <Self as >::NodeId) -> Option<& mut <Self as >::NodeWeight>`
  - `fn edge_weight_mut(self: & mut Self, id: <Self as >::EdgeId) -> Option<& mut <Self as >::EdgeWeight>`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: EdgeIndex<Ix>) -> & mut E`
- **Create**
  - `fn with_capacity(nodes: usize, edges: usize) -> Self`
- **EdgeIndexable**
  - `fn edge_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, ix: EdgeIndex<Ix>) -> usize`
  - `fn from_index(self: &Self, ix: usize) -> <Self as >::EdgeId`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **DataMap**
  - `fn node_weight(self: &Self, id: <Self as >::NodeId) -> Option<&<Self as >::NodeWeight>`
  - `fn edge_weight(self: &Self, id: <Self as >::EdgeId) -> Option<&<Self as >::EdgeWeight>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, rhs: &Self)`
- **From**
  - `fn from(graph: StableGraph<N, E, Ty, Ix>) -> Self`



## petgraph::graph_impl::GraphError

*Enum*

The error type for fallible `Graph` & `StableGraph` operations.

**Variants:**
- `NodeIxLimit` - The Graph is at the maximum number of nodes for its index.
- `EdgeIxLimit` - The Graph is at the maximum number of edges for its index.
- `NodeMissed(usize)` - The node with the specified index is missing from the graph.
- `NodeOutBounds` - Node indices out of bounds.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## petgraph::graph_impl::GraphIndex

*Trait*

A `GraphIndex` is a node or edge index.



## petgraph::graph_impl::IndexType

*Trait*

Trait for the unsigned integer type used for node and edge indices.

# Safety

Marked `unsafe` because: the trait must faithfully preserve
and convert index values.

**Methods:**

- `new`
- `index`
- `max`



## petgraph::graph_impl::Neighbors

*Struct*

Iterator over the neighbors of a node.

Iterator element type is `NodeIndex<Ix>`.

Created with [`.neighbors()`][1], [`.neighbors_directed()`][2] or
[`.neighbors_undirected()`][3].

[1]: struct.Graph.html#method.neighbors
[2]: struct.Graph.html#method.neighbors_directed
[3]: struct.Graph.html#method.neighbors_undirected

**Generic Parameters:**
- 'a
- E
- Ix

**Methods:**

- `fn detach(self: &Self) -> WalkNeighbors<Ix>` - Return a “walker” object that can be used to step through the

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<NodeIndex<Ix>>`



## petgraph::graph_impl::Node

*Struct*

The graph's node type.

**Generic Parameters:**
- N
- Ix

**Fields:**
- `weight: N` - Associated node data.

**Methods:**

- `fn next_edge(self: &Self, dir: Direction) -> EdgeIndex<Ix>` - Accessor for data structure internals: the first edge in the given direction.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::graph_impl::NodeIndex

*Struct*

Node identifier.

**Generic Parameters:**
- Ix

**Tuple Struct**: `()`

**Methods:**

- `fn new(x: usize) -> Self`
- `fn index(self: Self) -> usize`
- `fn end() -> Self`

**Traits:** GraphIndex, Eq, Copy

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **From**
  - `fn from(ix: Ix) -> Self`
- **IndexType**
  - `fn index(self: &Self) -> usize`
  - `fn new(x: usize) -> Self`
  - `fn max() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## petgraph::graph_impl::NodeIndices

*Struct*

Iterator over the node indices of a graph.

**Generic Parameters:**
- Ix

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::graph_impl::NodeReferences

*Struct*

Iterator over all nodes of a graph.

**Generic Parameters:**
- 'a
- N
- Ix

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::graph_impl::NodeWeights

*Struct*

Iterator yielding immutable access to all node weights.

**Generic Parameters:**
- 'a
- N
- Ix



## petgraph::graph_impl::NodeWeightsMut

*Struct*

Iterator yielding mutable access to all node weights.

**Generic Parameters:**
- 'a
- N
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a  mut N>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::graph_impl::UnGraph

*Type Alias*: `Graph<N, E, crate::Undirected, Ix>`

A `Graph` with undirected edges.

For example, an edge between *1* and *2* is equivalent to an edge between
*2* and *1*.



## petgraph::graph_impl::WalkNeighbors

*Struct*

A “walker” object that can be used to step through the edge list of a node.

Created with [`.detach()`](struct.Neighbors.html#method.detach).

The walker does not borrow from the graph, so it lets you step through
neighbors or incident edges while also mutating graph weights, as
in the following example:

```
use petgraph::{Graph, Incoming};
use petgraph::visit::Dfs;

let mut gr = Graph::new();
let a = gr.add_node(0.);
let b = gr.add_node(0.);
let c = gr.add_node(0.);
gr.add_edge(a, b, 3.);
gr.add_edge(b, c, 2.);
gr.add_edge(c, b, 1.);

// step through the graph and sum incoming edges into the node weight
let mut dfs = Dfs::new(&gr, a);
while let Some(node) = dfs.next(&gr) {
    // use a detached neighbors walker
    let mut edges = gr.neighbors_directed(node, Incoming).detach();
    while let Some(edge) = edges.next_edge(&gr) {
        gr[node] += gr[edge];
    }
}

// check the result
assert_eq!(gr[a], 0.);
assert_eq!(gr[b], 4.);
assert_eq!(gr[c], 2.);
```

**Generic Parameters:**
- Ix

**Methods:**

- `fn next<N, E, Ty>(self: & mut Self, g: &Graph<N, E, Ty, Ix>) -> Option<(EdgeIndex<Ix>, NodeIndex<Ix>)>` - Step to the next edge and its endpoint node in the walk for graph `g`.
- `fn next_node<N, E, Ty>(self: & mut Self, g: &Graph<N, E, Ty, Ix>) -> Option<NodeIndex<Ix>>`
- `fn next_edge<N, E, Ty>(self: & mut Self, g: &Graph<N, E, Ty, Ix>) -> Option<EdgeIndex<Ix>>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graph_impl::edge_index

*Function*

Short version of `EdgeIndex::new`

```rust
fn edge_index<Ix>(index: usize) -> EdgeIndex<Ix>
```



## petgraph::graph_impl::node_index

*Function*

Short version of `NodeIndex::new`

```rust
fn node_index<Ix>(index: usize) -> NodeIndex<Ix>
```



## Module: stable_graph

`StableGraph` keeps indices stable across removals.

Depends on `feature = "stable_graph"`.




