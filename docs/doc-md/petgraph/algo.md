**petgraph > algo**

# Module: algo

## Contents

**Modules**

- [`articulation_points`](#articulation_points)
- [`astar`](#astar)
- [`bellman_ford`](#bellman_ford) - Bellman-Ford algorithms.
- [`bridges`](#bridges)
- [`coloring`](#coloring)
- [`dijkstra`](#dijkstra)
- [`dominators`](#dominators) - Compute dominators of a control-flow graph.
- [`feedback_arc_set`](#feedback_arc_set)
- [`floyd_warshall`](#floyd_warshall)
- [`ford_fulkerson`](#ford_fulkerson)
- [`isomorphism`](#isomorphism)
- [`johnson`](#johnson) - Johnson's algorithm implementation.
- [`k_shortest_path`](#k_shortest_path)
- [`matching`](#matching)
- [`maximal_cliques`](#maximal_cliques)
- [`maximum_flow`](#maximum_flow) - Collection of algorithms for the [Maximum Flow Problem][max_flow].
- [`min_spanning_tree`](#min_spanning_tree) - Minimum Spanning Tree algorithms.
- [`page_rank`](#page_rank)
- [`scc`](#scc)
- [`simple_paths`](#simple_paths)
- [`spfa`](#spfa) - Shortest Path Faster Algorithm.
- [`steiner_tree`](#steiner_tree)
- [`tred`](#tred) - Compute the transitive reduction and closure of a directed acyclic graph

**Structs**

- [`Cycle`](#cycle) - An algorithm error: a cycle was found in the graph.
- [`DfsSpace`](#dfsspace) - Workspace for a graph traversal.
- [`NegativeCycle`](#negativecycle) - An algorithm error: a cycle of negative weights was found in the graph.

**Functions**

- [`condensation`](#condensation) - [Graph] Condense every strongly connected component into a single node and return the result.
- [`connected_components`](#connected_components) - Return the number of connected components of the graph.
- [`has_path_connecting`](#has_path_connecting) - Check if there exists a path starting at `from` and reaching `to`.
- [`is_bipartite_undirected`](#is_bipartite_undirected) - Return `true` if the graph\* is bipartite.
- [`is_cyclic_directed`](#is_cyclic_directed) - Return `true` if the input directed graph contains a cycle.
- [`is_cyclic_undirected`](#is_cyclic_undirected) - Return `true` if the input graph contains a cycle.
- [`toposort`](#toposort) - Perform a topological sort of a directed graph.

**Traits**

- [`BoundedMeasure`](#boundedmeasure)
- [`FloatMeasure`](#floatmeasure) - A floating-point measure.
- [`Measure`](#measure) - Associated data that can be used for measures (such as length).
- [`PositiveMeasure`](#positivemeasure) - Some measure of positive numbers, assuming positive
- [`UnitMeasure`](#unitmeasure) - A floating-point measure that can be computed from `usize`

---

## petgraph::algo::BoundedMeasure

*Trait*

**Methods:**

- `min`
- `max`
- `overflowing_add`
- `from_f32`
- `from_f64`



## petgraph::algo::Cycle

*Struct*

An algorithm error: a cycle was found in the graph.

**Generic Parameters:**
- N

**Tuple Struct**: `()`

**Methods:**

- `fn node_id(self: &Self) -> N` - Return a node id that participates in the cycle

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::algo::DfsSpace

*Struct*

Workspace for a graph traversal.

**Generic Parameters:**
- N
- VM

**Methods:**

- `fn new<G>(g: G) -> Self`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



## petgraph::algo::FloatMeasure

*Trait*

A floating-point measure.

**Methods:**

- `zero`
- `infinite`
- `from_f32`
- `from_f64`



## petgraph::algo::Measure

*Trait*

Associated data that can be used for measures (such as length).



## petgraph::algo::NegativeCycle

*Struct*

An algorithm error: a cycle of negative weights was found in the graph.

**Tuple Struct**: `(())`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::algo::PositiveMeasure

*Trait*

Some measure of positive numbers, assuming positive
float-pointing numbers

**Methods:**

- `zero`
- `max`



## petgraph::algo::UnitMeasure

*Trait*

A floating-point measure that can be computed from `usize`
and with a default measure of proximity.  

**Methods:**

- `zero`
- `one`
- `from_usize`
- `default_tol`
- `from_f32`
- `from_f64`



## Module: articulation_points



## Module: astar



## Module: bellman_ford

Bellman-Ford algorithms.



## Module: bridges



## Module: coloring



## petgraph::algo::condensation

*Function*

[Graph] Condense every strongly connected component into a single node and return the result.

# Arguments
* `g`: an input [`Graph`].
* `make_acyclic`: if `true`, self-loops and multi edges are ignored, guaranteeing that
  the output is acyclic.

# Returns
Returns a `Graph` with nodes `Vec<N>` representing strongly connected components.

# Complexity
* Time complexity: **O(|V| + |E|)**.
* Auxiliary space: **O(|V| + |E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

# Examples
```rust
use petgraph::Graph;
use petgraph::algo::condensation;
use petgraph::prelude::*;

let mut graph : Graph<(),(),Directed> = Graph::new();
let a = graph.add_node(()); // node with no weight
let b = graph.add_node(());
let c = graph.add_node(());
let d = graph.add_node(());
let e = graph.add_node(());
let f = graph.add_node(());
let g = graph.add_node(());
let h = graph.add_node(());

graph.extend_with_edges(&[
    (a, b),
    (b, c),
    (c, d),
    (d, a),
    (b, e),
    (e, f),
    (f, g),
    (g, h),
    (h, e)
]);

// a ----> b ----> e ----> f
// ^       |       ^       |
// |       v       |       v
// d <---- c       h <---- g

let condensed_graph = condensation(graph,false);
let A = NodeIndex::new(0);
let B = NodeIndex::new(1);
assert_eq!(condensed_graph.node_count(), 2);
assert_eq!(condensed_graph.edge_count(), 9);
assert_eq!(condensed_graph.neighbors(A).collect::<Vec<_>>(), vec![A, A, A, A]);
assert_eq!(condensed_graph.neighbors(B).collect::<Vec<_>>(), vec![A, B, B, B, B]);
```
If `make_acyclic` is true, self-loops and multi edges are ignored:

```rust
# use petgraph::Graph;
# use petgraph::algo::condensation;
# use petgraph::prelude::*;
#
# let mut graph : Graph<(),(),Directed> = Graph::new();
# let a = graph.add_node(()); // node with no weight
# let b = graph.add_node(());
# let c = graph.add_node(());
# let d = graph.add_node(());
# let e = graph.add_node(());
# let f = graph.add_node(());
# let g = graph.add_node(());
# let h = graph.add_node(());
#
# graph.extend_with_edges(&[
#    (a, b),
#    (b, c),
#    (c, d),
#    (d, a),
#    (b, e),
#    (e, f),
#    (f, g),
#    (g, h),
#    (h, e)
# ]);
let acyclic_condensed_graph = condensation(graph, true);
let A = NodeIndex::new(0);
let B = NodeIndex::new(1);
assert_eq!(acyclic_condensed_graph.node_count(), 2);
assert_eq!(acyclic_condensed_graph.edge_count(), 1);
assert_eq!(acyclic_condensed_graph.neighbors(B).collect::<Vec<_>>(), vec![A]);
```

```rust
fn condensation<N, E, Ty, Ix>(g: Graph<N, E, Ty, Ix>, make_acyclic: bool) -> Graph<alloc::vec::Vec<N>, E, Ty, Ix>
```



## petgraph::algo::connected_components

*Function*

Return the number of connected components of the graph.

For a directed graph, this is the *weakly* connected components.

# Arguments
* `g`: an input graph.

# Returns
* `usize`: the number of connected components if `g` is undirected
  or number of *weakly* connected components if `g` is directed.

# Complexity
* Time complexity: amortized **O(|E| + |V|log|V|)**.
* Auxiliary space: **O(|V|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

# Example
```rust
use petgraph::Graph;
use petgraph::algo::connected_components;
use petgraph::prelude::*;

let mut graph : Graph<(),(),Directed>= Graph::new();
let a = graph.add_node(()); // node with no weight
let b = graph.add_node(());
let c = graph.add_node(());
let d = graph.add_node(());
let e = graph.add_node(());
let f = graph.add_node(());
let g = graph.add_node(());
let h = graph.add_node(());

graph.extend_with_edges(&[
    (a, b),
    (b, c),
    (c, d),
    (d, a),
    (e, f),
    (f, g),
    (g, h),
    (h, e)
]);
// a ----> b       e ----> f
// ^       |       ^       |
// |       v       |       v
// d <---- c       h <---- g

assert_eq!(connected_components(&graph),2);
graph.add_edge(b,e,());
assert_eq!(connected_components(&graph),1);
```

```rust
fn connected_components<G>(g: G) -> usize
```



## Module: dijkstra



## Module: dominators

Compute dominators of a control-flow graph.

# The Dominance Relation

In a directed graph with a root node **R**, a node **A** is said to *dominate* a
node **B** iff every path from **R** to **B** contains **A**.

The node **A** is said to *strictly dominate* the node **B** iff **A** dominates
**B** and **A ≠ B**.

The node **A** is said to be the *immediate dominator* of a node **B** iff it
strictly dominates **B** and there does not exist any node **C** where **A**
dominates **C** and **C** dominates **B**.



## Module: feedback_arc_set



## Module: floyd_warshall



## Module: ford_fulkerson



## petgraph::algo::has_path_connecting

*Function*

Check if there exists a path starting at `from` and reaching `to`.

If `from` and `to` are equal, this function returns true.

# Arguments:
* `g`: an input graph.
* `from`: the first node of a desired path.
* `to`: the last node of a desired path.
* `space`: optional [`DfsSpace`]. If `space` is not `None`,
  it is used instead of creating a new workspace for graph traversal.

# Returns
* `true`: if there exists a path starting at `from` and reaching
  `to` or `from` and `to` are equal.
* `false`: otherwise.

# Complexity
* Time complexity: **O(|V| + |E|)**.
* Auxiliary space: **O(|V|)** or **O(1)** if `space` was provided.

where **|V|** is the number of nodes and **|E|** is the number of edges.

```rust
fn has_path_connecting<G>(g: G, from: <G as >::NodeId, to: <G as >::NodeId, space: Option<& mut DfsSpace<<G as >::NodeId, <G as >::Map>>) -> bool
```



## petgraph::algo::is_bipartite_undirected

*Function*

Return `true` if the graph\* is bipartite.

A graph is bipartite if its nodes can be divided into
two disjoint and indepedent sets U and V such that every edge connects U to one in V.

This algorithm implements 2-coloring algorithm based on the BFS algorithm.
Always treats the input graph as if undirected.

\* The algorithm checks only the subgraph that is reachable from the `start`.

# Arguments
* `g`: an input graph.
* `start`: some node of the graph.

# Returns
* `true`: if the subgraph accessible from the start node is bipartite.
* `false`: if such a subgraph is not bipartite.

# Complexity
* Time complexity: **O(|V| + |E|)**.
* Auxiliary space: **O(|V|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

```rust
fn is_bipartite_undirected<G, N, VM>(g: G, start: N) -> bool
```



## petgraph::algo::is_cyclic_directed

*Function*

Return `true` if the input directed graph contains a cycle.

This implementation is recursive; use [`toposort`] if an alternative is needed.

# Arguments:
`g`: a directed graph.

# Returns
`true`: if the input graph contains a cycle.
`false`: otherwise.

# Complexity
* Time complexity: **O(|V| + |E|)**.
* Auxiliary space: **O(|V|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

```rust
fn is_cyclic_directed<G>(g: G) -> bool
```



## petgraph::algo::is_cyclic_undirected

*Function*

Return `true` if the input graph contains a cycle.

Always treats the input graph as if undirected.

# Arguments:
`g`: an input graph that always treated as undirected.

# Returns
`true`: if the input graph contains a cycle.
`false`: otherwise.

# Complexity
* Time complexity: amortized **O(|E|)**.
* Auxiliary space: **O(|V|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

```rust
fn is_cyclic_undirected<G>(g: G) -> bool
```



## Module: isomorphism



## Module: johnson

Johnson's algorithm implementation.



## Module: k_shortest_path



## Module: matching



## Module: maximal_cliques



## Module: maximum_flow

Collection of algorithms for the [Maximum Flow Problem][max_flow].

Both algorithms solve the maximum flow problem and compute the same
maximum flow value, although they may differ in how much flow is
assigned to each edge in the resulting flow.

[dinics] and [ford_fulkerson] have different time complexities, and
their performance can vary significantly depending on the input graph.
In general, [dinics] is faster, especially on dense graphs, graphs with
unit capacities, and bipartite graphs.
[ford_fulkerson] may be a better choice when working with small or
sparse graphs.

For more information about each algorithm and their detailed time
complexity, check their respective documentation.

[max_flow]: https://en.wikipedia.org/wiki/Maximum_flow_problem



## Module: min_spanning_tree

Minimum Spanning Tree algorithms.



## Module: page_rank



## Module: scc



## Module: simple_paths



## Module: spfa

Shortest Path Faster Algorithm.



## Module: steiner_tree



## petgraph::algo::toposort

*Function*

Perform a topological sort of a directed graph.

`toposort` returns `Err` on graphs with cycles.
To handle graphs with cycles, use the one of scc algorithms or
[`DfsPostOrder`](struct@crate::visit::DfsPostOrder)
  instead of this function.

The implementation is iterative.

# Arguments
* `g`: an acyclic directed graph.
* `space`: optional [`DfsSpace`]. If `space` is not `None`,
  it is used instead of creating a new workspace for graph traversal.

# Returns
* `Ok`: a vector of nodes in topological order: each node is ordered before its successors
  (if the graph was acyclic).
* `Err`: [`Cycle`] if the graph was not acyclic. Self loops are also cycles this case.

# Complexity
* Time complexity: **O(|V| + |E|)**.
* Auxiliary space: **O(|V|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

```rust
fn toposort<G>(g: G, space: Option<& mut DfsSpace<<G as >::NodeId, <G as >::Map>>) -> Result<alloc::vec::Vec<<G as >::NodeId>, Cycle<<G as >::NodeId>>
```



## Module: tred

Compute the transitive reduction and closure of a directed acyclic graph

## Transitive reduction and closure
The *transitive closure* of a graph **G = (V, E)** is the graph **Gc = (V, Ec)**
such that **(i, j)** belongs to **Ec** if and only if there is a path connecting
**i** to **j** in **G**. The *transitive reduction* of **G** is the graph **Gr
= (V, Er)** such that **Er** is minimal wrt. inclusion in **E** and the transitive
closure of **Gr** is the same as that of **G**.
The transitive reduction is well-defined for acyclic graphs only.



