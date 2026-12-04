**weak_table > PtrWeakHashSet**

# Module: PtrWeakHashSet

## Contents

**Functions**

- [`drain`](#drain) - Gets a draining iterator, which removes all the elements but retains the storage.

---

## weak_table::PtrWeakHashSet::drain

*Function*

Gets a draining iterator, which removes all the elements but retains the storage.

*O*(1) time (and *O*(*n*) time to dispose of the result)

```rust
fn drain(self: & mut Self) -> Drain<T>
```



