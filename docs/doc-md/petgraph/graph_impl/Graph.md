**petgraph > graph_impl > Graph**

# Module: graph_impl::Graph

## Contents

**Functions**

- [`edge_indices`](#edge_indices) - Return an iterator over the edge indices of the graph
- [`edges_directed`](#edges_directed) - Return an iterator of all edges of `a`, in the specified direction.
- [`neighbors_directed`](#neighbors_directed) - Return an iterator of all neighbors that have an edge between them and
- [`neighbors_undirected`](#neighbors_undirected) - Return an iterator of all neighbors that have an edge between them and

---

## petgraph::graph_impl::Graph::edge_indices

*Function*

Return an iterator over the edge indices of the graph

```rust
fn edge_indices(self: &Self) -> EdgeIndices<Ix>
```



## petgraph::graph_impl::Graph::edges_directed

*Function*

Return an iterator of all edges of `a`, in the specified direction.

That is, depending on the graphs' edge type and the provided direction,
the iterator will iterate over the following:

- `Directed`, `Outgoing`: All edges from `a`.
- `Directed`, `Incoming`: All edges to `a`.
- `Undirected`, `Outgoing`: All edges connected to `a`, with `a` being the source of each
  edge.
- `Undirected`, `Incoming`: All edges connected to `a`, with `a` being the target of each
  edge.

Produces an empty iterator if the node `a` doesn't exist.<br>
Iterator element type is `EdgeReference<E, Ix>`.

For a `Directed` graph, edges are listed in reverse order of their
addition to the graph, so the most recently added edge is listed first.

For an `Undirected` graph, the outgoing edges are listed first, then
all incoming edges. The ordering among the outgoing and incoming edges
respectively is the reverse order of their addition to the graph,
similar to the `Directed` case. Outgoing and incoming in this case
refer to the ordering in which the endpoints were listed when adding the
edge (`g.add_edge(a, b, w)` or `g.add_edge(b, a, w)`).

```rust
fn edges_directed(self: &Self, a: NodeIndex<Ix>, dir: Direction) -> Edges<E, Ty, Ix>
```



## petgraph::graph_impl::Graph::neighbors_directed

*Function*

Return an iterator of all neighbors that have an edge between them and
`a`, in the specified direction.
If the graph's edges are undirected, this is equivalent to *.neighbors(a)*.

That is, depending on the graphs' edge type and the provided direction,
the iterator will iterate over the following:

- `Directed`, `Outgoing`: All edges from `a`.
- `Directed`, `Incoming`: All edges to `a`.
- `Undirected`: All edges from or to `a`.

Produces an empty iterator if the node doesn't exist.<br>
Iterator element type is `NodeIndex<Ix>`.

For a `Directed` graph, neighbors are listed in reverse order of their
addition to the graph, so the most recently added edge's neighbor is
listed first.

For the ordering in case of an `Undirected` graph, please refer to
the documentation of [`Graph::neighbors_undirected`].

Use [`.neighbors_directed(a, dir).detach()`][1] to get a neighbor walker that does
not borrow from the graph.

[1]: struct.Neighbors.html#method.detach

```rust
fn neighbors_directed(self: &Self, a: NodeIndex<Ix>, dir: Direction) -> Neighbors<E, Ix>
```



## petgraph::graph_impl::Graph::neighbors_undirected

*Function*

Return an iterator of all neighbors that have an edge between them and
`a`, in either direction.
If the graph's edges are undirected, this is equivalent to *.neighbors(a)*.

- `Directed` and `Undirected`: All edges from or to `a`.

Produces an empty iterator if the node doesn't exist.<br>
Iterator element type is `NodeIndex<Ix>`.

All outgoing neighbors are listed first followed by all incoming neighbors.
The ordering among the outgoing and incoming neighbors respectively is the
reverse order of their addition to the graph. That is, the most recently
added edge's neighbor is listed first. Outgoing and incoming in this case
refer to the ordering in which the endpoints were listed when adding the
edge (`g.add_edge(a, b, w)` or `g.add_edge(b, a, w)`).

Use [`.neighbors_undirected(a).detach()`][1] to get a neighbor walker that does
not borrow from the graph.

[1]: struct.Neighbors.html#method.detach

```rust
fn neighbors_undirected(self: &Self, a: NodeIndex<Ix>) -> Neighbors<E, Ix>
```



