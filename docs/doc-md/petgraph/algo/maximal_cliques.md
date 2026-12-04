**petgraph > algo > maximal_cliques**

# Module: algo::maximal_cliques

## Contents

**Functions**

- [`maximal_cliques`](#maximal_cliques) - Find all maximal cliques in an undirected graph using [Bron–Kerbosch algorithm][1]

---

## petgraph::algo::maximal_cliques::maximal_cliques

*Function*

Find all maximal cliques in an undirected graph using [Bron–Kerbosch algorithm][1]
with pivoting. Also works on symmetric directed graphs, see the note below.

A clique is a set of nodes such that every node connects to
every other. A maximal clique is a clique that cannot be extended
by including one more adjacent vertex. A graph may have multiple
maximal cliques.

This method may also be called on directed graphs, but one needs to ensure that
if an edge (u, v) exists, then (v, u) also exists.

# Arguments
* `g`: The graph to find maximal cliques in.

# Returns
* `Vec<HashSet>`: A vector of [`struct@hashbrown::HashSet`] making up the maximal cliques in the graph.

# Complexity
* Time complexity: **O(3^(|V|/3))**
* Auxiliary space: **O(|V|² + |V|k)**.

where **|V|** is the number of nodes and k is the number of maximal cliques in the graph
(possibly up to *3^(|V|/3)** many).

[1]: https://en.wikipedia.org/wiki/Bron%E2%80%93Kerbosch_algorithm

# Example

```
use petgraph::algo::maximal_cliques;
use petgraph::graph::UnGraph;

let mut g = UnGraph::<i32, ()>::from_edges([(0, 1), (0, 2), (1, 2), (2, 3)]);
g.add_node(4);
// The example graph:
//
// 0 --- 2 -- 3
//  \   /
//   \ /
//    1       4
//
// maximal cliques: {4}, {2, 3}, {0, 1, 2}
// Output the result
let cliques = maximal_cliques(&g);
println!("{:?}", cliques);
// [
//   {NodeIndex(4)},
//   {NodeIndex(0), NodeIndex(1), NodeIndex(2)},
//   {NodeIndex(2), NodeIndex(3)}
// ]
```

```rust
fn maximal_cliques<G>(g: G) -> alloc::vec::Vec<hashbrown::HashSet<<G as >::NodeId>>
```



