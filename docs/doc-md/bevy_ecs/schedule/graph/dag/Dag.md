**bevy_ecs > schedule > graph > dag > Dag**

# Module: schedule::graph::dag::Dag

## Contents

**Functions**

- [`analyze`](#analyze) - Processes a DAG and computes various properties about it.
- [`toposort`](#toposort) - Returns a topological ordering of the graph, computing it if the graph
- [`toposort_and_graph`](#toposort_and_graph) - Returns both the topological ordering and the underlying graph,

---

## bevy_ecs::schedule::graph::dag::Dag::analyze

*Function*

Processes a DAG and computes various properties about it.

See [`DagAnalysis::new`] for details on what is computed.

# Note

If the DAG is dirty, this method will first attempt to topologically sort it.

# Errors

Returns [`DiGraphToposortError`] if the DAG is dirty and cannot be
topologically sorted.


```rust
fn analyze(self: & mut Self) -> Result<DagAnalysis<N, S>, DiGraphToposortError<N>>
```



## bevy_ecs::schedule::graph::dag::Dag::toposort

*Function*

Returns a topological ordering of the graph, computing it if the graph
is dirty.

# Errors

Returns [`DiGraphToposortError`] if the DAG is dirty and cannot be
topologically sorted.

```rust
fn toposort(self: & mut Self) -> Result<&[N], DiGraphToposortError<N>>
```



## bevy_ecs::schedule::graph::dag::Dag::toposort_and_graph

*Function*

Returns both the topological ordering and the underlying graph,
computing the toposort if the graph is dirty.

This function is useful to avoid multiple borrow issues when both
the graph and the toposort are needed.

# Errors

Returns [`DiGraphToposortError`] if the DAG is dirty and cannot be
topologically sorted.

```rust
fn toposort_and_graph(self: & mut Self) -> Result<(&[N], &DiGraph<N, S>), DiGraphToposortError<N>>
```



