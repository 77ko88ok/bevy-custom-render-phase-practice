**regex_automata > hybrid > regex > Builder**

# Module: hybrid::regex::Builder

## Contents

**Functions**

- [`build`](#build) - Build a regex from the given pattern.
- [`build_from_dfas`](#build_from_dfas) - Build a regex from its component forward and reverse hybrid NFA/DFAs.
- [`dfa`](#dfa) - Set the lazy DFA compilation configuration for this builder using
- [`syntax`](#syntax) - Set the syntax configuration for this builder using
- [`thompson`](#thompson) - Set the Thompson NFA configuration for this builder using

---

## regex_automata::hybrid::regex::Builder::build

*Function*

Build a regex from the given pattern.

If there was a problem parsing or compiling the pattern, then an error
is returned.

```rust
fn build(self: &Self, pattern: &str) -> Result<Regex, BuildError>
```



## regex_automata::hybrid::regex::Builder::build_from_dfas

*Function*

Build a regex from its component forward and reverse hybrid NFA/DFAs.

This is useful when you've built a forward and reverse lazy DFA
separately, and want to combine them into a single regex. Once build,
the individual DFAs given can still be accessed via [`Regex::forward`]
and [`Regex::reverse`].

It is important that the reverse lazy DFA be compiled under the
following conditions:

* It should use [`MatchKind::All`] semantics.
* It should match in reverse.
* Otherwise, its configuration should match the forward DFA.

If these conditions aren't satisfied, then the behavior of searches is
unspecified.

Note that when using this constructor, no configuration is applied.
Since this routine provides the DFAs to the builder, there is no
opportunity to apply other configuration options.

# Example

This shows how to build individual lazy forward and reverse DFAs, and
then combine them into a single `Regex`.

```
use regex_automata::{
    hybrid::{dfa::DFA, regex::Regex},
    nfa::thompson,
    MatchKind,
};

let fwd = DFA::new(r"foo[0-9]+")?;
let rev = DFA::builder()
    .configure(DFA::config().match_kind(MatchKind::All))
    .thompson(thompson::Config::new().reverse(true))
    .build(r"foo[0-9]+")?;

let re = Regex::builder().build_from_dfas(fwd, rev);
let mut cache = re.create_cache();
assert_eq!(true, re.is_match(&mut cache, "foo123"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn build_from_dfas(self: &Self, forward: DFA, reverse: DFA) -> Regex
```



## regex_automata::hybrid::regex::Builder::dfa

*Function*

Set the lazy DFA compilation configuration for this builder using
[`dfa::Config`].

This permits setting things like whether Unicode word boundaries should
be heuristically supported or settings how the behavior of the cache.

```rust
fn dfa(self: & mut Self, config: dfa::Config) -> & mut Builder
```



## regex_automata::hybrid::regex::Builder::syntax

*Function*

Set the syntax configuration for this builder using
[`syntax::Config`](crate::util::syntax::Config).

This permits setting things like case insensitivity, Unicode and multi
line mode.

```rust
fn syntax(self: & mut Self, config: crate::util::syntax::Config) -> & mut Builder
```



## regex_automata::hybrid::regex::Builder::thompson

*Function*

Set the Thompson NFA configuration for this builder using
[`nfa::thompson::Config`](thompson::Config).

This permits setting things like whether additional time should be
spent shrinking the size of the NFA.

```rust
fn thompson(self: & mut Self, config: thompson::Config) -> & mut Builder
```



