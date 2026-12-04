**petgraph > algo > min_spanning_tree**

# Module: algo::min_spanning_tree

## Contents

**Structs**

- [`MinSpanningTree`](#minspanningtree) - An iterator producing a minimum spanning forest of a graph.
- [`MinSpanningTreePrim`](#minspanningtreeprim) - An iterator producing a minimum spanning tree of a graph.

**Functions**

- [`min_spanning_tree`](#min_spanning_tree) - Compute a *minimum spanning tree* of a graph.
- [`min_spanning_tree_prim`](#min_spanning_tree_prim) - Compute a *minimum spanning tree* of a graph using Prim's algorithm.

---

## petgraph::algo::min_spanning_tree::MinSpanningTree

*Struct*

An iterator producing a minimum spanning forest of a graph.
It will first iterate all Node elements from original graph,
then iterate Edge elements from computed minimum spanning forest.

**Generic Parameters:**
- G

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::algo::min_spanning_tree::MinSpanningTreePrim

*Struct*

An iterator producing a minimum spanning tree of a graph.
It will first iterate all Node elements from original graph,
then iterate Edge elements from computed minimum spanning tree.

**Generic Parameters:**
- G

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::algo::min_spanning_tree::min_spanning_tree

*Function*

Compute a *minimum spanning tree* of a graph.

The input graph is treated as if undirected.

Using Kruskal's algorithm with runtime **O(|E| log |E|)**. We actually
return a minimum spanning forest, i.e. a minimum spanning tree for each connected
component of the graph.

The resulting graph has all the vertices of the input graph (with identical node indices),
and **|V| - c** edges, where **c** is the number of connected components in `g`.

See also: [`min_spanning_tree_prim`][1] for an implementation using Prim's algorithm.

# Arguments
* `g`: an undirected graph.

# Returns
* [`MinSpanningTree`]: an iterator producing a minimum spanning forest of a graph.
  Use `from_elements` to create a graph from the resulting iterator.

# Complexity
* Time complexity: **O(|E| log |E|)**.
* Auxiliary space: **O(|V| + |E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

[1]: fn.min_spanning_tree_prim.html

# Example
```rust
use petgraph::Graph;
use petgraph::algo::min_spanning_tree;
use petgraph::data::FromElements;
use petgraph::graph::UnGraph;

let mut g = Graph::new_undirected();
let a = g.add_node(());
let b = g.add_node(());
let c = g.add_node(());
let d = g.add_node(());
let e = g.add_node(());
let f = g.add_node(());
g.extend_with_edges(&[
    (0, 1, 2.0),
    (0, 3, 4.0),
    (1, 2, 1.0),
    (1, 5, 7.0),
    (2, 4, 5.0),
    (4, 5, 1.0),
    (3, 4, 1.0),
]);

// The graph looks like this:
//     2       1
// a ----- b ----- c
// | 4     | 7     |
// d       f       | 5
// | 1     | 1     |
// \------ e ------/

let mst = UnGraph::<_, _>::from_elements(min_spanning_tree(&g));
assert_eq!(g.node_count(), mst.node_count());
assert_eq!(mst.node_count() - 1, mst.edge_count());

// The resulting minimum spanning tree looks like this:
//     2       1
// a ----- b ----- c
// | 4             
// d       f       
// | 1     | 1       
// \------ e

let mut edge_weight_vec = mst.edge_weights().cloned().collect::<Vec<_>>();
edge_weight_vec.sort_by(|a, b| a.partial_cmp(b).unwrap());
assert_eq!(edge_weight_vec , vec![1.0, 1.0, 1.0, 2.0, 4.0]);
```

```rust
fn min_spanning_tree<G>(g: G) -> MinSpanningTree<G>
```



## petgraph::algo::min_spanning_tree::min_spanning_tree_prim

*Function*

Compute a *minimum spanning tree* of a graph using Prim's algorithm.

Graph is treated as if undirected. The computed minimum spanning tree can be wrong
if this is not true.

Graph is treated as if connected (has only 1 component). Otherwise, the resulting
graph will only contain edges for an arbitrary minimum spanning tree for a single component.

The resulting graph has all the vertices of the input graph (with identical node indices),
and **|V| - 1** edges if input graph is connected, and |W| edges if disconnected, where |W| < |V| - 1.

See also: [`min_spanning_tree`][1] for an implementation using Kruskal's algorithm and support for minimum spanning forest.

# Arguments
* `g`: an undirected graph.

# Returns
* [`MinSpanningTreePrim`]: an iterator producing a minimum spanning tree of a graph.
  Use `from_elements` to create a graph from the resulting iterator.

# Complexity
* Time complexity: **O(|E| log |V|)**.
* Auxiliary space: **O(|V| + |E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

[1]: fn.min_spanning_tree.html

# Example
```rust
use petgraph::Graph;
use petgraph::algo::min_spanning_tree_prim;
use petgraph::data::FromElements;
use petgraph::graph::UnGraph;

let mut g = Graph::new_undirected();
let a = g.add_node(());
let b = g.add_node(());
let c = g.add_node(());
let d = g.add_node(());
let e = g.add_node(());
let f = g.add_node(());
g.extend_with_edges(&[
    (0, 1, 2.0),
    (0, 3, 4.0),
    (1, 2, 1.0),
    (1, 5, 7.0),
    (2, 4, 5.0),
    (4, 5, 1.0),
    (3, 4, 1.0),
]);

// The graph looks like this:
//     2       1
// a ----- b ----- c
// | 4     | 7     |
// d       f       | 5
// | 1     | 1     |
// \------ e ------/

let mst = UnGraph::<_, _>::from_elements(min_spanning_tree_prim(&g));
assert_eq!(g.node_count(), mst.node_count());
assert_eq!(mst.node_count() - 1, mst.edge_count());

// The resulting minimum spanning tree looks like this:
//     2       1
// a ----- b ----- c
// | 4
// d       f
// | 1     | 1
// \------ e

let mut edge_weight_vec = mst.edge_weights().cloned().collect::<Vec<_>>();
edge_weight_vec.sort_by(|a, b| a.partial_cmp(b).unwrap());
assert_eq!(edge_weight_vec , vec![1.0, 1.0, 1.0, 2.0, 4.0]);
```

```rust
fn min_spanning_tree_prim<G>(g: G) -> MinSpanningTreePrim<G>
```



