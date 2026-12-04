**petgraph > algo > maximum_flow > dinics**

# Module: algo::maximum_flow::dinics

## Contents

**Functions**

- [`dinics`](#dinics) - Compute the maximum flow from `source` to `destination` in a directed graph.

---

## petgraph::algo::maximum_flow::dinics::dinics

*Function*

Compute the maximum flow from `source` to `destination` in a directed graph.
Implements [Dinic's (or Dinitz's) algorithm][dinics], which builds successive
level graphs using breadth-first search and finds blocking flows within
them through depth-first searches.

For simplicity, the algorithm requires `N::EdgeWeight` to implement
only [PartialOrd] trait, and not [Ord], but will panic if it tries to
compare two elements that aren't comparable (i.e., given two edge weights `a`
and `b`, where neither `a >= b` nor `a < b`).

See also [`maximum_flow`][max flow mod] module for other maximum flow algorithms.

# Arguments
* `network` — A directed graph with positive edge weights, namely "flow capacities".
* `source` — The source node where flow originates.
* `destination` — The destination node where flow terminates.

# Returns
Returns a tuple of two values:
* `N::EdgeWeight`: computed maximum flow;
* `Vec<N::EdgeWeight>`: the flow of each edge. The vector is indexed by the graph's edge indices.

# Complexity
* Time complexity:
  * In general: **O(|V|²|E|)**
  * In networks with only unit capacities: **O(min{|V|²ᐟ³, |E|¹ᐟ²} |E|)**
* Auxiliary space: **O(|V| + |E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

[dinics]: https://en.wikipedia.org/wiki/Dinic%27s_algorithm
[max flow mod]: index.html

# Example
```rust
use petgraph::Graph;
use petgraph::algo::dinics;
// Example from CLRS book
let mut graph = Graph::<u8, u8>::new();
let source = graph.add_node(0);
let _ = graph.add_node(1);
let _ = graph.add_node(2);
let _ = graph.add_node(3);
let _ = graph.add_node(4);
let destination = graph.add_node(5);
graph.extend_with_edges(&[
   (0, 1, 16),
   (0, 2, 13),
   (1, 2, 10),
   (1, 3, 12),
   (2, 1, 4),
   (2, 4, 14),
   (3, 2, 9),
   (3, 5, 20),
   (4, 3, 7),
   (4, 5, 4),
]);
let (max_flow, _) = dinics(&graph, source, destination);
assert_eq!(23, max_flow);
```

```rust
fn dinics<G>(network: G, source: <G as >::NodeId, destination: <G as >::NodeId) -> (<G as >::EdgeWeight, alloc::vec::Vec<<G as >::EdgeWeight>)
```



