**regex_automata > util > iter > TryHalfMatchesIter**

# Module: util::iter::TryHalfMatchesIter

## Contents

**Functions**

- [`infallible`](#infallible) - Return an infallible version of this iterator.

---

## regex_automata::util::iter::TryHalfMatchesIter::infallible

*Function*

Return an infallible version of this iterator.

Any item yielded that corresponds to an error results in a panic. This
is useful if your underlying regex engine is configured in a way that
it is guaranteed to never return an error.

```rust
fn infallible(self: Self) -> HalfMatchesIter<'h, F>
```



