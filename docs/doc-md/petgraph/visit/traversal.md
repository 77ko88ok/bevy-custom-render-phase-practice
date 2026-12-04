**petgraph > visit > traversal**

# Module: visit::traversal

## Contents

**Structs**

- [`Bfs`](#bfs) - A breadth first search (BFS) of a graph.
- [`Dfs`](#dfs) - Visit nodes of a graph in a depth-first-search (DFS) emitting nodes in
- [`DfsPostOrder`](#dfspostorder) - Visit nodes in a depth-first-search (DFS) emitting nodes in postorder
- [`Topo`](#topo) - A topological order traversal for a graph.
- [`WalkerIter`](#walkeriter) - A walker and its context wrapped into an iterator.

**Traits**

- [`Walker`](#walker) - A walker is a traversal state, but where part of the traversal

---

## petgraph::visit::traversal::Bfs

*Struct*

A breadth first search (BFS) of a graph.

The traversal starts at a given node and only traverses nodes reachable
from it.

`Bfs` is not recursive.

`Bfs` does not itself borrow the graph, and because of this you can run
a traversal over a graph while still retaining mutable access to it, if you
use it like the following example:

```
use petgraph::Graph;
use petgraph::visit::Bfs;

let mut graph = Graph::<_,()>::new();
let a = graph.add_node(0);

let mut bfs = Bfs::new(&graph, a);
while let Some(nx) = bfs.next(&graph) {
    // we can access `graph` mutably here still
    graph[nx] += 1;
}

assert_eq!(graph[a], 1);
```

**Note:** The algorithm may not behave correctly if nodes are removed
during iteration. It may not necessarily visit added nodes or edges.

**Generic Parameters:**
- N
- VM

**Fields:**
- `stack: alloc::collections::VecDeque<N>` - The queue of nodes to visit
- `discovered: VM` - The map of discovered nodes

**Methods:**

- `fn new<G>(graph: G, start: N) -> Self` - Create a new **Bfs**, using the graph's visitor map, and put **start**
- `fn next<G>(self: & mut Self, graph: G) -> Option<N>` - Return the next node in the bfs, or **None** if the traversal is done.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Walker**
  - `fn walk_next(self: & mut Self, context: G) -> Option<<Self as >::Item>`



## petgraph::visit::traversal::Dfs

*Struct*

Visit nodes of a graph in a depth-first-search (DFS) emitting nodes in
preorder (when they are first discovered).

The traversal starts at a given node and only traverses nodes reachable
from it.

`Dfs` is not recursive.

`Dfs` does not itself borrow the graph, and because of this you can run
a traversal over a graph while still retaining mutable access to it, if you
use it like the following example:

```
use petgraph::Graph;
use petgraph::visit::Dfs;

let mut graph = Graph::<_,()>::new();
let a = graph.add_node(0);

let mut dfs = Dfs::new(&graph, a);
while let Some(nx) = dfs.next(&graph) {
    // we can access `graph` mutably here still
    graph[nx] += 1;
}

assert_eq!(graph[a], 1);
```

**Note:** The algorithm may not behave correctly if nodes are removed
during iteration. It may not necessarily visit added nodes or edges.

**Generic Parameters:**
- N
- VM

**Fields:**
- `stack: alloc::vec::Vec<N>` - The stack of nodes to visit
- `discovered: VM` - The map of discovered nodes

**Methods:**

- `fn new<G>(graph: G, start: N) -> Self` - Create a new **Dfs**, using the graph's visitor map, and put **start**
- `fn from_parts(stack: Vec<N>, discovered: VM) -> Self` - Create a `Dfs` from a vector and a visit map
- `fn reset<G>(self: & mut Self, graph: G)` - Clear the visit state
- `fn empty<G>(graph: G) -> Self` - Create a new **Dfs** using the graph's visitor map, and no stack.
- `fn move_to(self: & mut Self, start: N)` - Keep the discovered map, but clear the visit stack and restart
- `fn next<G>(self: & mut Self, graph: G) -> Option<N>` - Return the next node in the dfs, or **None** if the traversal is done.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Walker**
  - `fn walk_next(self: & mut Self, context: G) -> Option<<Self as >::Item>`
- **Default**
  - `fn default() -> Self`



## petgraph::visit::traversal::DfsPostOrder

*Struct*

Visit nodes in a depth-first-search (DFS) emitting nodes in postorder
(each node after all its descendants have been emitted).

`DfsPostOrder` is not recursive.

The traversal starts at a given node and only traverses nodes reachable
from it.

**Generic Parameters:**
- N
- VM

**Fields:**
- `stack: alloc::vec::Vec<N>` - The stack of nodes to visit
- `discovered: VM` - The map of discovered nodes
- `finished: VM` - The map of finished nodes

**Methods:**

- `fn new<G>(graph: G, start: N) -> Self` - Create a new `DfsPostOrder` using the graph's visitor map, and put
- `fn empty<G>(graph: G) -> Self` - Create a new `DfsPostOrder` using the graph's visitor map, and no stack.
- `fn reset<G>(self: & mut Self, graph: G)` - Clear the visit state
- `fn move_to(self: & mut Self, start: N)` - Keep the discovered and finished map, but clear the visit stack and restart
- `fn next<G>(self: & mut Self, graph: G) -> Option<N>` - Return the next node in the traversal, or `None` if the traversal is done.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Walker**
  - `fn walk_next(self: & mut Self, context: G) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::visit::traversal::Topo

*Struct*

A topological order traversal for a graph.

**Note** that `Topo` only visits nodes that are not part of cycles,
i.e. nodes in a true DAG. Use other visitors like [`DfsPostOrder`] or
algorithms like [`kosaraju_scc`][crate::algo::kosaraju_scc()] to handle
graphs with possible cycles.

**Generic Parameters:**
- N
- VM

**Methods:**

- `fn new<G>(graph: G) -> Self` - Create a new `Topo`, using the graph's visitor map, and put all
- `fn with_initials<G, I>(graph: G, initials: I) -> Self` - Create a new `Topo` with initial nodes.
- `fn reset<G>(self: & mut Self, graph: G)` - Clear visited state, and put all initial nodes in the to visit list.
- `fn next<G>(self: & mut Self, g: G) -> Option<N>` - Return the next node in the current topological order traversal, or

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Walker**
  - `fn walk_next(self: & mut Self, context: G) -> Option<<Self as >::Item>`



## petgraph::visit::traversal::Walker

*Trait*

A walker is a traversal state, but where part of the traversal
information is supplied manually to each next call.

This for example allows graph traversals that don't hold a borrow of the
graph they are traversing.

**Methods:**

- `Item`
- `walk_next`: Advance to the next item
- `iter`: Create an iterator out of the walker and given `context`.



## petgraph::visit::traversal::WalkerIter

*Struct*

A walker and its context wrapped into an iterator.

**Generic Parameters:**
- W
- C

**Methods:**

- `fn context(self: &Self) -> C`
- `fn inner_ref(self: &Self) -> &W`
- `fn inner_mut(self: & mut Self) -> & mut W`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



