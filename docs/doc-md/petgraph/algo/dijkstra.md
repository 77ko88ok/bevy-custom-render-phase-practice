**petgraph > algo > dijkstra**

# Module: algo::dijkstra

## Contents

**Structs**

- [`AlgoResult`](#algoresult) - Return value of [`with_dynamic_goal`].

**Functions**

- [`bidirectional_dijkstra`](#bidirectional_dijkstra) - Bidirectional Dijkstra's shortest path algorithm.
- [`dijkstra`](#dijkstra) - Dijkstra's shortest path algorithm.
- [`with_dynamic_goal`](#with_dynamic_goal) - Dijkstra's shortest path algorithm with a dynamic goal.

---

## petgraph::algo::dijkstra::AlgoResult

*Struct*

Return value of [`with_dynamic_goal`].

**Generic Parameters:**
- N
- K

**Fields:**
- `scores: hashbrown::hash_map::HashMap<N, K>` - A [`struct@hashbrown::HashMap`] that maps `NodeId` to path cost.
- `goal_node: Option<N>` - The goal node that terminated the search, if any was found.



## petgraph::algo::dijkstra::bidirectional_dijkstra

*Function*

Bidirectional Dijkstra's shortest path algorithm.

Compute the length of the shortest path from `start` to `target`.

Bidirectional Dijkstra has the same time complexity as standard [`Dijkstra`][dijkstra]. However, because it
searches simultaneously from both the start and goal nodes, meeting in the middle, it often
explores roughly half the nodes that regular [`Dijkstra`][dijkstra] would explore. This is especially the case
when the path is long relative to the graph size or when working with sparse graphs.

However, regular [`Dijkstra`][dijkstra] may be preferable when you need the shortest paths from the start node
to multiple goals or when the start and goal are relatively close to each other.

The function `edge_cost` should return the cost for a particular edge, which is used
to compute path costs. Edge costs must be non-negative.

# Arguments
* `graph`: weighted graph.
* `start`: the start node.
* `goal`: the goal node.
* `edge_cost`: closure that returns the cost of a particular edge.

# Returns
* `Some(K)` - the total cost from start to finish, if one was found.
* `None` - if such a path was not found.

# Complexity
* Time complexity: **O((|V|+|E|)log(|V|))**.
* Auxiliary space: **O(|V|+|E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

# Example
```rust
use petgraph::Graph;
use petgraph::algo::bidirectional_dijkstra;
use petgraph::prelude::*;
use hashbrown::HashMap;

let mut graph: Graph<(), (), Directed> = Graph::new();
let a = graph.add_node(());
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
    (b, e),
    (f, g),
    (g, h),
    (h, e),
]);
// a ----> b ----> e ----> f
// ^       |       ^       |
// |       v       |       v
// d <---- c       h <---- g

let result = bidirectional_dijkstra(&graph, a, g, |_| 1);
assert_eq!(result, Some(4));
```

```rust
fn bidirectional_dijkstra<G, F, K>(graph: G, start: <G as >::NodeId, goal: <G as >::NodeId, edge_cost: F) -> Option<K>
```



## petgraph::algo::dijkstra::dijkstra

*Function*

Dijkstra's shortest path algorithm.

Compute the length of the shortest path from `start` to every reachable
node.

The function `edge_cost` should return the cost for a particular edge, which is used
to compute path costs. Edge costs must be non-negative.

If `goal` is not `None`, then the algorithm terminates once the `goal` node's
cost is calculated.

# Arguments
* `graph`: weighted graph.
* `start`: the start node.
* `goal`: optional *goal* node.
* `edge_cost`: closure that returns cost of a particular edge.

# Returns
* `HashMap`: [`struct@hashbrown::HashMap`] that maps `NodeId` to path cost.

# Complexity
* Time complexity: **O((|V|+|E|)log(|V|))**.
* Auxiliary space: **O(|V|+|E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

# Example
```rust
use petgraph::Graph;
use petgraph::algo::dijkstra;
use petgraph::prelude::*;
use hashbrown::HashMap;

let mut graph: Graph<(), (), Directed> = Graph::new();
let a = graph.add_node(()); // node with no weight
let b = graph.add_node(());
let c = graph.add_node(());
let d = graph.add_node(());
let e = graph.add_node(());
let f = graph.add_node(());
let g = graph.add_node(());
let h = graph.add_node(());
// z will be in another connected component
let z = graph.add_node(());

graph.extend_with_edges(&[
    (a, b),
    (b, c),
    (c, d),
    (d, a),
    (e, f),
    (b, e),
    (f, g),
    (g, h),
    (h, e),
]);
// a ----> b ----> e ----> f
// ^       |       ^       |
// |       v       |       v
// d <---- c       h <---- g

let expected_res: HashMap<NodeIndex, usize> = [
    (a, 3),
    (b, 0),
    (c, 1),
    (d, 2),
    (e, 1),
    (f, 2),
    (g, 3),
    (h, 4),
].iter().cloned().collect();
let res = dijkstra(&graph, b, None, |_| 1);
assert_eq!(res, expected_res);
// z is not inside res because there is not path from b to z.
```

```rust
fn dijkstra<G, F, K>(graph: G, start: <G as >::NodeId, goal: Option<<G as >::NodeId>, edge_cost: F) -> hashbrown::hash_map::HashMap<<G as >::NodeId, K>
```



## petgraph::algo::dijkstra::with_dynamic_goal

*Function*

Dijkstra's shortest path algorithm with a dynamic goal.

This algorithm is identical to [`dijkstra`],
but allows matching multiple goal nodes, whichever is reached first.
A node is considered a goal if `goal_fn` returns `true` for it.

See the [`dijkstra`] function for more details.

# Example
```rust
use petgraph::Graph;
use petgraph::algo::dijkstra;
use petgraph::prelude::*;
use hashbrown::HashMap;

let mut graph: Graph<(), (), Directed> = Graph::new();
let a = graph.add_node(()); // node with no weight
let b = graph.add_node(());
let c = graph.add_node(());
let d = graph.add_node(());
let e = graph.add_node(());
let f = graph.add_node(());
let g = graph.add_node(());
let h = graph.add_node(());
// z will be in another connected component
let z = graph.add_node(());

graph.extend_with_edges(&[
    (a, b),
    (b, c),
    (c, d),
    (d, a),
    (e, f),
    (b, e),
    (f, g),
    (g, h),
    (h, e),
]);
// a ----> b ----> e ----> f
// ^       |       ^       |
// |       v       |       v
// d <---- c       h <---- g

let expected_res: HashMap<NodeIndex, usize> = [
    (b, 0),
    (c, 1),
    (d, 2),
    (e, 1),
    (f, 2),
].iter().cloned().collect();
let res = dijkstra::with_dynamic_goal(&graph, b, |&node| node == d || node == f, |_| 1);
assert_eq!(res.scores, expected_res);
assert!(res.goal_node == Some(d) || res.goal_node == Some(f));
```

```rust
fn with_dynamic_goal<G, GoalFn, CostFn, K>(graph: G, start: <G as >::NodeId, goal_fn: GoalFn, edge_cost: CostFn) -> AlgoResult<<G as >::NodeId, K>
```



