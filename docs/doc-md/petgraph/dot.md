**petgraph > dot**

# Module: dot

## Contents

**Structs**

- [`Dot`](#dot) - `Dot` implements output to graphviz .dot format for a graph.

**Enums**

- [`Config`](#config) - `Dot` configuration.
- [`RankDir`](#rankdir) - Direction of graph layout.

---

## petgraph::dot::Config

*Enum*

`Dot` configuration.

This enum does not have an exhaustive definition (will be expanded)

**Variants:**
- `NodeIndexLabel` - Use indices for node labels.
- `EdgeIndexLabel` - Use indices for edge labels.
- `EdgeNoLabel` - Do not generate `label` attributes for edges.
- `NodeNoLabel` - Do not generate `label` attributes for nodes.
- `GraphContentOnly` - Do not print the graph/digraph string.
- `RankDir(RankDir)` - Sets direction of graph layout.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## petgraph::dot::Dot

*Struct*

`Dot` implements output to graphviz .dot format for a graph.

Formatting and options are rather simple, this is mostly intended
for debugging. Exact output may change.

# Examples

```
use petgraph::Graph;
use petgraph::dot::{Dot, Config};

let mut graph = Graph::<_, ()>::new();
graph.add_node("A");
graph.add_node("B");
graph.add_node("C");
graph.add_node("D");
graph.extend_with_edges(&[
    (0, 1), (0, 2), (0, 3),
    (1, 2), (1, 3),
    (2, 3),
]);

println!("{:?}", Dot::with_config(&graph, &[Config::EdgeNoLabel]));

// In this case the output looks like this:
//
// digraph {
//     0 [label="\"A\""]
//     1 [label="\"B\""]
//     2 [label="\"C\""]
//     3 [label="\"D\""]
//     0 -> 1 [ ]
//     0 -> 2 [ ]
//     0 -> 3 [ ]
//     1 -> 2 [ ]
//     1 -> 3 [ ]
//     2 -> 3 [ ]
// }

// If you need multiple config options, just list them all in the slice.
```

**Generic Parameters:**
- 'a
- G

**Methods:**

- `fn graph_fmt<NF, EF>(self: &Self, f: & mut fmt::Formatter, node_fmt: NF, edge_fmt: EF) -> fmt::Result`
- `fn new(graph: G) -> Self` - Create a `Dot` formatting wrapper with default configuration.
- `fn with_config(graph: G, config: &'a [Config]) -> Self` - Create a `Dot` formatting wrapper with custom configuration.
- `fn with_attr_getters(graph: G, config: &'a [Config], get_edge_attributes: &'a dyn Fn, get_node_attributes: &'a dyn Fn) -> Self` - Create a `Dot` that uses the given functions to generate edge and node attributes.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## petgraph::dot::RankDir

*Enum*

Direction of graph layout.

<https://graphviz.org/docs/attrs/rankdir/>

**Variants:**
- `TB` - Top to bottom
- `BT` - Bottom to top
- `LR` - Left to right
- `RL` - Right to left

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



