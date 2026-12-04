**regex_automata > dfa > regex > Builder**

# Module: dfa::regex::Builder

## Contents

**Functions**

- [`build`](#build) - Build a regex from the given pattern.
- [`build_from_dfas`](#build_from_dfas) - Build a regex from its component forward and reverse DFAs.
- [`build_many`](#build_many) - Build a regex from the given patterns.

---

## regex_automata::dfa::regex::Builder::build

*Function*

Build a regex from the given pattern.

If there was a problem parsing or compiling the pattern, then an error
is returned.

```rust
fn build(self: &Self, pattern: &str) -> Result<Regex, BuildError>
```



## regex_automata::dfa::regex::Builder::build_from_dfas

*Function*

Build a regex from its component forward and reverse DFAs.

This is useful when deserializing a regex from some arbitrary
memory region. This is also useful for building regexes from other
types of DFAs.

If you're building the DFAs from scratch instead of building new DFAs
from other DFAs, then you'll need to make sure that the reverse DFA is
configured correctly to match the intended semantics. Namely:

* It should be anchored.
* It should use [`MatchKind::All`] semantics.
* It should match in reverse.
* Otherwise, its configuration should match the forward DFA.

If these conditions aren't satisfied, then the behavior of searches is
unspecified.

Note that when using this constructor, no configuration is applied.
Since this routine provides the DFAs to the builder, there is no
opportunity to apply other configuration options.

# Example

This example is a bit a contrived. The usual use of these methods
would involve serializing `initial_re` somewhere and then deserializing
it later to build a regex. But in this case, we do everything in
memory.

```
use regex_automata::dfa::regex::Regex;

let initial_re = Regex::new("foo[0-9]+")?;
assert_eq!(true, initial_re.is_match(b"foo123"));

let (fwd, rev) = (initial_re.forward(), initial_re.reverse());
let re = Regex::builder().build_from_dfas(fwd, rev);
assert_eq!(true, re.is_match(b"foo123"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

This example shows how to build a `Regex` that uses sparse DFAs instead
of dense DFAs without using one of the convenience `build_sparse`
routines:

```
use regex_automata::dfa::regex::Regex;

let initial_re = Regex::new("foo[0-9]+")?;
assert_eq!(true, initial_re.is_match(b"foo123"));

let fwd = initial_re.forward().to_sparse()?;
let rev = initial_re.reverse().to_sparse()?;
let re = Regex::builder().build_from_dfas(fwd, rev);
assert_eq!(true, re.is_match(b"foo123"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn build_from_dfas<A>(self: &Self, forward: A, reverse: A) -> Regex<A>
```



## regex_automata::dfa::regex::Builder::build_many

*Function*

Build a regex from the given patterns.

```rust
fn build_many<P>(self: &Self, patterns: &[P]) -> Result<Regex, BuildError>
```



