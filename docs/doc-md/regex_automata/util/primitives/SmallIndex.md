**regex_automata > util > primitives > SmallIndex**

# Module: util::primitives::SmallIndex

## Contents

**Functions**

- [`new`](#new) - Create a new small index.
- [`new_unchecked`](#new_unchecked) - Create a new small index without checking whether the given value

---

## regex_automata::util::primitives::SmallIndex::new

*Function*

Create a new small index.

If the given index exceeds [`SmallIndex::MAX`], then this returns
an error.

```rust
fn new(index: usize) -> Result<SmallIndex, SmallIndexError>
```



## regex_automata::util::primitives::SmallIndex::new_unchecked

*Function*

Create a new small index without checking whether the given value
exceeds [`SmallIndex::MAX`].

Using this routine with an invalid index value will result in
unspecified behavior, but *not* undefined behavior. In particular, an
invalid index value is likely to cause panics or possibly even silent
logical errors.

Callers must never rely on a `SmallIndex` to be within a certain range
for memory safety.

```rust
fn new_unchecked(index: usize) -> SmallIndex
```



