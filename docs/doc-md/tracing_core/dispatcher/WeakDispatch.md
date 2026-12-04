**tracing_core > dispatcher > WeakDispatch**

# Module: dispatcher::WeakDispatch

## Contents

**Functions**

- [`upgrade`](#upgrade) - Attempts to upgrade this `WeakDispatch` to a [`Dispatch`].

---

## tracing_core::dispatcher::WeakDispatch::upgrade

*Function*

Attempts to upgrade this `WeakDispatch` to a [`Dispatch`].

Returns `None` if the referenced `Dispatch` has already been dropped.

## Examples

```
# use tracing_core::subscriber::NoSubscriber;
# use tracing_core::dispatcher::Dispatch;
let strong = Dispatch::new(NoSubscriber::default());
let weak = strong.downgrade();

// The strong here keeps it alive, so we can still access the object.
assert!(weak.upgrade().is_some());

drop(strong); // But not any more.
assert!(weak.upgrade().is_none());
```

```rust
fn upgrade(self: &Self) -> Option<Dispatch>
```



