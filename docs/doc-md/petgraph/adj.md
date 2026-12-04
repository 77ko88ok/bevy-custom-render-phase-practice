**petgraph > adj**

# Module: adj

## Contents

**Structs**

- [`EdgeIndex`](#edgeindex) - Adjacency list edge index type, a pair of integers.
- [`EdgeIndices`](#edgeindices)
- [`EdgeReference`](#edgereference) - A reference to an edge of the graph.
- [`EdgeReferences`](#edgereferences) - An iterator over the [`EdgeReference`] of all the edges of the graph.
- [`List`](#list) - An adjacency list with labeled edges.
- [`Neighbors`](#neighbors) - An iterator over the indices of the neighbors of a node.
- [`NodeIndices`](#nodeindices) - An iterator over all node indices in the graph.
- [`OutgoingEdgeIndices`](#outgoingedgeindices) - An Iterator over the indices of the outgoing edges from a node.
- [`OutgoingEdgeReferences`](#outgoingedgereferences) - Iterator over the [`EdgeReference`] of the outgoing edges from a node.

**Type Aliases**

- [`NodeIndex`](#nodeindex) - Adjacency list node index type, a plain integer.
- [`UnweightedList`](#unweightedlist) - A very simple adjacency list with no node or label weights.

---

## petgraph::adj::EdgeIndex

*Struct*

Adjacency list edge index type, a pair of integers.

**Generic Parameters:**
- Ix

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## petgraph::adj::EdgeIndices

*Struct*

**Generic Parameters:**
- 'a
- E
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<EdgeIndex<Ix>>`



## petgraph::adj::EdgeReference

*Struct*

A reference to an edge of the graph.

**Generic Parameters:**
- 'a
- E
- Ix

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **EdgeRef**
  - `fn source(self: &Self) -> <Self as >::NodeId`
  - `fn target(self: &Self) -> <Self as >::NodeId`
  - `fn id(self: &Self) -> <Self as >::EdgeId`
  - `fn weight(self: &Self) -> &<Self as >::Weight`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::adj::EdgeReferences

*Struct*

An iterator over the [`EdgeReference`] of all the edges of the graph.

**Generic Parameters:**
- 'a
- E
- Ix

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## petgraph::adj::List

*Struct*

An adjacency list with labeled edges.

Can be interpreted as a directed graph
with unweighted nodes.

This is the most simple adjacency list you can imagine. [`Graph`](../graph/struct.Graph.html), in contrast,
maintains both the list of successors and predecessors for each node,
which is a different trade-off.

Allows parallel edges and self-loops.

This data structure is append-only (except for [`clear`](#method.clear)), so indices
returned at some point for a given graph will stay valid with this same
graph until it is dropped or [`clear`](#method.clear) is called.

Space consumption: **O(|E|)**.

**Generic Parameters:**
- E
- Ix

**Methods:**

- `fn new() -> List<E, Ix>` - Creates a new, empty adjacency list.
- `fn with_capacity(nodes: usize) -> List<E, Ix>` - Creates a new, empty adjacency list tailored for `nodes` nodes.
- `fn clear(self: & mut Self)` - Removes all nodes and edges from the list.
- `fn edge_count(self: &Self) -> usize` - Returns the number of edges in the list
- `fn add_node(self: & mut Self) -> NodeIndex<Ix>` - Adds a new node to the list. This allocates a new `Vec` and then should
- `fn add_node_with_capacity(self: & mut Self, successors: usize) -> NodeIndex<Ix>` - Adds a new node to the list. This allocates a new `Vec` and then should
- `fn add_node_from_edges<I>(self: & mut Self, edges: I) -> NodeIndex<Ix>` - Adds a new node to the list by giving its list of successors and the corresponding
- `fn add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> EdgeIndex<Ix>` - Add an edge from `a` to `b` to the graph, with its associated
- `fn edge_endpoints(self: &Self, e: EdgeIndex<Ix>) -> Option<(NodeIndex<Ix>, NodeIndex<Ix>)>` - Accesses the source and target of edge `e`
- `fn edge_indices_from(self: &Self, a: NodeIndex<Ix>) -> OutgoingEdgeIndices<Ix>`
- `fn contains_edge(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool` - Lookups whether there is an edge from `a` to `b`.
- `fn find_edge(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> Option<EdgeIndex<Ix>>` - Lookups whether there is an edge from `a` to `b`.
- `fn node_indices(self: &Self) -> NodeIndices<Ix>` - Returns an iterator over all node indices of the graph.
- `fn edge_indices(self: &Self) -> EdgeIndices<E, Ix>` - Returns an iterator over all edge indices of the graph.

**Traits:** Data, GraphBase, NodeCompactIndexable

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Build**
  - `fn add_node(self: & mut Self, _weight: ()) -> NodeIndex<Ix>` - Adds a new node to the list. This allocates a new `Vec` and then should
  - `fn add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Option<EdgeIndex<Ix>>` - Add an edge from `a` to `b` to the graph, with its associated
  - `fn update_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> EdgeIndex<Ix>` - Updates or adds an edge from `a` to `b` to the graph, with its associated
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **GraphProp**
  - `fn is_directed(self: &Self) -> bool`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize` - Returns the number of edges in the list
- **GetAdjacencyMatrix**
  - `fn adjacency_matrix(self: &Self) -> FixedBitSet`
  - `fn is_adjacent(self: &Self, matrix: &FixedBitSet, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool`
- **DataMapMut**
  - `fn node_weight_mut(self: & mut Self, n: <Self as >::NodeId) -> Option<& mut ()>`
  - `fn edge_weight_mut(self: & mut Self, e: EdgeIndex<Ix>) -> Option<& mut E>` - Accesses the weight of edge `e`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize` - Returns the number of nodes in the list
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DataMap**
  - `fn node_weight(self: &Self, n: <Self as >::NodeId) -> Option<&()>`
  - `fn edge_weight(self: &Self, e: EdgeIndex<Ix>) -> Option<&E>` - Accesses the weight of edge `e`
- **Visitable**
  - `fn visit_map(self: &Self) -> FixedBitSet`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::NodeId`



## petgraph::adj::Neighbors

*Struct*

An iterator over the indices of the neighbors of a node.

**Generic Parameters:**
- 'a
- E
- Ix

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, accum: B, f: F) -> B`
  - `fn rfind<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::adj::NodeIndex

*Type Alias*: `Ix`

Adjacency list node index type, a plain integer.



## petgraph::adj::NodeIndices

*Struct*

An iterator over all node indices in the graph.

**Generic Parameters:**
- Ix

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn rfold<B, F>(self: Self, accum: B, f: F) -> B`
  - `fn rfind<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::adj::OutgoingEdgeIndices

*Struct*

An Iterator over the indices of the outgoing edges from a node.

It does not borrow the graph during iteration.

**Generic Parameters:**
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::adj::OutgoingEdgeReferences

*Struct*

Iterator over the [`EdgeReference`] of the outgoing edges from a node.

**Generic Parameters:**
- 'a
- E
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::adj::UnweightedList

*Type Alias*: `List<(), Ix>`

A very simple adjacency list with no node or label weights.



