**petgraph > csr**

# Module: csr

## Contents

**Structs**

- [`Csr`](#csr) - Compressed Sparse Row ([`CSR`]) is a sparse adjacency matrix graph.
- [`EdgeReference`](#edgereference)
- [`EdgeReferences`](#edgereferences)
- [`Edges`](#edges)
- [`EdgesNotSorted`](#edgesnotsorted) - Csr creation error: edges were not in sorted order.
- [`Neighbors`](#neighbors)
- [`NodeIdentifiers`](#nodeidentifiers)
- [`NodeReferences`](#nodereferences) - Iterator over all nodes of a graph.

**Enums**

- [`CsrError`](#csrerror) - The error type for fallible operations with `Csr`.

**Type Aliases**

- [`EdgeIndex`](#edgeindex) - Csr edge index type, a plain integer.
- [`NodeIndex`](#nodeindex) - Csr node index type, a plain integer.

---

## petgraph::csr::Csr

*Struct*

Compressed Sparse Row ([`CSR`]) is a sparse adjacency matrix graph.

`CSR` is parameterized over:

- Associated data `N` for nodes and `E` for edges, called *weights*.
  The associated data can be of arbitrary type.
- Edge type `Ty` that determines whether the graph edges are directed or undirected.
- Index type `Ix`, which determines the maximum size of the graph.


Using **O(|V| + |E|)** space where V is the set of nodes and E is the set of edges.

Self loops are allowed, no parallel edges.

Fast iteration of the outgoing edges of a node.

[`CSR`]: https://en.wikipedia.org/wiki/Sparse_matrix#Compressed_sparse_row_(CSR,_CRS_or_Yale_format)

**Generic Parameters:**
- N
- E
- Ty
- Ix

**Methods:**

- `fn from_sorted_edges<Edge>(edges: &[Edge]) -> Result<Self, EdgesNotSorted>` - Create a new `Csr` from a sorted sequence of edges
- `fn node_count(self: &Self) -> usize`
- `fn edge_count(self: &Self) -> usize`
- `fn is_directed(self: &Self) -> bool`
- `fn clear_edges(self: & mut Self)` - Remove all edges
- `fn add_node(self: & mut Self, weight: N) -> NodeIndex<Ix>` - Adds a new node with the given weight, returning the corresponding node index.
- `fn add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> bool` - Add an edge from `a` to `b` to the `Csr`, with its associated
- `fn try_add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Result<bool, CsrError>` - Try to add an edge from `a` to `b` to the `Csr`, with its associated
- `fn contains_edge(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool` - Computes in **O(log |V|)** time where V is the set of nodes.
- `fn out_degree(self: &Self, a: NodeIndex<Ix>) -> usize` - Computes in **O(1)** time.
- `fn neighbors_slice(self: &Self, a: NodeIndex<Ix>) -> &[NodeIndex<Ix>]` - Computes in **O(1)** time.
- `fn edges_slice(self: &Self, a: NodeIndex<Ix>) -> &[E]` - Computes in **O(1)** time.
- `fn edges(self: &Self, a: NodeIndex<Ix>) -> Edges<E, Ty, Ix>` - Return an iterator of all edges of `a`.
- `fn new() -> Self` - Create an empty `Csr`.
- `fn with_nodes(n: usize) -> Self` - Create a new `Csr` with `n` nodes. `N` must implement [`Default`] for the weight of each node.

**Traits:** GraphBase, NodeCompactIndexable, Data, GraphProp

**Trait Implementations:**

- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Index**
  - `fn index(self: &Self, ix: NodeIndex<Ix>) -> &N`
- **IndexMut**
  - `fn index_mut(self: & mut Self, ix: NodeIndex<Ix>) -> & mut N`
- **FromGraph6**
  - `fn from_graph6_string(graph6_string: String) -> Self`
- **ToGraph6**
  - `fn graph6_string(self: &Self) -> String`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Visitable**
  - `fn visit_map(self: &Self) -> FixedBitSet`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, ix: usize) -> <Self as >::NodeId`
- **Default**
  - `fn default() -> Self`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize`



## petgraph::csr::CsrError

*Enum*

The error type for fallible operations with `Csr`.

**Variants:**
- `IndicesOutBounds(usize, usize)` - Both vertex indexes go outside the graph.

**Traits:** Copy, Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::csr::EdgeIndex

*Type Alias*: `usize`

Csr edge index type, a plain integer.



## petgraph::csr::EdgeReference

*Struct*

**Generic Parameters:**
- 'a
- E
- Ty
- Ix

**Methods:**

- `fn weight(self: &Self) -> &'a E` - Access the edge’s weight.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **EdgeRef**
  - `fn source(self: &Self) -> <Self as >::NodeId`
  - `fn target(self: &Self) -> <Self as >::NodeId`
  - `fn weight(self: &Self) -> &E`
  - `fn id(self: &Self) -> <Self as >::EdgeId`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::csr::EdgeReferences

*Struct*

**Generic Parameters:**
- 'a
- E
- Ty
- Ix

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::csr::Edges

*Struct*

**Generic Parameters:**
- 'a
- E
- Ty
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::csr::EdgesNotSorted

*Struct*

Csr creation error: edges were not in sorted order.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::csr::Neighbors

*Struct*

**Generic Parameters:**
- 'a
- Ix

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::csr::NodeIdentifiers

*Struct*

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



## petgraph::csr::NodeIndex

*Type Alias*: `Ix`

Csr node index type, a plain integer.



## petgraph::csr::NodeReferences

*Struct*

Iterator over all nodes of a graph.

**Generic Parameters:**
- 'a
- N
- Ix

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



