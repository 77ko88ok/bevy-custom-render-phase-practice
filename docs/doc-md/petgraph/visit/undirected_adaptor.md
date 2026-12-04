**petgraph > visit > undirected_adaptor**

# Module: visit::undirected_adaptor

## Contents

**Structs**

- [`MaybeReversedEdgeReference`](#maybereversededgereference) - An edge reference which may reverse the edge orientation.
- [`MaybeReversedEdgeReferences`](#maybereversededgereferences) - An edges iterator which may reverse the edge orientation.
- [`MaybeReversedEdges`](#maybereversededges) - An edges iterator which may reverse the edge orientation.
- [`UndirectedAdaptor`](#undirectedadaptor) - An edge direction removing graph adaptor.

---

## petgraph::visit::undirected_adaptor::MaybeReversedEdgeReference

*Struct*

An edge reference which may reverse the edge orientation.

**Generic Parameters:**
- R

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



## petgraph::visit::undirected_adaptor::MaybeReversedEdgeReferences

*Struct*

An edges iterator which may reverse the edge orientation.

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



## petgraph::visit::undirected_adaptor::MaybeReversedEdges

*Struct*

An edges iterator which may reverse the edge orientation.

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



## petgraph::visit::undirected_adaptor::UndirectedAdaptor

*Struct*

An edge direction removing graph adaptor.

**Generic Parameters:**
- G

**Tuple Struct**: `(G)`

**Traits:** GraphBase, Data, Copy, NodeCompactIndexable, GraphRef

**Trait Implementations:**

- **GraphProp**
  - `fn is_directed(self: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntoEdgeReferences**
  - `fn edge_references(self: Self) -> <Self as >::EdgeReferences`
- **IntoNodeReferences**
  - `fn node_references(self: Self) -> <Self as >::NodeReferences`
- **IntoEdges**
  - `fn edges(self: Self, a: <Self as >::NodeId) -> <Self as >::Edges`
- **IntoNodeIdentifiers**
  - `fn node_identifiers(self: Self) -> <Self as >::NodeIdentifiers`
- **IntoNeighbors**
  - `fn neighbors(self: Self, n: <G as >::NodeId) -> <Self as >::Neighbors`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, a: <Self as >::NodeId) -> usize`
  - `fn from_index(self: &Self, i: usize) -> <Self as >::NodeId`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Visitable**
  - `fn visit_map(self: &Self) -> <Self as >::Map`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`



