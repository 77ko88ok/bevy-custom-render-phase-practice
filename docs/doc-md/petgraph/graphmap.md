**petgraph > graphmap**

# Module: graphmap

## Contents

**Structs**

- [`AllEdges`](#alledges)
- [`AllEdgesMut`](#alledgesmut)
- [`Edges`](#edges)
- [`EdgesDirected`](#edgesdirected)
- [`GraphMap`](#graphmap) - `GraphMap<N, E, Ty>` is a graph datastructure using an associative array
- [`Neighbors`](#neighbors)
- [`NeighborsDirected`](#neighborsdirected)
- [`NodeIdentifiers`](#nodeidentifiers)
- [`NodeReferences`](#nodereferences)
- [`Nodes`](#nodes)
- [`Ptr`](#ptr) - A reference that is hashed and compared by its pointer value.

**Traits**

- [`NodeTrait`](#nodetrait) - A trait group for `GraphMap`'s node identifier.

**Type Aliases**

- [`DiGraphMap`](#digraphmap) - A `GraphMap` with directed edges.
- [`UnGraphMap`](#ungraphmap) - A `GraphMap` with undirected edges.

---

## petgraph::graphmap::AllEdges

*Struct*

**Generic Parameters:**
- 'a
- N
- E
- Ty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::graphmap::AllEdgesMut

*Struct*

**Generic Parameters:**
- 'a
- N
- E
- Ty

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn count(self: Self) -> usize`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::graphmap::DiGraphMap

*Type Alias*: `GraphMap<N, E, crate::Directed, S>`

A `GraphMap` with directed edges.

For example, an edge from *1* to *2* is distinct from an edge from *2* to
*1*.



## petgraph::graphmap::Edges

*Struct*

**Generic Parameters:**
- 'a
- N
- E
- Ty
- S

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graphmap::EdgesDirected

*Struct*

**Generic Parameters:**
- 'a
- N
- E
- Ty
- S

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::graphmap::GraphMap

*Struct*

`GraphMap<N, E, Ty>` is a graph datastructure using an associative array
of its node weights `N`.

It uses an combined adjacency list and sparse adjacency matrix
representation, using **O(|V| + |E|)** space where V is the set of nodes
and E is the set of edges, and allows testing for edge
existence in constant time.

`GraphMap` is parameterized over:

- Associated data `N` for nodes and `E` for edges, called *weights*.
- The node weight `N` must implement `Copy` and will be used as node
  identifier, duplicated into several places in the data structure.
  It must be suitable as a hash table key (implementing `Eq + Hash`).
  The node type must also implement `Ord` so that the implementation can
  order the pair (`a`, `b`) for an edge connecting any two nodes `a` and `b`.
- `E` can be of arbitrary type.
- Edge type `Ty` that determines whether the graph edges are directed or
  undirected.

You can use the type aliases `UnGraphMap` and `DiGraphMap` for convenience.

`GraphMap` does not allow parallel edges, but self loops are allowed.

Depends on crate feature `graphmap` (default).

**Generic Parameters:**
- N
- E
- Ty
- S

**Methods:**

- `fn capacity(self: &Self) -> (usize, usize)` - Return the current node and edge capacity of the graph.
- `fn is_directed(self: &Self) -> bool` - Whether the graph has directed edges.
- `fn from_edges<I>(iterable: I) -> Self` - Create a new `GraphMap` from an iterable of edges.
- `fn node_count(self: &Self) -> usize` - Return the number of nodes in the graph.
- `fn edge_count(self: &Self) -> usize` - Return the number of edges in the graph.
- `fn clear(self: & mut Self)` - Remove all nodes and edges
- `fn add_node(self: & mut Self, n: N) -> N` - Add node `n` to the graph.
- `fn remove_node(self: & mut Self, n: N) -> bool` - Remove node `n` from the graph.
- `fn contains_node(self: &Self, n: N) -> bool` - Return `true` if the node is contained in the graph.
- `fn add_edge(self: & mut Self, a: N, b: N, weight: E) -> Option<E>` - Add an edge connecting `a` and `b` to the graph, with associated
- `fn remove_edge(self: & mut Self, a: N, b: N) -> Option<E>` - Remove edge from `a` to `b` from the graph and return the edge weight.
- `fn contains_edge(self: &Self, a: N, b: N) -> bool` - Return `true` if the edge connecting `a` with `b` is contained in the graph.
- `fn nodes(self: &Self) -> Nodes<N>` - Return an iterator over the nodes of the graph.
- `fn neighbors(self: &Self, a: N) -> Neighbors<N, Ty>` - Return an iterator of all nodes with an edge starting from `a`.
- `fn neighbors_directed(self: &Self, a: N, dir: Direction) -> NeighborsDirected<N, Ty>` - Return an iterator of all neighbors that have an edge between them and
- `fn edges(self: &Self, a: N) -> Edges<N, E, Ty, S>` - Return an iterator of target nodes with an edge starting from `a`,
- `fn edges_directed(self: &Self, a: N, dir: Direction) -> EdgesDirected<N, E, Ty, S>` - Return an iterator of target nodes with an edge starting from `a`,
- `fn edge_weight(self: &Self, a: N, b: N) -> Option<&E>` - Return a reference to the edge weight connecting `a` with `b`, or
- `fn edge_weight_mut(self: & mut Self, a: N, b: N) -> Option<& mut E>` - Return a mutable reference to the edge weight connecting `a` with `b`, or
- `fn all_edges(self: &Self) -> AllEdges<N, E, Ty>` - Return an iterator over all edges of the graph with their weight in arbitrary order.
- `fn all_edges_mut(self: & mut Self) -> AllEdgesMut<N, E, Ty>` - Return an iterator over all edges of the graph in arbitrary order, with a mutable reference
- `fn into_graph<Ix>(self: Self) -> Graph<N, E, Ty, Ix>` - Return a `Graph` that corresponds to this `GraphMap`.
- `fn from_graph<Ix>(graph: Graph<N, E, Ty, Ix>) -> Self` - Creates a `GraphMap` that corresponds to the given `Graph`.
- `fn new() -> Self` - Create a new `GraphMap`
- `fn with_capacity(nodes: usize, edges: usize) -> Self` - Create a new `GraphMap` with estimated capacity.
- `fn with_capacity_and_hasher(nodes: usize, edges: usize, hasher: S) -> Self` - Create a new `GraphMap` with estimated capacity, and specified hasher.

**Traits:** GraphBase, GraphProp, NodeCompactIndexable, Data

**Trait Implementations:**

- **DataMap**
  - `fn edge_weight(self: &Self, id: <Self as >::EdgeId) -> Option<&<Self as >::EdgeWeight>`
  - `fn node_weight(self: &Self, id: <Self as >::NodeId) -> Option<&<Self as >::NodeWeight>`
- **Serialize**
  - `fn serialize<Ser>(self: &Self, serializer: Ser) -> Result<<Ser as >::Ok, <Ser as >::Error>` - Serializes the given `GraphMap` into the same format as the standard
- **ToGraph6**
  - `fn graph6_string(self: &Self) -> String`
- **Extend**
  - `fn extend<I>(self: & mut Self, iterable: I)`
- **FromElements**
  - `fn from_elements<I>(iterable: I) -> Self`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: (N, N)) -> & mut E`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Create**
  - `fn with_capacity(nodes: usize, edges: usize) -> Self`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>` - Deserializes into a new `GraphMap` from the same format as the standard
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **GetAdjacencyMatrix**
  - `fn adjacency_matrix(self: &Self)`
  - `fn is_adjacent(self: &Self, _: &(), a: N, b: N) -> bool`
- **Visitable**
  - `fn visit_map(self: &Self) -> HashSet<N>`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, ix: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, ix: usize) -> <Self as >::NodeId`
- **Default**
  - `fn default() -> Self`
- **Build**
  - `fn add_node(self: & mut Self, weight: <Self as >::NodeWeight) -> <Self as >::NodeId`
  - `fn add_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> Option<<Self as >::EdgeId>`
  - `fn update_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> <Self as >::EdgeId`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **FromIterator**
  - `fn from_iter<I>(iterable: I) -> Self`
- **FromGraph6**
  - `fn from_graph6_string(graph6_string: String) -> Self`
- **EdgeIndexable**
  - `fn edge_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, ix: <Self as >::EdgeId) -> usize`
  - `fn from_index(self: &Self, ix: usize) -> <Self as >::EdgeId`
- **Index**
  - `fn index(self: &Self, index: (N, N)) -> &E`



## petgraph::graphmap::Neighbors

*Struct*

**Generic Parameters:**
- 'a
- N
- Ty

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<N>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::graphmap::NeighborsDirected

*Struct*

**Generic Parameters:**
- 'a
- N
- Ty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<N>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graphmap::NodeIdentifiers

*Struct*

**Generic Parameters:**
- 'a
- N
- E
- Ty

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::graphmap::NodeReferences

*Struct*

**Generic Parameters:**
- 'a
- N
- E
- Ty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graphmap::NodeTrait

*Trait*

A trait group for `GraphMap`'s node identifier.



## petgraph::graphmap::Nodes

*Struct*

**Generic Parameters:**
- 'a
- N

**Trait Implementations:**

- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, accum: B, f: F) -> B`
  - `fn rfind<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::graphmap::Ptr

*Struct*

A reference that is hashed and compared by its pointer value.

`Ptr` is used for certain configurations of `GraphMap`,
in particular in the combination where the node type for
`GraphMap` is something of type for example `Ptr(&Cell<T>)`,
with the `Cell<T>` being `TypedArena` allocated.

**Generic Parameters:**
- 'b
- T

**Tuple Struct**: `(&'b T)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Ptr<'b, T>) -> Option<Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Ptr<'b, T>) -> Ordering` - Ptr is ordered by pointer value, i.e. an arbitrary but stable and total order.
- **Deref**
  - `fn deref(self: &Self) -> &T`
- **Hash**
  - `fn hash<H>(self: &Self, st: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Ptr<'b, T>) -> bool` - Ptr compares by pointer equality, i.e if they point to the same value



## petgraph::graphmap::UnGraphMap

*Type Alias*: `GraphMap<N, E, crate::Undirected, S>`

A `GraphMap` with undirected edges.

For example, an edge between *1* and *2* is equivalent to an edge between
*2* and *1*.



