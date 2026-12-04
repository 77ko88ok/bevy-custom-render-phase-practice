**petgraph > algo > matching**

# Module: algo::matching

## Contents

**Structs**

- [`MatchedEdges`](#matchededges)
- [`MatchedNodes`](#matchednodes)
- [`Matching`](#matching) - Computed

**Functions**

- [`greedy_matching`](#greedy_matching) - Compute a [*matching*](https://en.wikipedia.org/wiki/Matching_(graph_theory)) using a
- [`maximum_matching`](#maximum_matching) - Compute the [*maximum matching*](https://en.wikipedia.org/wiki/Matching_(graph_theory)) using

---

## petgraph::algo::matching::MatchedEdges

*Struct*

**Generic Parameters:**
- 'a
- G

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::algo::matching::MatchedNodes

*Struct*

**Generic Parameters:**
- 'a
- G

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::algo::matching::Matching

*Struct*

Computed
[*matching*](https://en.wikipedia.org/wiki/Matching_(graph_theory)#Definitions)
of the graph.

**Generic Parameters:**
- G

**Methods:**

- `fn is_perfect(self: &Self) -> bool` - Returns `true` if the matching is perfect.
- `fn mate(self: &Self, node: <G as >::NodeId) -> Option<<G as >::NodeId>` - Gets the matched counterpart of given node, if there is any.
- `fn edges(self: &Self) -> MatchedEdges<G>` - Iterates over all edges from the matching.
- `fn nodes(self: &Self) -> MatchedNodes<G>` - Iterates over all nodes from the matching.
- `fn contains_edge(self: &Self, a: <G as >::NodeId, b: <G as >::NodeId) -> bool` - Returns `true` if given edge is in the matching, or `false` otherwise.
- `fn contains_node(self: &Self, node: <G as >::NodeId) -> bool` - Returns `true` if given node is in the matching, or `false` otherwise.
- `fn len(self: &Self) -> usize` - Gets the number of matched **edges**.
- `fn is_empty(self: &Self) -> bool` - Returns `true` if the number of matched **edges** is 0.



## petgraph::algo::matching::greedy_matching

*Function*

Compute a [*matching*](https://en.wikipedia.org/wiki/Matching_(graph_theory)) using a
greedy heuristic.

The input graph is treated as if undirected. The underlying heuristic is
unspecified, but is guaranteed to be bounded by **O(|V| + |E|)**. No
guarantees about the output are given other than that it is a valid
matching.

If you require a maximum matching, use [`maximum_matching`][1] function
instead.

# Arguments
* `graph`: an undirected graph.

# Returns
* [`struct@Matching`] calculated using greedy heuristic.

# Complexity
* Time complexity: **O(|V| + |E|)**.
* Auxiliary space: **O(|V|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

[1]: fn.maximum_matching.html

```rust
fn greedy_matching<G>(graph: G) -> Matching<G>
```



## petgraph::algo::matching::maximum_matching

*Function*

Compute the [*maximum matching*](https://en.wikipedia.org/wiki/Matching_(graph_theory)) using
[Gabow's algorithm][1].

[1]: https://dl.acm.org/doi/10.1145/321941.321942

The input graph is treated as if undirected. The algorithm runs in
**O(|V|³)**. An algorithm with a better time complexity might be used in the
future.

**Panics** if `g.node_bound()` is `usize::MAX`.

# Arguments
* `graph`: an undirected graph.

# Returns
* [`struct@Matching`]: computed maximum matching.

# Complexity
* Time complexity: **O(|V|³)**.
* Auxiliary space: **O(|V| + |E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

# Examples

```
use petgraph::prelude::*;
use petgraph::algo::maximum_matching;

// The example graph:
//
//    +-- b ---- d ---- f
//   /    |      |
//  a     |      |
//   \    |      |
//    +-- c ---- e
//
// Maximum matching: { (a, b), (c, e), (d, f) }

let mut graph: UnGraph<(), ()> = UnGraph::new_undirected();
let a = graph.add_node(());
let b = graph.add_node(());
let c = graph.add_node(());
let d = graph.add_node(());
let e = graph.add_node(());
let f = graph.add_node(());
graph.extend_with_edges(&[(a, b), (a, c), (b, c), (b, d), (c, e), (d, e), (d, f)]);

let matching = maximum_matching(&graph);
assert!(matching.contains_edge(a, b));
assert!(matching.contains_edge(c, e));
assert_eq!(matching.mate(d), Some(f));
assert_eq!(matching.mate(f), Some(d));
```

```rust
fn maximum_matching<G>(graph: G) -> Matching<G>
```



