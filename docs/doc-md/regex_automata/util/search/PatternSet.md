**regex_automata > util > search > PatternSet**

# Module: util::search::PatternSet

## Contents

**Functions**

- [`iter`](#iter) - Returns an iterator over all pattern identifiers in this set.
- [`try_insert`](#try_insert) - Insert the given pattern identifier into this set and return `true` if

---

## regex_automata::util::search::PatternSet::iter

*Function*

Returns an iterator over all pattern identifiers in this set.

The iterator yields pattern identifiers in ascending order, starting
at zero.

```rust
fn iter(self: &Self) -> PatternSetIter
```



## regex_automata::util::search::PatternSet::try_insert

*Function*

Insert the given pattern identifier into this set and return `true` if
the given pattern ID was not previously in this set.

If the pattern identifier is already in this set, then this is a no-op.

# Errors

This returns an error if this pattern set has insufficient capacity to
store the given pattern ID.

```rust
fn try_insert(self: & mut Self, pid: PatternID) -> Result<bool, PatternSetInsertError>
```



