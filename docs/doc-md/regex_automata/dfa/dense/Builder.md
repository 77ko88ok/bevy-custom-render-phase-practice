**regex_automata > dfa > dense > Builder**

# Module: dfa::dense::Builder

## Contents

**Functions**

- [`build`](#build) - Build a DFA from the given pattern.
- [`build_from_nfa`](#build_from_nfa) - Build a DFA from the given NFA.
- [`configure`](#configure) - Apply the given dense DFA configuration options to this builder.
- [`syntax`](#syntax) - Set the syntax configuration for this builder using
- [`thompson`](#thompson) - Set the Thompson NFA configuration for this builder using

---

## regex_automata::dfa::dense::Builder::build

*Function*

Build a DFA from the given pattern.

If there was a problem parsing or compiling the pattern, then an error
is returned.

```rust
fn build(self: &Self, pattern: &str) -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>
```



## regex_automata::dfa::dense::Builder::build_from_nfa

*Function*

Build a DFA from the given NFA.

# Example

This example shows how to build a DFA if you already have an NFA in
hand.

```
use regex_automata::{
    dfa::{Automaton, dense},
    nfa::thompson::NFA,
    HalfMatch, Input,
};

let haystack = "foo123bar".as_bytes();

// This shows how to set non-default options for building an NFA.
let nfa = NFA::compiler()
    .configure(NFA::config().shrink(true))
    .build(r"[0-9]+")?;
let dfa = dense::Builder::new().build_from_nfa(&nfa)?;
let expected = Some(HalfMatch::must(0, 6));
let got = dfa.try_search_fwd(&Input::new(haystack))?;
assert_eq!(expected, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn build_from_nfa(self: &Self, nfa: &thompson::NFA) -> Result<DFA<alloc::vec::Vec<u32>>, BuildError>
```



## regex_automata::dfa::dense::Builder::configure

*Function*

Apply the given dense DFA configuration options to this builder.

```rust
fn configure(self: & mut Self, config: Config) -> & mut Builder
```



## regex_automata::dfa::dense::Builder::syntax

*Function*

Set the syntax configuration for this builder using
[`syntax::Config`](crate::util::syntax::Config).

This permits setting things like case insensitivity, Unicode and multi
line mode.

These settings only apply when constructing a DFA directly from a
pattern.

```rust
fn syntax(self: & mut Self, config: crate::util::syntax::Config) -> & mut Builder
```



## regex_automata::dfa::dense::Builder::thompson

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



