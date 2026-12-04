**petgraph > visit > reversed**

# Module: visit::reversed

## Contents

**Structs**

- [`Reversed`](#reversed) - An edge-reversing graph adaptor.
- [`ReversedEdgeReference`](#reversededgereference) - A reversed edge reference
- [`ReversedEdgeReferences`](#reversededgereferences) - A reversed edge references iterator.
- [`ReversedEdges`](#reversededges) - A reversed edges iterator.

---

## petgraph::visit::reversed::Reversed

*Struct*

An edge-reversing graph adaptor.

All edges have the opposite direction with `Reversed`.

**Generic Parameters:**
- G

**Tuple Struct**: `(G)`

**Traits:** Copy, GraphRef, Data, NodeCompactIndexable, GraphBase, GraphProp

**Trait Implementations:**

- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::NodeId`
- **EdgeIndexable**
  - `fn edge_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::EdgeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::EdgeId`
- **Visitable**
  - `fn visit_map(self: &Self) -> <G as >::Map`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **IntoEdgeReferences**
  - `fn edge_references(self: Self) -> <Self as >::EdgeReferences`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **IntoEdges**
  - `fn edges(self: Self, a: <Self as >::NodeId) -> <Self as >::Edges`
- **IntoEdgesDirected**
  - `fn edges_directed(self: Self, a: <Self as >::NodeId, dir: Direction) -> <Self as >::Edges`
- **GetAdjacencyMatrix**
  - `fn adjacency_matrix(self: &Self) -> <Self as >::AdjMatrix`
  - `fn is_adjacent(self: &Self, matrix: &<Self as >::AdjMatrix, a: <Self as >::NodeId, b: <Self as >::NodeId) -> bool`
- **IntoNodeReferences**
  - `fn node_references(self: Self) -> <Self as >::NodeReferences`
- **DataMap**
  - `fn node_weight(self: &Self, id: <Self as >::NodeId) -> Option<&<Self as >::NodeWeight>`
  - `fn edge_weight(self: &Self, id: <Self as >::EdgeId) -> Option<&<Self as >::EdgeWeight>`
- **DataMapMut**
  - `fn node_weight_mut(self: & mut Self, id: <Self as >::NodeId) -> Option<& mut <Self as >::NodeWeight>`
  - `fn edge_weight_mut(self: & mut Self, id: <Self as >::EdgeId) -> Option<& mut <Self as >::EdgeWeight>`
- **IntoNeighbors**
  - `fn neighbors(self: Self, n: <G as >::NodeId) -> <G as >::NeighborsDirected`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize`
- **IntoNeighborsDirected**
  - `fn neighbors_directed(self: Self, n: <G as >::NodeId, d: Direction) -> <G as >::NeighborsDirected`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntoNodeIdentifiers**
  - `fn node_identifiers(self: Self) -> <Self as >::NodeIdentifiers`



## petgraph::visit::reversed::ReversedEdgeReference

*Struct*

A reversed edge reference

**Generic Parameters:**
- R

**Tuple Struct**: `()`

**Methods:**

- `fn as_unreversed(self: &Self) -> &R` - Return the original, unreversed edge reference.
- `fn into_unreversed(self: Self) -> R` - Consume `self` and return the original, unreversed edge reference.

**Traits:** Copy

**Trait Implementations:**

- **EdgeRef**
  - `fn source(self: &Self) -> <Self as >::NodeId`
  - `fn target(self: &Self) -> <Self as >::NodeId`
  - `fn weight(self: &Self) -> &<Self as >::Weight`
  - `fn id(self: &Self) -> <Self as >::EdgeId`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::visit::reversed::ReversedEdgeReferences

*Struct*

A reversed edge references iterator.

**Generic Parameters:**
- I

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::visit::reversed::ReversedEdges

*Struct*

A reversed edges iterator.

**Generic Parameters:**
- I

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



