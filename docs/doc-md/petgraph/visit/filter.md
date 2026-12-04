**petgraph > visit > filter**

# Module: visit::filter

## Contents

**Structs**

- [`EdgeFiltered`](#edgefiltered) - An edge-filtering graph adaptor.
- [`EdgeFilteredEdges`](#edgefilterededges) - A filtered edges iterator.
- [`EdgeFilteredNeighbors`](#edgefilteredneighbors) - A filtered neighbors iterator.
- [`EdgeFilteredNeighborsDirected`](#edgefilteredneighborsdirected) - A filtered neighbors-directed iterator.
- [`NodeFiltered`](#nodefiltered) - A node-filtering graph adaptor.
- [`NodeFilteredEdgeReferences`](#nodefilterededgereferences) - A filtered edges iterator.
- [`NodeFilteredEdges`](#nodefilterededges) - A filtered edges iterator.
- [`NodeFilteredNeighbors`](#nodefilteredneighbors) - A filtered neighbors iterator.
- [`NodeFilteredNodes`](#nodefilterednodes) - A filtered node references iterator.

**Traits**

- [`FilterEdge`](#filteredge) - A graph filter for edges
- [`FilterNode`](#filternode) - A graph filter for nodes.

---

## petgraph::visit::filter::EdgeFiltered

*Struct*

An edge-filtering graph adaptor.

The adaptor may filter out edges. The filter implements the trait
`FilterEdge`. Closures of type `Fn(G::EdgeRef) -> bool` already
implement this trait.

The filter may use edge source, target, id, and weight to select whether to
include the edge or not.

**Generic Parameters:**
- G
- F

**Tuple Struct**: `(G, F)`

**Methods:**

- `fn from_fn(graph: G, filter: F) -> Self` - Create an `EdgeFiltered` adaptor from the closure `filter`.

**Traits:** GraphBase, Data, Copy, GraphProp, NodeCompactIndexable

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **EdgeIndexable**
  - `fn edge_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::EdgeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::EdgeId`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::NodeId`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Visitable**
  - `fn visit_map(self: &Self) -> <Self as >::Map`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`



## petgraph::visit::filter::EdgeFilteredEdges

*Struct*

A filtered edges iterator.

**Generic Parameters:**
- 'a
- G
- I
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::visit::filter::EdgeFilteredNeighbors

*Struct*

A filtered neighbors iterator.

**Generic Parameters:**
- 'a
- G
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::visit::filter::EdgeFilteredNeighborsDirected

*Struct*

A filtered neighbors-directed iterator.

**Generic Parameters:**
- 'a
- G
- F

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::visit::filter::FilterEdge

*Trait*

A graph filter for edges

**Methods:**

- `include_edge`: Return true to have the edge be part of the graph



## petgraph::visit::filter::FilterNode

*Trait*

A graph filter for nodes.

**Methods:**

- `include_node`: Return true to have the node be part of the graph



## petgraph::visit::filter::NodeFiltered

*Struct*

A node-filtering graph adaptor.

**Generic Parameters:**
- G
- F

**Tuple Struct**: `(G, F)`

**Methods:**

- `fn from_fn(graph: G, filter: F) -> Self` - Create an `NodeFiltered` adaptor from the closure `filter`.

**Traits:** GraphBase, Copy, GraphProp, Data

**Trait Implementations:**

- **DataMap**
  - `fn node_weight(self: &Self, id: <Self as >::NodeId) -> Option<&<Self as >::NodeWeight>`
  - `fn edge_weight(self: &Self, id: <Self as >::EdgeId) -> Option<&<Self as >::EdgeWeight>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Visitable**
  - `fn visit_map(self: &Self) -> <Self as >::Map`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::NodeId`
- **EdgeIndexable**
  - `fn edge_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::EdgeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::EdgeId`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::visit::filter::NodeFilteredEdgeReferences

*Struct*

A filtered edges iterator.

**Generic Parameters:**
- 'a
- G
- I
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::visit::filter::NodeFilteredEdges

*Struct*

A filtered edges iterator.

**Generic Parameters:**
- 'a
- G
- I
- F

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::visit::filter::NodeFilteredNeighbors

*Struct*

A filtered neighbors iterator.

**Generic Parameters:**
- 'a
- I
- F

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::visit::filter::NodeFilteredNodes

*Struct*

A filtered node references iterator.

**Generic Parameters:**
- 'a
- I
- F

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



