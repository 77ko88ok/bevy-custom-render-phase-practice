**bevy_ecs > schedule > graph > dag > DagAnalysis**

# Module: schedule::graph::dag::DagAnalysis

## Contents

**Functions**

- [`new`](#new) - Processes a DAG and computes its:

---

## bevy_ecs::schedule::graph::dag::DagAnalysis::new

*Function*

Processes a DAG and computes its:
- transitive reduction (along with the set of removed edges)
- transitive closure
- reachability matrix (as a bitset)
- pairs of nodes connected by a path
- pairs of nodes not connected by a path

The algorithm implemented comes from
["On the calculation of transitive reduction-closure of orders"][1] by Habib, Morvan and Rampon.

[1]: https://doi.org/10.1016/0012-365X(93)90164-O

```rust
fn new(graph: &DiGraph<N, S>, topological_order: &[N]) -> Self
```



