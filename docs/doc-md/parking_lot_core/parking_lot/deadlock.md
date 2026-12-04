**parking_lot_core > parking_lot > deadlock**

# Module: parking_lot::deadlock

## Contents

**Functions**

- [`acquire_resource`](#acquire_resource) - Acquire a resource identified by key in the deadlock detector
- [`release_resource`](#release_resource) - Release a resource identified by key in the deadlock detector.

---

## parking_lot_core::parking_lot::deadlock::acquire_resource

*Function*

Acquire a resource identified by key in the deadlock detector
Noop if `deadlock_detection` feature isn't enabled.

# Safety

Call after the resource is acquired

```rust
fn acquire_resource(_key: usize)
```



## parking_lot_core::parking_lot::deadlock::release_resource

*Function*

Release a resource identified by key in the deadlock detector.
Noop if `deadlock_detection` feature isn't enabled.

# Panics

Panics if the resource was already released or wasn't acquired in this thread.

# Safety

Call before the resource is released

```rust
fn release_resource(_key: usize)
```



