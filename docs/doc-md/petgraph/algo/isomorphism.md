**petgraph > algo > isomorphism**

# Module: algo::isomorphism

## Contents

**Functions**

- [`is_isomorphic`](#is_isomorphic) - Return `true` if the graphs `g0` and `g1` are isomorphic.
- [`is_isomorphic_matching`](#is_isomorphic_matching) - Return `true` if the graphs `g0` and `g1` are isomorphic.
- [`is_isomorphic_subgraph`](#is_isomorphic_subgraph) - Return `true` if `g0` is isomorphic to a subgraph of `g1`.
- [`is_isomorphic_subgraph_matching`](#is_isomorphic_subgraph_matching) - Return `true` if `g0` is isomorphic to a subgraph of `g1`.
- [`subgraph_isomorphisms_iter`](#subgraph_isomorphisms_iter) - Using the VF2 algorithm, examine both syntactic and semantic graph

---

## petgraph::algo::isomorphism::is_isomorphic

*Function*

Return `true` if the graphs `g0` and `g1` are isomorphic.

Using the VF2 algorithm, only matching graph syntactically (graph
structure).

The graphs should not be [multigraphs].

**Reference**

* Luigi P. Cordella, Pasquale Foggia, Carlo Sansone, Mario Vento;
  *A (Sub)Graph Isomorphism Algorithm for Matching Large Graphs*

[multigraphs]: https://en.wikipedia.org/wiki/Multigraph

```rust
fn is_isomorphic<G0, G1>(g0: G0, g1: G1) -> bool
```



## petgraph::algo::isomorphism::is_isomorphic_matching

*Function*

Return `true` if the graphs `g0` and `g1` are isomorphic.

Using the VF2 algorithm, examining both syntactic and semantic
graph isomorphism (graph structure and matching node and edge weights).

The graphs should not be [multigraphs].

[multigraphs]: https://en.wikipedia.org/wiki/Multigraph

```rust
fn is_isomorphic_matching<G0, G1, NM, EM>(g0: G0, g1: G1, node_match: NM, edge_match: EM) -> bool
```



## petgraph::algo::isomorphism::is_isomorphic_subgraph

*Function*

Return `true` if `g0` is isomorphic to a subgraph of `g1`.

Using the VF2 algorithm, only matching graph syntactically (graph
structure).

The graphs should not be [multigraphs].

# Subgraph isomorphism

(adapted from [`networkx` documentation][networkx_vf2])

Graph theory literature can be ambiguous about the meaning of the above statement,
and we seek to clarify it now.

In the VF2 literature, a mapping **M** is said to be a *graph-subgraph isomorphism*
iff **M** is an isomorphism between **G2** and a subgraph of **G1**. Thus, to say
that **G1** and **G2** are graph-subgraph isomorphic is to say that a subgraph of
**G1** is isomorphic to **G2**.

Other literature uses the phrase ‘subgraph isomorphic’ as in
‘**G1** does not have a subgraph isomorphic to **G2**’. Another use is as an in adverb
for isomorphic. Thus, to say that **G1** and **G2** are subgraph isomorphic is to say
that a subgraph of **G1** is isomorphic to **G2**.

Finally, the term ‘subgraph’ can have multiple meanings. In this context,
‘subgraph’ always means a ‘node-induced subgraph’. Edge-induced subgraph
isomorphisms are not directly supported. For subgraphs which are not
induced, the term ‘monomorphism’ is preferred over ‘isomorphism’.

**Reference**

* Luigi P. Cordella, Pasquale Foggia, Carlo Sansone, Mario Vento;
  *A (Sub)Graph Isomorphism Algorithm for Matching Large Graphs*

[networkx_vf2]: https://networkx.github.io/documentation/stable/reference/algorithms/isomorphism.vf2.html
[multigraphs]: https://en.wikipedia.org/wiki/Multigraph

```rust
fn is_isomorphic_subgraph<G0, G1>(g0: G0, g1: G1) -> bool
```



## petgraph::algo::isomorphism::is_isomorphic_subgraph_matching

*Function*

Return `true` if `g0` is isomorphic to a subgraph of `g1`.

Using the VF2 algorithm, examining both syntactic and semantic
graph isomorphism (graph structure and matching node and edge weights).

The graphs should not be [multigraphs].

[multigraphs]: https://en.wikipedia.org/wiki/Multigraph

```rust
fn is_isomorphic_subgraph_matching<G0, G1, NM, EM>(g0: G0, g1: G1, node_match: NM, edge_match: EM) -> bool
```



## petgraph::algo::isomorphism::subgraph_isomorphisms_iter

*Function*

Using the VF2 algorithm, examine both syntactic and semantic graph
isomorphism (graph structure and matching node and edge weights) and,
if `g0` is isomorphic to a subgraph of `g1`, return the mappings between
them.

The graphs should not be [multigraphs].

[multigraphs]: https://en.wikipedia.org/wiki/Multigraph

```rust
fn subgraph_isomorphisms_iter<'a, G0, G1, NM, EM>(g0: &'a G0, g1: &'a G1, node_match: &'a  mut NM, edge_match: &'a  mut EM) -> Option<impl Trait>
```



