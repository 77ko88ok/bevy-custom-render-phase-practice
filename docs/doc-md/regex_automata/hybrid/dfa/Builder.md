**regex_automata > hybrid > dfa > Builder**

# Module: hybrid::dfa::Builder

## Contents

**Functions**

- [`build`](#build) - Build a lazy DFA from the given pattern.
- [`build_from_nfa`](#build_from_nfa) - Build a DFA from the given NFA.
- [`configure`](#configure) - Apply the given lazy DFA configuration options to this builder.
- [`new`](#new) - Create a new lazy DFA builder with the default configuration.
- [`syntax`](#syntax) - Set the syntax configuration for this builder using
- [`thompson`](#thompson) - Set the Thompson NFA configuration for this builder using

---

## regex_automata::hybrid::dfa::Builder::build

*Function*

Build a lazy DFA from the given pattern.

If there was a problem parsing or compiling the pattern, then an error
is returned.

```rust
fn build(self: &Self, pattern: &str) -> Result<DFA, BuildError>
```



## regex_automata::hybrid::dfa::Builder::build_from_nfa

*Function*

Build a DFA from the given NFA.

Note that this requires owning a `thompson::NFA`. While this may force
you to clone the NFA, such a clone is not a deep clone. Namely, NFAs
are defined internally to support shared ownership such that cloning is
very cheap.

# Example

This example shows how to build a lazy DFA if you already have an NFA
in hand.

```
use regex_automata::{
    hybrid::dfa::DFA,
    nfa::thompson,
    HalfMatch, Input,
};

let haystack = "foo123bar";

// This shows how to set non-default options for building an NFA.
let nfa = thompson::Compiler::new()
    .configure(thompson::Config::new().shrink(true))
    .build(r"[0-9]+")?;
let dfa = DFA::builder().build_from_nfa(nfa)?;
let mut cache = dfa.create_cache();
let expected = Some(HalfMatch::must(0, 6));
let got = dfa.try_search_fwd(&mut cache, &Input::new(haystack))?;
assert_eq!(expected, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn build_from_nfa(self: &Self, nfa: thompson::NFA) -> Result<DFA, BuildError>
```



## regex_automata::hybrid::dfa::Builder::configure

*Function*

Apply the given lazy DFA configuration options to this builder.

```rust
fn configure(self: & mut Self, config: Config) -> & mut Builder
```



## regex_automata::hybrid::dfa::Builder::new

*Function*

Create a new lazy DFA builder with the default configuration.

```rust
fn new() -> Builder
```



## regex_automata::hybrid::dfa::Builder::syntax

*Function*

Set the syntax configuration for this builder using
[`syntax::Config`](crate::util::syntax::Config).

This permits setting things like case insensitivity, Unicode and multi
line mode.

These settings only apply when constructing a lazy DFA directly from a
pattern.

```rust
fn syntax(self: & mut Self, config: crate::util::syntax::Config) -> & mut Builder
```



## regex_automata::hybrid::dfa::Builder::thompson

*Function*

Set the Thompson NFA configuration for this builder using
[`nfa::thompson::Config`](crate::nfa::thompson::Config).

This permits setting things like whether the DFA should match the regex
in reverse or if additional time should be spent shrinking the size of
the NFA.

These settings only apply when constructing a DFA directly from a
pattern.

```rust
fn thompson(self: & mut Self, config: thompson::Config) -> & mut Builder
```



