**petgraph > algo > steiner_tree**

# Module: algo::steiner_tree

## Contents

**Functions**

- [`steiner_tree`](#steiner_tree) - [Steiner Tree][1] algorithm.

---

## petgraph::algo::steiner_tree::steiner_tree

*Function*

[Steiner Tree][1] algorithm.

Computes the Steiner tree of an undirected connected graph given a set of terminal nodes via
[Kou's algorithm][2]. Implementation details are the same as in the [NetworkX implementation][3].

## Arguments
* `graph`: The undirected graph in which to find the Steiner tree.
* `terminals`: A slice of node indices representing the terminals for which the Steiner tree is computed.

## Returns
A `StableGraph` containing the nodes and edges of the Steiner tree.

## Complexity
Time complexity: **O(|S| |V|²)**.
where **|V|** the number of vertices (i.e nodes) and **|S|** the number of provided terminals.

[1]: https://en.wikipedia.org/wiki/Steiner_tree_problem
[2]: https://doi.org/10.1007/BF00288961
[3]: https://networkx.org/documentation/stable/_modules/networkx/algorithms/approximation/steinertree.html#steiner_tree

# Example

```
use petgraph::Graph;
use petgraph::algo::steiner_tree::steiner_tree;
use petgraph::graph::UnGraph;
let mut graph = UnGraph::<(), i32>::default();
let a = graph.add_node(());
let b = graph.add_node(());
let c = graph.add_node(());
let d = graph.add_node(());
let e = graph.add_node(());
let f = graph.add_node(());
graph.extend_with_edges([
    (a, b, 7),
    (a, f, 6),
    (b, c, 1),
    (b, f, 5),
    (c, d, 1),
    (c, e, 3),
    (d, e, 1),
    (d, f, 4),
    (e, f, 10),
]);
let terminals = vec![a, c, e, f];
let tree = steiner_tree(&graph, &terminals);
assert_eq!(tree.edge_weights().sum::<i32>(), 12);
```

```rust
fn steiner_tree<N, E, Ix>(graph: &crate::graph::UnGraph<N, E, Ix>, terminals: &[crate::graph::NodeIndex<Ix>]) -> crate::stable_graph::StableGraph<N, E, crate::Undirected, Ix>
```



