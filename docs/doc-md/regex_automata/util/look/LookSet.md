**regex_automata > util > look > LookSet**

# Module: util::look::LookSet

## Contents

**Functions**

- [`available`](#available) - Checks that all assertions in this set can be matched.
- [`iter`](#iter) - Returns an iterator over all of the look-around assertions in this set.

---

## regex_automata::util::look::LookSet::available

*Function*

Checks that all assertions in this set can be matched.

Some assertions, such as Unicode word boundaries, require optional (but
enabled by default) tables that may not be available. If there are
assertions in this set that require tables that are not available, then
this will return an error.

Specifically, this returns an error when the
`unicode-word-boundary` feature is _not_ enabled _and_ this set
contains a Unicode word boundary assertion.

It can be useful to use this on the result of
[`NFA::look_set_any`](crate::nfa::thompson::NFA::look_set_any)
when building a matcher engine to ensure methods like
[`LookMatcher::matches_set`] do not panic at search time.

```rust
fn available(self: Self) -> Result<(), UnicodeWordBoundaryError>
```



## regex_automata::util::look::LookSet::iter

*Function*

Returns an iterator over all of the look-around assertions in this set.

```rust
fn iter(self: Self) -> LookSetIter
```



