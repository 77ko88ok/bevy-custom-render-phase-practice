**petgraph > algo > scc > kosaraju_scc**

# Module: algo::scc::kosaraju_scc

## Contents

**Functions**

- [`kosaraju_scc`](#kosaraju_scc) - Compute the *strongly connected components* using [Kosaraju's algorithm][1].
- [`scc`](#scc) - Renamed to `kosaraju_scc`.

---

## petgraph::algo::scc::kosaraju_scc::kosaraju_scc

*Function*

Compute the *strongly connected components* using [Kosaraju's algorithm][1].

This implementation is iterative and does two passes over the nodes.

# Arguments
* `g`: a directed or undirected graph.

# Returns
Return a vector where each element is a strongly connected component (scc).
The order of node ids within each scc is arbitrary, but the order of
the sccs is their postorder (reverse topological sort).

For an undirected graph, the sccs are simply the connected components.

# Complexity
* Time complexity: **O(|V| + |E|)**.
* Auxiliary space: **O(|V|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

# Examples

```rust
use petgraph::Graph;
use petgraph::algo::kosaraju_scc;
use petgraph::prelude::*;

let mut graph: Graph<i32, (), Directed> = Graph::new();
let a = graph.add_node(1);
let b = graph.add_node(2);
let c = graph.add_node(3);
let d = graph.add_node(4);
let e = graph.add_node(5);
let f = graph.add_node(6);

graph.extend_with_edges(&[
    (a, b), (b, c), (c, a),  // First SCC: a -> b -> c -> a
    (d, e), (e, f), (f, d),  // Second SCC: d -> e -> f -> d
    (c, d),                  // Connection between SCCs
]);

// Graph structure:
// a ---> b       e ---> f
// ↑     ↓       ↑      |
// └---- c --->  d <----┘

let sccs = kosaraju_scc(&graph);
assert_eq!(sccs.len(), 2); // Two strongly connected components

// Each SCC contains 3 nodes
assert_eq!(sccs[0].len(), 3);
assert_eq!(sccs[1].len(), 3);
```

For a simple directed acyclic graph (DAG):

```rust
use petgraph::Graph;
use petgraph::algo::kosaraju_scc;
use petgraph::prelude::*;

let mut dag: Graph<&str, (), Directed> = Graph::new();
let a = dag.add_node("A");
let b = dag.add_node("B");
let c = dag.add_node("C");

dag.extend_with_edges(&[(a, b), (b, c)]);
// A -> B -> C

let sccs = kosaraju_scc(&dag);
assert_eq!(sccs.len(), 3); // Each node is its own SCC

// Each SCC contains exactly one node
for scc in &sccs {
    assert_eq!(scc.len(), 1);
}
```

[1]: https://en.wikipedia.org/wiki/Kosaraju%27s_algorithm

```rust
fn kosaraju_scc<G>(g: G) -> alloc::vec::Vec<alloc::vec::Vec<<G as >::NodeId>>
```



## petgraph::algo::scc::kosaraju_scc::scc

*Function*

Renamed to `kosaraju_scc`.

```rust
fn scc<G>(g: G) -> alloc::vec::Vec<alloc::vec::Vec<<G as >::NodeId>>
```



