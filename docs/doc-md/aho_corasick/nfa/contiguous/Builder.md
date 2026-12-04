**aho_corasick > nfa > contiguous > Builder**

# Module: nfa::contiguous::Builder

## Contents

**Functions**

- [`build`](#build) - Build an Aho-Corasick contiguous NFA from the given iterator of
- [`build_from_noncontiguous`](#build_from_noncontiguous) - Build an Aho-Corasick contiguous NFA from the given noncontiguous NFA.

---

## aho_corasick::nfa::contiguous::Builder::build

*Function*

Build an Aho-Corasick contiguous NFA from the given iterator of
patterns.

A builder may be reused to create more NFAs.

```rust
fn build<I, P>(self: &Self, patterns: I) -> Result<NFA, BuildError>
```



## aho_corasick::nfa::contiguous::Builder::build_from_noncontiguous

*Function*

Build an Aho-Corasick contiguous NFA from the given noncontiguous NFA.

Note that when this method is used, only the `dense_depth` and
`byte_classes` settings on this builder are respected. The other
settings only apply to the initial construction of the Aho-Corasick
automaton. Since using this method requires that initial construction
has already completed, all settings impacting only initial construction
are no longer relevant.

```rust
fn build_from_noncontiguous(self: &Self, nnfa: &noncontiguous::NFA) -> Result<NFA, BuildError>
```



