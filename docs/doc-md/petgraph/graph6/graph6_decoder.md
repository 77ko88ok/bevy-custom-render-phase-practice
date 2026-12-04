**petgraph > graph6 > graph6_decoder**

# Module: graph6::graph6_decoder

## Contents

**Functions**

- [`from_graph6_representation`](#from_graph6_representation) - Converts a graph6 format string into data can be used to construct an undirected graph.

**Traits**

- [`FromGraph6`](#fromgraph6) - A graph that can be converted from graph6 format string.

---

## petgraph::graph6::graph6_decoder::FromGraph6

*Trait*

A graph that can be converted from graph6 format string.

**Methods:**

- `from_graph6_string`



## petgraph::graph6::graph6_decoder::from_graph6_representation

*Function*

Converts a graph6 format string into data can be used to construct an undirected graph.
Returns a tuple containing the graph order and its edges.

```rust
fn from_graph6_representation<Ix>(graph6_representation: alloc::String) -> (usize, alloc::vec::Vec<(Ix, Ix)>)
```



