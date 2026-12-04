**petgraph > algo > scc > tarjan_scc**

# Module: algo::scc::tarjan_scc

## Contents

**Structs**

- [`TarjanScc`](#tarjanscc) - A reusable state for computing the *strongly connected components* using [Tarjan's algorithm][1].

**Functions**

- [`tarjan_scc`](#tarjan_scc) - Compute the *strongly connected components* using [Tarjan's algorithm][1].

---

## petgraph::algo::scc::tarjan_scc::TarjanScc

*Struct*

A reusable state for computing the *strongly connected components* using [Tarjan's algorithm][1].

[1]: https://en.wikipedia.org/wiki/Tarjan%27s_strongly_connected_components_algorithm

**Generic Parameters:**
- N

**Methods:**

- `fn new() -> Self` - Creates a new `TarjanScc`
- `fn run<G, F>(self: & mut Self, g: G, f: F)` - Compute the *strongly connected components* using Algorithm 3 in
- `fn node_component_index<G>(self: &Self, g: G, v: N) -> usize` - Returns the index of the component in which v has been assigned. Allows for using self as a lookup table for an scc decomposition produced by self.run().

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## petgraph::algo::scc::tarjan_scc::tarjan_scc

*Function*

Compute the *strongly connected components* using [Tarjan's algorithm][1].

This implementation is recursive and does one pass over the nodes. It is based on
[A Space-Efficient Algorithm for Finding Strongly Connected Components][2] by David J. Pierce,
to provide a memory-efficient implementation of [Tarjan's algorithm][1].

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
use petgraph::algo::tarjan_scc;
use petgraph::prelude::*;

let mut graph: Graph<char, (), Directed> = Graph::new();
let a = graph.add_node('A');
let b = graph.add_node('B');
let c = graph.add_node('C');
let d = graph.add_node('D');
let e = graph.add_node('E');

graph.extend_with_edges(&[
    (a, b), (b, c), (c, a),  // SCC 1: A -> B -> C -> A
    (b, d), (d, e),          // D and E form individual SCCs
]);

// Graph structure:
// A --> B ---> D ---> E
// ↑    ↑
// └--- C

let sccs = tarjan_scc(&graph);
assert_eq!(sccs.len(), 3); // Three strongly connected components

// Find the sizes of each SCC
let mut scc_sizes: Vec<usize> = sccs.iter().map(|scc| scc.len()).collect();
scc_sizes.sort();
assert_eq!(scc_sizes, vec![1, 1, 3]); // Two single-node SCCs and one 3-node SCC
```

Using `TarjanScc` for reusable computation:

```rust
use petgraph::Graph;
use petgraph::algo::TarjanScc;
use petgraph::prelude::*;

let mut graph: Graph<u32, (), Directed> = Graph::new();
let n1 = graph.add_node(1);
let n2 = graph.add_node(2);
let n3 = graph.add_node(3);
let n4 = graph.add_node(4);

graph.extend_with_edges(&[
    (n1, n2), (n2, n3), (n3, n1),  // Cycle: 1 -> 2 -> 3 -> 1
    (n2, n4),                       // Branch to isolated node 4
]);

let mut tarjan = TarjanScc::new();
let mut sccs = Vec::new();

tarjan.run(&graph, |scc| {
    sccs.push(scc.to_vec());
});

assert_eq!(sccs.len(), 2); // Two SCCs: {1,2,3} and {4}
```

For an undirected graph (SCCs are just connected components):

```rust
use petgraph::Graph;
use petgraph::algo::tarjan_scc;
use petgraph::prelude::*;

let mut graph: Graph<i32, (), Undirected> = Graph::new_undirected();
let a = graph.add_node(1);
let b = graph.add_node(2);
let c = graph.add_node(3);
let d = graph.add_node(4);

graph.extend_with_edges(&[
    (a, b), // Component 1: {1, 2}
    (c, d), // Component 2: {3, 4}
]);

let sccs = tarjan_scc(&graph);
assert_eq!(sccs.len(), 2); // Two connected components

for scc in &sccs {
    assert_eq!(scc.len(), 2); // Each component has 2 nodes
}
```

[1]: https://en.wikipedia.org/wiki/Tarjan%27s_strongly_connected_components_algorithm
[2]: https://www.researchgate.net/publication/283024636_A_space-efficient_algorithm_for_finding_strongly_connected_components

```rust
fn tarjan_scc<G>(g: G) -> alloc::vec::Vec<alloc::vec::Vec<<G as >::NodeId>>
```



