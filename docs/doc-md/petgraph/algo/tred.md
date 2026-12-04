**petgraph > algo > tred**

# Module: algo::tred

## Contents

**Functions**

- [`dag_to_toposorted_adjacency_list`](#dag_to_toposorted_adjacency_list) - Creates a representation of the same graph respecting topological order for use in `tred::dag_transitive_reduction_closure`.
- [`dag_transitive_reduction_closure`](#dag_transitive_reduction_closure) - Computes the transitive reduction and closure of a DAG.

---

## petgraph::algo::tred::dag_to_toposorted_adjacency_list

*Function*

Creates a representation of the same graph respecting topological order for use in `tred::dag_transitive_reduction_closure`.

# Arguments
* `g`: a directed acyclic graph.
* `toposort`: a topological order on the node indices of `g` (for example obtained from [`toposort`](fn@crate::algo::toposort)).

# Returns
Returns a tuple of:
* [`UnweightedList`](type@crate::adj::UnweightedList) `res` graph.
* `Vec`: reciprocal of the topological sort `revmap`.

`res` is the same graph as `g` with the following differences:
* Node and edge weights are stripped,
* Node indices are replaced by the corresponding rank in `toposort`,
* Iterating on the neighbors of a node respects topological order.

`revmap` is handy to get back to map indices in `g` to indices in `res`.

# Complexity
* Time complexity: **O(|V| + |E|)**.
* Auxiliary space: **O(|V| + |E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

# Example

```rust
use petgraph::prelude::*;
use petgraph::graph::DefaultIx;
use petgraph::visit::IntoNeighbors;
use petgraph::algo::tred::dag_to_toposorted_adjacency_list;

let mut g = Graph::<&str, (), Directed, DefaultIx>::new();
let second = g.add_node("second child");
let top = g.add_node("top");
let first = g.add_node("first child");
g.extend_with_edges(&[(top, second), (top, first), (first, second)]);

let toposort = vec![top, first, second];

let (res, revmap) = dag_to_toposorted_adjacency_list(&g, &toposort);

// let's compute the children of top in topological order
let children: Vec<NodeIndex> = res
    .neighbors(revmap[top.index()])
    .map(|ix: NodeIndex| toposort[ix.index()])
    .collect();
assert_eq!(children, vec![first, second])
```

```rust
fn dag_to_toposorted_adjacency_list<G, Ix>(g: G, toposort: &[<G as >::NodeId]) -> (crate::adj::UnweightedList<Ix>, alloc::vec::Vec<Ix>)
```



## petgraph::algo::tred::dag_transitive_reduction_closure

*Function*

Computes the transitive reduction and closure of a DAG.

The algorithm implemented here comes from [On the calculation of
transitive reduction-closure of
orders](https://www.sciencedirect.com/science/article/pii/0012365X9390164O) by Habib, Morvan
and Rampon.

# Arguments
* `g`: an input graph in a very specific format: an adjacency
  list such that node indices are a toposort, and the neighbors of all nodes are stored in topological order.
  To get such a representation, use the function [`dag_to_toposorted_adjacency_list`].

# Returns
The output is the pair of the transitive reduction and the transitive closure.

# Complexity
* Time complexity: **O(|V| + \sum_{(x, y) \in Er} d(y))** where **d(y)**
  denotes the outgoing degree of **y** in the transitive closure of **G**
  and **Er** the edge set of the transitive reduction.
  This is still **O(|V|³)** in the worst case like the naive algorithm but
  should perform better for some classes of graphs.
* Auxiliary space: **O(|E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

```rust
fn dag_transitive_reduction_closure<E, Ix>(g: &crate::adj::List<E, Ix>) -> (crate::adj::UnweightedList<Ix>, crate::adj::UnweightedList<Ix>)
```



