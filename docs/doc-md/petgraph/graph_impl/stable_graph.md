**petgraph > graph_impl > stable_graph**

# Module: graph_impl::stable_graph

## Contents

**Structs**

- [`EdgeIndices`](#edgeindices) - Iterator over the edge indices of a graph.
- [`EdgeReference`](#edgereference) - Reference to a `StableGraph` edge.
- [`EdgeReferences`](#edgereferences) - Iterator over all edges of a graph.
- [`Edges`](#edges) - Iterator over the edges of from or to a node
- [`EdgesConnecting`](#edgesconnecting) - Iterator over the multiple directed edges connecting a source node to a target node
- [`Externals`](#externals) - An iterator over either the nodes without edges to them or from them.
- [`Neighbors`](#neighbors) - Iterator over the neighbors of a node.
- [`NodeIndices`](#nodeindices) - Iterator over the node indices of a graph.
- [`NodeReferences`](#nodereferences) - Iterator over all nodes of a graph.
- [`StableGraph`](#stablegraph) - `StableGraph<N, E, Ty, Ix>` is a graph datastructure using an adjacency
- [`StableGraphEdge`](#stablegraphedge)
- [`StableGraphNode`](#stablegraphnode)
- [`WalkNeighbors`](#walkneighbors) - A “walker” object that can be used to step through the edge list of a node.

**Type Aliases**

- [`StableDiGraph`](#stabledigraph) - A `StableGraph` with directed edges.
- [`StableUnGraph`](#stableungraph) - A `StableGraph` with undirected edges.

---

## petgraph::graph_impl::stable_graph::EdgeIndices

*Struct*

Iterator over the edge indices of a graph.

Note: `EdgeIndices` borrows a graph.

**Generic Parameters:**
- 'a
- E
- Ix

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



## petgraph::graph_impl::stable_graph::EdgeReference

*Struct*

Reference to a `StableGraph` edge.

**Generic Parameters:**
- 'a
- E
- Ix

**Methods:**

- `fn weight(self: &Self) -> &'a E` - Access the edge’s weight.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **EdgeRef**
  - `fn source(self: &Self) -> <Self as >::NodeId`
  - `fn target(self: &Self) -> <Self as >::NodeId`
  - `fn weight(self: &Self) -> &E`
  - `fn id(self: &Self) -> <Self as >::EdgeId`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Self) -> bool`



## petgraph::graph_impl::stable_graph::EdgeReferences

*Struct*

Iterator over all edges of a graph.

**Generic Parameters:**
- 'a
- E
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::graph_impl::stable_graph::Edges

*Struct*

Iterator over the edges of from or to a node

**Generic Parameters:**
- 'a
- E
- Ty
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::graph_impl::stable_graph::EdgesConnecting

*Struct*

Iterator over the multiple directed edges connecting a source node to a target node

**Generic Parameters:**
- 'a
- E
- Ty
- Ix

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<EdgeReference<'a, E, Ix>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::graph_impl::stable_graph::Externals

*Struct*

An iterator over either the nodes without edges to them or from them.

**Generic Parameters:**
- 'a
- N
- Ty
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<NodeIndex<Ix>>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graph_impl::stable_graph::Neighbors

*Struct*

Iterator over the neighbors of a node.

Iterator element type is `NodeIndex`.

**Generic Parameters:**
- 'a
- E
- Ix

**Methods:**

- `fn detach(self: &Self) -> WalkNeighbors<Ix>` - Return a “walker” object that can be used to step through the

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<NodeIndex<Ix>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## petgraph::graph_impl::stable_graph::NodeIndices

*Struct*

Iterator over the node indices of a graph.

**Generic Parameters:**
- 'a
- N
- Ix

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::graph_impl::stable_graph::NodeReferences

*Struct*

Iterator over all nodes of a graph.

**Generic Parameters:**
- 'a
- N
- Ix

**Trait Implementations:**

- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graph_impl::stable_graph::StableDiGraph

*Type Alias*: `StableGraph<N, E, crate::Directed, Ix>`

A `StableGraph` with directed edges.

For example, an edge from *1* to *2* is distinct from an edge from *2* to
*1*.



## petgraph::graph_impl::stable_graph::StableGraph

*Struct*

`StableGraph<N, E, Ty, Ix>` is a graph datastructure using an adjacency
list representation.

The graph **does not invalidate** any unrelated node or edge indices when
items are removed.

`StableGraph` is parameterized over:

- Associated data `N` for nodes and `E` for edges, also called *weights*.
  The associated data can be of arbitrary type.
- Edge type `Ty` that determines whether the graph edges are directed or undirected.
- Index type `Ix`, which determines the maximum size of the graph.

The graph uses **O(|V| + |E|)** space where V is the set of nodes and E is the
set of edges, and allows fast node and edge insert and efficient graph search.

It implements **O(e')** edge lookup and edge and node removals, where **e'**
is some local measure of edge count.

- Nodes and edges are each numbered in an interval from *0* to some number
  *m*, but *not all* indices in the range are valid, since gaps are formed
  by deletions.

- You can select graph index integer type after the size of the graph. A smaller
  size may have better performance.

- Using indices allows mutation while traversing the graph, see `Dfs`.

- The `StableGraph` is a regular rust collection and is `Send` and `Sync`
  (as long as associated data `N` and `E` are).

- Indices don't allow as much compile time checking as references.

Depends on crate feature `stable_graph` (default). *Stable Graph is still
missing a few methods compared to Graph. You can contribute to help it
achieve parity.*

**Generic Parameters:**
- N
- E
- Ty
- Ix

**Methods:**

- `fn capacity(self: &Self) -> (usize, usize)` - Return the current node and edge capacity of the graph.
- `fn reverse(self: & mut Self)` - Reverse the direction of all edges
- `fn clear(self: & mut Self)` - Remove all nodes and edges
- `fn clear_edges(self: & mut Self)` - Remove all edges
- `fn node_count(self: &Self) -> usize` - Return the number of nodes (also called vertices) in the graph.
- `fn edge_count(self: &Self) -> usize` - Return the number of edges in the graph.
- `fn reserve_nodes(self: & mut Self, additional: usize)` - Reserves capacity for at least additional more nodes to be inserted in
- `fn reserve_edges(self: & mut Self, additional: usize)` - Reserves capacity for at least additional more edges to be inserted in
- `fn reserve_exact_nodes(self: & mut Self, additional: usize)` - Reserves the minimum capacity for exactly additional more nodes to be
- `fn reserve_exact_edges(self: & mut Self, additional: usize)` - Reserves the minimum capacity for exactly additional more edges to be
- `fn shrink_to_fit_nodes(self: & mut Self)` - Shrinks the capacity of the underlying nodes collection as much as possible.
- `fn shrink_to_fit_edges(self: & mut Self)` - Shrinks the capacity of the underlying edges collection as much as possible.
- `fn shrink_to_fit(self: & mut Self)` - Shrinks the capacity of the graph as much as possible.
- `fn is_directed(self: &Self) -> bool` - Whether the graph has directed edges or not.
- `fn add_node(self: & mut Self, weight: N) -> NodeIndex<Ix>` - Add a node (also called vertex) with associated data `weight` to the graph.
- `fn try_add_node(self: & mut Self, weight: N) -> Result<NodeIndex<Ix>, GraphError>` - Add a node (also called vertex) with associated data `weight` to the graph.
- `fn remove_node(self: & mut Self, a: NodeIndex<Ix>) -> Option<N>` - Remove `a` from the graph if it exists, and return its weight.
- `fn contains_node(self: &Self, a: NodeIndex<Ix>) -> bool`
- `fn add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> EdgeIndex<Ix>` - Add an edge from `a` to `b` to the graph, with its associated
- `fn try_add_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Result<EdgeIndex<Ix>, GraphError>` - Try to add an edge from `a` to `b` to the graph, with its associated
- `fn update_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> EdgeIndex<Ix>` - Add or update an edge from `a` to `b`.
- `fn try_update_edge(self: & mut Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>, weight: E) -> Result<EdgeIndex<Ix>, GraphError>` - Try to add or update an edge from `a` to `b`.
- `fn remove_edge(self: & mut Self, e: EdgeIndex<Ix>) -> Option<E>` - Remove an edge and return its edge weight, or `None` if it didn't exist.
- `fn node_weight(self: &Self, a: NodeIndex<Ix>) -> Option<&N>` - Access the weight for node `a`.
- `fn node_weight_mut(self: & mut Self, a: NodeIndex<Ix>) -> Option<& mut N>` - Access the weight for node `a`, mutably.
- `fn node_weights(self: &Self) -> impl Trait` - Return an iterator yielding immutable access to all node weights.
- `fn node_weights_mut(self: & mut Self) -> impl Trait` - Return an iterator yielding mutable access to all node weights.
- `fn node_indices(self: &Self) -> NodeIndices<N, Ix>` - Return an iterator over the node indices of the graph
- `fn edge_weight(self: &Self, e: EdgeIndex<Ix>) -> Option<&E>` - Access the weight for edge `e`.
- `fn edge_weight_mut(self: & mut Self, e: EdgeIndex<Ix>) -> Option<& mut E>` - Access the weight for edge `e`, mutably
- `fn edge_weights(self: &Self) -> impl Trait` - Return an iterator yielding immutable access to all edge weights.
- `fn edge_weights_mut(self: & mut Self) -> impl Trait` - Return an iterator yielding mutable access to all edge weights.
- `fn edge_endpoints(self: &Self, e: EdgeIndex<Ix>) -> Option<(NodeIndex<Ix>, NodeIndex<Ix>)>` - Access the source and target nodes for `e`.
- `fn edge_indices(self: &Self) -> EdgeIndices<E, Ix>` - Return an iterator over the edge indices of the graph.
- `fn edges_connecting(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> EdgesConnecting<E, Ty, Ix>` - Return an iterator over all the edges connecting `a` and `b`.
- `fn contains_edge(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool` - Lookup if there is an edge from `a` to `b`.
- `fn find_edge(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> Option<EdgeIndex<Ix>>` - Lookup an edge from `a` to `b`.
- `fn find_edge_undirected(self: &Self, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> Option<(EdgeIndex<Ix>, Direction)>` - Lookup an edge between `a` and `b`, in either direction.
- `fn neighbors(self: &Self, a: NodeIndex<Ix>) -> Neighbors<E, Ix>` - Return an iterator of all nodes with an edge starting from `a`.
- `fn neighbors_directed(self: &Self, a: NodeIndex<Ix>, dir: Direction) -> Neighbors<E, Ix>` - Return an iterator of all neighbors that have an edge between them and `a`,
- `fn neighbors_undirected(self: &Self, a: NodeIndex<Ix>) -> Neighbors<E, Ix>` - Return an iterator of all neighbors that have an edge between them and `a`,
- `fn edges(self: &Self, a: NodeIndex<Ix>) -> Edges<E, Ty, Ix>` - Return an iterator of all edges of `a`.
- `fn edges_directed(self: &Self, a: NodeIndex<Ix>, dir: Direction) -> Edges<E, Ty, Ix>` - Return an iterator of all edges of `a`, in the specified direction.
- `fn externals(self: &Self, dir: Direction) -> Externals<N, Ty, Ix>` - Return an iterator over either the nodes without edges to them
- `fn into_nodes_edges_iters(self: Self) -> (impl Trait, impl Trait)` - Convert the `StableGraph` into iterators of Nodes and Edges
- `fn index_twice_mut<T, U>(self: & mut Self, i: T, j: U) -> (& mut <Self as Index>::Output, & mut <Self as Index>::Output)` - Index the `StableGraph` by two indices, any combination of
- `fn retain_nodes<F>(self: & mut Self, visit: F)` - Keep all nodes that return `true` from the `visit` closure,
- `fn retain_edges<F>(self: & mut Self, visit: F)` - Keep all edges that return `true` from the `visit` closure,
- `fn from_edges<I>(iterable: I) -> Self` - Create a new `StableGraph` from an iterable of edges.
- `fn map<'a, F, G, N2, E2>(self: &'a Self, node_map: F, edge_map: G) -> StableGraph<N2, E2, Ty, Ix>` - Create a new `StableGraph` by mapping node and
- `fn map_owned<F, G, N2, E2>(self: Self, node_map: F, edge_map: G) -> StableGraph<N2, E2, Ty, Ix>` - Create a new `StableGraph` by mapping node and
- `fn filter_map<'a, F, G, N2, E2>(self: &'a Self, node_map: F, edge_map: G) -> StableGraph<N2, E2, Ty, Ix>` - Create a new `StableGraph` by mapping nodes and edges.
- `fn filter_map_owned<F, G, N2, E2>(self: Self, node_map: F, edge_map: G) -> StableGraph<N2, E2, Ty, Ix>` - Create a new `StableGraph` by mapping nodes and edges, consuming the current graph.
- `fn extend_with_edges<I>(self: & mut Self, iterable: I)` - Extend the graph from an iterable of edges.
- `fn new() -> Self` - Create a new `StableGraph` with directed edges.
- `fn with_capacity(nodes: usize, edges: usize) -> Self` - Create a new `StableGraph` with estimated capacity.

**Traits:** GraphBase, Data, GraphProp

**Trait Implementations:**

- **Create**
  - `fn with_capacity(nodes: usize, edges: usize) -> Self`
- **EdgeCount**
  - `fn edge_count(self: &Self) -> usize`
- **Default**
  - `fn default() -> Self`
- **EdgeIndexable**
  - `fn edge_bound(self: &Self) -> usize`
  - `fn to_index(self: &Self, ix: EdgeIndex<Ix>) -> usize`
  - `fn from_index(self: &Self, ix: usize) -> <Self as >::EdgeId`
- **NodeCount**
  - `fn node_count(self: &Self) -> usize`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: NodeIndex<Ix>) -> & mut N`
- **Index**
  - `fn index(self: &Self, index: EdgeIndex<Ix>) -> &E`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **From**
  - `fn from(g: Graph<N, E, Ty, Ix>) -> Self`
- **FromGraph6**
  - `fn from_graph6_string(graph6_string: String) -> Self`
- **DataMapMut**
  - `fn node_weight_mut(self: & mut Self, id: <Self as >::NodeId) -> Option<& mut <Self as >::NodeWeight>`
  - `fn edge_weight_mut(self: & mut Self, id: <Self as >::EdgeId) -> Option<& mut <Self as >::EdgeWeight>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **ToGraph6**
  - `fn graph6_string(self: &Self) -> String`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: EdgeIndex<Ix>) -> & mut E`
- **GetAdjacencyMatrix**
  - `fn adjacency_matrix(self: &Self) -> FixedBitSet`
  - `fn is_adjacent(self: &Self, matrix: &FixedBitSet, a: NodeIndex<Ix>, b: NodeIndex<Ix>) -> bool`
- **DataMap**
  - `fn node_weight(self: &Self, id: <Self as >::NodeId) -> Option<&<Self as >::NodeWeight>`
  - `fn edge_weight(self: &Self, id: <Self as >::EdgeId) -> Option<&<Self as >::EdgeWeight>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **FromElements**
  - `fn from_elements<I>(iterable: I) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, rhs: &Self)`
- **Visitable**
  - `fn visit_map(self: &Self) -> FixedBitSet`
  - `fn reset_map(self: &Self, map: & mut <Self as >::Map)`
- **NodeIndexable**
  - `fn node_bound(self: &Self) -> usize` - Return an upper bound of the node indices in the graph
  - `fn to_index(self: &Self, ix: NodeIndex<Ix>) -> usize`
  - `fn from_index(self: &Self, ix: usize) -> <Self as >::NodeId`
- **Index**
  - `fn index(self: &Self, index: NodeIndex<Ix>) -> &N`
- **Build**
  - `fn add_node(self: & mut Self, weight: <Self as >::NodeWeight) -> <Self as >::NodeId`
  - `fn add_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> Option<<Self as >::EdgeId>`
  - `fn update_edge(self: & mut Self, a: <Self as >::NodeId, b: <Self as >::NodeId, weight: <Self as >::EdgeWeight) -> <Self as >::EdgeId`



## petgraph::graph_impl::stable_graph::StableGraphEdge

*Struct*

**Generic Parameters:**
- E
- Ix

**Fields:**
- `index: EdgeIndex<Ix>`
- `source: NodeIndex<Ix>`
- `target: NodeIndex<Ix>`
- `weight: E`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graph_impl::stable_graph::StableGraphNode

*Struct*

**Generic Parameters:**
- N
- Ix

**Fields:**
- `index: NodeIndex<Ix>`
- `weight: N`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::graph_impl::stable_graph::StableUnGraph

*Type Alias*: `StableGraph<N, E, crate::Undirected, Ix>`

A `StableGraph` with undirected edges.

For example, an edge between *1* and *2* is equivalent to an edge between
*2* and *1*.



## petgraph::graph_impl::stable_graph::WalkNeighbors

*Struct*

A “walker” object that can be used to step through the edge list of a node.

See [*.detach()*](struct.Neighbors.html#method.detach) for more information.

The walker does not borrow from the graph, so it lets you step through
neighbors or incident edges while also mutating graph weights, as
in the following example:

```
use petgraph::visit::Dfs;
use petgraph::Incoming;
use petgraph::stable_graph::StableGraph;

let mut gr = StableGraph::new();
let a = gr.add_node(0.);
let b = gr.add_node(0.);
let c = gr.add_node(0.);
gr.add_edge(a, b, 3.);
gr.add_edge(b, c, 2.);
gr.add_edge(c, b, 1.);

// step through the graph and sum incoming edges into the node weight
let mut dfs = Dfs::new(&gr, a);
while let Some(node) = dfs.next(&gr) {
    // use a detached neighbors walker
    let mut edges = gr.neighbors_directed(node, Incoming).detach();
    while let Some(edge) = edges.next_edge(&gr) {
        gr[node] += gr[edge];
    }
}

// check the result
assert_eq!(gr[a], 0.);
assert_eq!(gr[b], 4.);
assert_eq!(gr[c], 2.);
```

**Generic Parameters:**
- Ix

**Methods:**

- `fn next<N, E, Ty>(self: & mut Self, g: &StableGraph<N, E, Ty, Ix>) -> Option<(EdgeIndex<Ix>, NodeIndex<Ix>)>` - Step to the next edge and its endpoint node in the walk for graph `g`.
- `fn next_node<N, E, Ty>(self: & mut Self, g: &StableGraph<N, E, Ty, Ix>) -> Option<NodeIndex<Ix>>`
- `fn next_edge<N, E, Ty>(self: & mut Self, g: &StableGraph<N, E, Ty, Ix>) -> Option<EdgeIndex<Ix>>`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



