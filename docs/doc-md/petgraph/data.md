**petgraph > data**

# Module: data

## Contents

**Structs**

- [`FilterElements`](#filterelements) - An iterator that filters graph elements.

**Enums**

- [`Element`](#element) - A graph element.

**Traits**

- [`Build`](#build) - A graph that can be extended with further nodes and edges
- [`Create`](#create) - A graph that can be created
- [`DataMap`](#datamap) - Access node and edge weights (associated data).
- [`DataMapMut`](#datamapmut) - Access node and edge weights mutably.
- [`ElementIterator`](#elementiterator) - Iterator adaptors for iterators of `Element`.
- [`FromElements`](#fromelements) - Create a graph from an iterator of elements.

---

## petgraph::data::Build

*Trait*

A graph that can be extended with further nodes and edges

**Methods:**

- `add_node`
- `add_edge`: Add a new edge. If parallel edges (duplicate) are not allowed and
- `update_edge`: Add or update the edge from `a` to `b`. Return the id of the affected



## petgraph::data::Create

*Trait*

A graph that can be created

**Methods:**

- `with_capacity`



## petgraph::data::DataMap

*Trait*

Access node and edge weights (associated data).

**Methods:**

- `node_weight`
- `edge_weight`



## petgraph::data::DataMapMut

*Trait*

Access node and edge weights mutably.

**Methods:**

- `node_weight_mut`
- `edge_weight_mut`



## petgraph::data::Element

*Enum*

A graph element.

A sequence of Elements, for example an iterator, is laid out as follows:
Nodes are implicitly given the index of their appearance in the sequence.
The edges’ source and target fields refer to these indices.

**Generic Parameters:**
- N
- E

**Variants:**
- `Node{ weight: N }` - A graph node.
- `Edge{ source: usize, target: usize, weight: E }` - A graph edge.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::data::ElementIterator

*Trait*

Iterator adaptors for iterators of `Element`.

**Methods:**

- `filter_elements`: Create an iterator adaptor that filters graph elements.



## petgraph::data::FilterElements

*Struct*

An iterator that filters graph elements.

See [`.filter_elements()`][1] for more information.

[1]: trait.ElementIterator.html#method.filter_elements

**Generic Parameters:**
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



## petgraph::data::FromElements

*Trait*

Create a graph from an iterator of elements.

**Methods:**

- `from_elements`



