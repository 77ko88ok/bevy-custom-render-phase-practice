**regex_automata > util > look > LookMatcher**

# Module: util::look::LookMatcher

## Contents

**Functions**

- [`matches_set`](#matches_set) - Returns true when _all_ of the assertions in the given set match at the

---

## regex_automata::util::look::LookMatcher::matches_set

*Function*

Returns true when _all_ of the assertions in the given set match at the
given position in the haystack.

# Panics

This panics when testing any Unicode word boundary assertion in this
set and when the Unicode word data is not available. Specifically, this
only occurs when the `unicode-word-boundary` feature is not enabled.

Since it's generally expected that this routine is called inside of
a matching engine, callers should check the error condition when
building the matching engine. If there is a Unicode word boundary
in the matcher and the data isn't available, then the matcher should
fail to build.

Callers can check the error condition with [`LookSet::available`].

This also may panic when `at > haystack.len()`. Note that `at ==
haystack.len()` is legal and guaranteed not to panic.

```rust
fn matches_set(self: &Self, set: LookSet, haystack: &[u8], at: usize) -> bool
```



