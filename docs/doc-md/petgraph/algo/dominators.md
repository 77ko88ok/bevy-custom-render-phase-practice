**petgraph > algo > dominators**

# Module: algo::dominators

## Contents

**Structs**

- [`DominatedByIter`](#dominatedbyiter) - Iterator for nodes dominated by a given node.
- [`Dominators`](#dominators) - The dominance relation for some graph and root.
- [`DominatorsIter`](#dominatorsiter) - Iterator for a node's dominators.

**Functions**

- [`simple_fast`](#simple_fast) - This is an implementation of the engineered ["Simple, Fast Dominance

---

## petgraph::algo::dominators::DominatedByIter

*Struct*

Iterator for nodes dominated by a given node.

**Generic Parameters:**
- 'a
- N

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::algo::dominators::Dominators

*Struct*

The dominance relation for some graph and root.

**Generic Parameters:**
- N

**Methods:**

- `fn root(self: &Self) -> N` - Get the root node used to construct these dominance relations.
- `fn immediate_dominator(self: &Self, node: N) -> Option<N>` - Get the immediate dominator of the given node.
- `fn strict_dominators(self: &Self, node: N) -> Option<DominatorsIter<N>>` - Iterate over the given node's strict dominators.
- `fn dominators(self: &Self, node: N) -> Option<DominatorsIter<N>>` - Iterate over all of the given node's dominators (including the given
- `fn immediately_dominated_by(self: &Self, node: N) -> DominatedByIter<N>` - Iterate over all nodes immediately dominated by the given node (not

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## petgraph::algo::dominators::DominatorsIter

*Struct*

Iterator for a node's dominators.

**Generic Parameters:**
- 'a
- N

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## petgraph::algo::dominators::simple_fast

*Function*

This is an implementation of the engineered ["Simple, Fast Dominance
Algorithm"][0] discovered by Cooper et al.

This algorithm is **O(|V|²)** where V is the set of nodes, and therefore has slower theoretical running time
than the Lengauer-Tarjan algorithm (which is **O(|E| log |V|)** where E is the set of edges). However,
Cooper et al found it to be faster in practice on control flow graphs of up
to ~30,000 nodes.

# Arguments
* `graph`: a control-flow graph.
* `root`: the *root* node of the `graph`.

# Returns
* `Dominators`: the dominance relation for given `graph` and `root`
  represented by [`struct@Dominators`].

# Complexity
* Time complexity: **O(|V|²)**.
* Auxiliary space: **O(|V| + |E|)**.

where **|V|** is the number of nodes and **|E|** is the number of edges.

[0]: http://www.hipersoft.rice.edu/grads/publications/dom14.pdf

```rust
fn simple_fast<G>(graph: G, root: <G as >::NodeId) -> Dominators<<G as >::NodeId>
```



