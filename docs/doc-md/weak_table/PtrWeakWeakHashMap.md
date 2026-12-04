**weak_table > PtrWeakWeakHashMap**

# Module: PtrWeakWeakHashMap

## Contents

**Functions**

- [`drain`](#drain) - Gets a draining iterator, which removes all the values but retains the storage.

---

## weak_table::PtrWeakWeakHashMap::drain

*Function*

Gets a draining iterator, which removes all the values but retains the storage.

*O*(1) time (and *O*(*n*) time to dispose of the result)

```rust
fn drain(self: & mut Self) -> Drain<ByPtr<K>, V>
```



