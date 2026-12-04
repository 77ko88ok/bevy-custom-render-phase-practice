**petgraph > acyclic > order_map**

# Module: acyclic::order_map

## Contents

**Structs**

- [`TopologicalPosition`](#topologicalposition) - A position in the topological order of the graph.

---

## petgraph::acyclic::order_map::TopologicalPosition

*Struct*

A position in the topological order of the graph.

This defines a total order over the set of nodes in the graph.

Note that the positions of all nodes in a graph may not form a contiguous
interval.

**Tuple Struct**: `()`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



