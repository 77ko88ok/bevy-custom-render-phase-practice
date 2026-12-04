**petgraph > graph6 > graph6_encoder**

# Module: graph6::graph6_encoder

## Contents

**Functions**

- [`get_graph6_representation`](#get_graph6_representation) - Converts a graph that implements GetAdjacencyMatrix and IntoNodeIdentifers

**Traits**

- [`ToGraph6`](#tograph6) - A graph that can be converted to graph6 format string.

---

## petgraph::graph6::graph6_encoder::ToGraph6

*Trait*

A graph that can be converted to graph6 format string.

**Methods:**

- `graph6_string`



## petgraph::graph6::graph6_encoder::get_graph6_representation

*Function*

Converts a graph that implements GetAdjacencyMatrix and IntoNodeIdentifers
into a graph6 format string.

```rust
fn get_graph6_representation<G>(graph: G) -> alloc::String
```



