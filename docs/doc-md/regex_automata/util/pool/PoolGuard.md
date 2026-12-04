**regex_automata > util > pool > PoolGuard**

# Module: util::pool::PoolGuard

## Contents

**Functions**

- [`put`](#put) - Consumes this guard and puts it back into the pool.

---

## regex_automata::util::pool::PoolGuard::put

*Function*

Consumes this guard and puts it back into the pool.

This circumvents the guard's `Drop` implementation. This can be useful
in circumstances where the automatic `Drop` results in poorer codegen,
such as calling non-inlined functions.

```rust
fn put(this: PoolGuard<T, F>)
```



