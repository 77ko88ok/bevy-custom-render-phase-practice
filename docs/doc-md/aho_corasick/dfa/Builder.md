**aho_corasick > dfa > Builder**

# Module: dfa::Builder

## Contents

**Functions**

- [`build`](#build) - Build an Aho-Corasick DFA from the given iterator of patterns.
- [`build_from_noncontiguous`](#build_from_noncontiguous) - Build an Aho-Corasick DFA from the given noncontiguous NFA.
- [`start_kind`](#start_kind) - Sets the starting state configuration for the automaton.

---

## aho_corasick::dfa::Builder::build

*Function*

Build an Aho-Corasick DFA from the given iterator of patterns.

A builder may be reused to create more DFAs.

```rust
fn build<I, P>(self: &Self, patterns: I) -> Result<DFA, BuildError>
```



## aho_corasick::dfa::Builder::build_from_noncontiguous

*Function*

Build an Aho-Corasick DFA from the given noncontiguous NFA.

Note that when this method is used, only the `start_kind` and
`byte_classes` settings on this builder are respected. The other
settings only apply to the initial construction of the Aho-Corasick
automaton. Since using this method requires that initial construction
has already completed, all settings impacting only initial construction
are no longer relevant.

```rust
fn build_from_noncontiguous(self: &Self, nnfa: &noncontiguous::NFA) -> Result<DFA, BuildError>
```



## aho_corasick::dfa::Builder::start_kind

*Function*

Sets the starting state configuration for the automaton.

See
[`AhoCorasickBuilder::start_kind`](crate::AhoCorasickBuilder::start_kind)
for more documentation and examples.

```rust
fn start_kind(self: & mut Self, kind: StartKind) -> & mut Builder
```



