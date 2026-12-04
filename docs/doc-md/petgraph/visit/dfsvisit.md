**petgraph > visit > dfsvisit**

# Module: visit::dfsvisit

## Contents

**Structs**

- [`Time`](#time) - Strictly monotonically increasing event time for a depth first search.

**Enums**

- [`Control`](#control) - Control flow for `depth_first_search` callbacks.
- [`DfsEvent`](#dfsevent) - A depth first search (DFS) visitor event.

**Functions**

- [`depth_first_search`](#depth_first_search) - A recursive depth first search.

**Traits**

- [`ControlFlow`](#controlflow) - Control flow for callbacks.

---

## petgraph::visit::dfsvisit::Control

*Enum*

Control flow for `depth_first_search` callbacks.

**Generic Parameters:**
- B

**Variants:**
- `Continue` - Continue the DFS traversal as normal.
- `Prune` - Prune the current node from the DFS traversal. No more edges from this
- `Break(B)` - Stop the DFS traversal and return the provided value.

**Methods:**

- `fn breaking() -> Control<()>`
- `fn break_value(self: Self) -> Option<B>` - Get the value in `Control::Break(_)`, if present.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **ControlFlow**
  - `fn continuing() -> Self`
  - `fn should_break(self: &Self) -> bool`
  - `fn should_prune(self: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::visit::dfsvisit::ControlFlow

*Trait*

Control flow for callbacks.

The empty return value `()` is equivalent to continue.

**Methods:**

- `continuing`
- `should_break`
- `should_prune`



## petgraph::visit::dfsvisit::DfsEvent

*Enum*

A depth first search (DFS) visitor event.

**Generic Parameters:**
- N

**Variants:**
- `Discover(N, Time)`
- `TreeEdge(N, N)` - An edge of the tree formed by the traversal.
- `BackEdge(N, N)` - An edge to an already visited node.
- `CrossForwardEdge(N, N)` - A cross or forward edge.
- `Finish(N, Time)` - All edges from a node have been reported.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::visit::dfsvisit::Time

*Struct*

Strictly monotonically increasing event time for a depth first search.

**Tuple Struct**: `(usize)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## petgraph::visit::dfsvisit::depth_first_search

*Function*

A recursive depth first search.

Starting points are the nodes in the iterator `starts` (specify just one
start node *x* by using `Some(x)`).

The traversal emits discovery and finish events for each reachable node,
and edge classification of each reachable edge. `visitor` is called for each
event, see [`DfsEvent`][de] for possible values.

The return value should implement the trait `ControlFlow`, and can be used to change
the control flow of the search.

`Control` Implements `ControlFlow` such that `Control::Continue` resumes the search.
`Control::Break` will stop the visit early, returning the contained value.
`Control::Prune` will stop traversing any additional edges from the current
node and proceed immediately to the `Finish` event.

There are implementations of `ControlFlow` for `()`, and `Result<C, E>` where
`C: ControlFlow`. The implementation for `()` will continue until finished.
For `Result`, upon encountering an `E` it will break, otherwise acting the same as `C`.

**Panics** if you attempt to prune a node from its `Finish` event.

[de]: enum.DfsEvent.html

# Example returning `Control`.

Find a path from node 0 to 5, and exit the visit as soon as we reach
the goal node.

```
use petgraph::prelude::*;
use petgraph::graph::node_index as n;
use petgraph::visit::depth_first_search;
use petgraph::visit::{DfsEvent, Control};

let gr: Graph<(), ()> = Graph::from_edges(&[
    (0, 1), (0, 2), (0, 3),
    (1, 3),
    (2, 3), (2, 4),
    (4, 0), (4, 5),
]);

// record each predecessor, mapping node → node
let mut predecessor = vec![NodeIndex::end(); gr.node_count()];
let start = n(0);
let goal = n(5);
depth_first_search(&gr, Some(start), |event| {
    if let DfsEvent::TreeEdge(u, v) = event {
        predecessor[v.index()] = u;
        if v == goal {
            return Control::Break(v);
        }
    }
    Control::Continue
});

let mut next = goal;
let mut path = vec![next];
while next != start {
    let pred = predecessor[next.index()];
    path.push(pred);
    next = pred;
}
path.reverse();
assert_eq!(&path, &[n(0), n(2), n(4), n(5)]);
```

# Example returning a `Result`.
```
use petgraph::graph::node_index as n;
use petgraph::prelude::*;
use petgraph::visit::depth_first_search;
use petgraph::visit::{DfsEvent, Time};

let gr: Graph<(), ()> = Graph::from_edges(&[(0, 1), (1, 2), (1, 1), (2, 1)]);
let start = n(0);
let mut back_edges = 0;
let mut discover_time = 0;
// Stop the search, the first time a BackEdge is encountered.
let result = depth_first_search(&gr, Some(start), |event| {
    match event {
        // In the cases where Ok(()) is returned,
        // Result falls back to the implementation of Control on the value ().
        // In the case of (), this is to always return Control::Continue.
        // continuing the search.
        DfsEvent::Discover(_, Time(t)) => {
            discover_time = t;
            Ok(())
        }
        DfsEvent::BackEdge(_, _) => {
            back_edges += 1;
            // the implementation of ControlFlow for Result,
            // treats this Err value as Continue::Break
            Err(event)
        }
        _ => Ok(()),
    }
});

// Even though the graph has more than one cycle,
// The number of back_edges visited by the search should always be 1.
assert_eq!(back_edges, 1);
println!("discover time:{:?}", discover_time);
println!("number of backedges encountered: {}", back_edges);
println!("back edge: {:?}", result);
```

```rust
fn depth_first_search<G, I, F, C>(graph: G, starts: I, visitor: F) -> C
```



