**petgraph > acyclic > Acyclic**

# Module: acyclic::Acyclic

## Contents

**Functions**

- [`is_valid_edge`](#is_valid_edge) - Check if an edge would be valid, i.e. adding it would not create a cycle.
- [`try_add_edge`](#try_add_edge) - Add an edge to the graph using [`Build::add_edge`].
- [`try_update_edge`](#try_update_edge) - Add or update an edge in a graph using [`Build::update_edge`].

---

## petgraph::acyclic::Acyclic::is_valid_edge

*Function*

Check if an edge would be valid, i.e. adding it would not create a cycle.

**Panics** if `a` or `b` are not found.

```rust
fn is_valid_edge(self: &Self, a: <G as >::NodeId, b: <G as >::NodeId) -> bool
```



## petgraph::acyclic::Acyclic::try_add_edge

*Function*

Add an edge to the graph using [`Build::add_edge`].

Returns the id of the added edge, or an [`AcyclicEdgeError`] if the edge
would create a cycle, a self-loop or if the edge addition failed in
the underlying graph.

In cases where edge addition using [`Build::add_edge`] cannot fail in
the underlying graph (e.g. when multi-edges are allowed, as in
[`DiGraph`] and [`StableDiGraph`]), this will return an error if and
only if [`Self::is_valid_edge`] returns `false`.

Note that for some graph types, the semantics of [`Build::add_edge`] may
not coincide with the semantics of the `add_edge` method provided by the
graph type.

**Panics** if `a` or `b` are not found.

```rust
fn try_add_edge(self: & mut Self, a: <G as >::NodeId, b: <G as >::NodeId, weight: <G as >::EdgeWeight) -> Result<<G as >::EdgeId, AcyclicEdgeError<<G as >::NodeId>>
```



## petgraph::acyclic::Acyclic::try_update_edge

*Function*

Add or update an edge in a graph using [`Build::update_edge`].

Returns the id of the updated edge, or an [`AcyclicEdgeError`] if the edge
would create a cycle or a self-loop. If the edge does not exist, the
edge is created.

This will return an error if and only if [`Self::is_valid_edge`] returns
`false`.

**Panics** if `a` or `b` are not found.

```rust
fn try_update_edge(self: & mut Self, a: <G as >::NodeId, b: <G as >::NodeId, weight: <G as >::EdgeWeight) -> Result<<G as >::EdgeId, AcyclicEdgeError<<G as >::NodeId>>
```



