**petgraph > algo > articulation_points**

# Module: algo::articulation_points

## Contents

**Functions**

- [`articulation_points`](#articulation_points) - Find articulation points in a graph using [Tarjan's algorithm](https://en.wikipedia.org/wiki/Tarjan%27s_strongly_connected_components_algorithm).

---

## petgraph::algo::articulation_points::articulation_points

*Function*

Find articulation points in a graph using [Tarjan's algorithm](https://en.wikipedia.org/wiki/Tarjan%27s_strongly_connected_components_algorithm).

Compute the articulation points of a graph (Nodes, which would increase the number of connected components in the graph.

# Arguments
* `graph`: A directed graph.

# Returns
* `HashSet`: [`struct@hashbrown::HashSet`] of the node ids which correspond to the articulation points of the graph.

# Complexity
- Time complexity: **O(|V| + |E|)**,
- Auxiliary space: **O(|V|)**,

where **|V|** is the number of nodes and **|E|** is the number of edges.


# Examples
```rust
use petgraph::{
    algo::articulation_points,
    graph::{NodeIndex, UnGraph},
    algo::articulation_points::articulation_points,
};

let mut gr = UnGraph::<&str, ()>::new_undirected();
let a = gr.add_node("A");
let b = gr.add_node("B");
let c = gr.add_node("C");

gr.add_edge(a, b, ());
gr.add_edge(b, c, ());

let articulation_points: Vec<&str> = articulation_points(&gr)
    .into_iter()
    .map(|node_idx| gr[node_idx])
    .collect();

// Articulation Points: ["B"]
println!("Articulation Points: {:?}", articulation_points);
```

```rust
fn articulation_points<G>(g: G) -> hashbrown::HashSet<<G as >::NodeId>
```



