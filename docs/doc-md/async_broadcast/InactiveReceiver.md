**async_broadcast > InactiveReceiver**

# Module: InactiveReceiver

## Contents

**Functions**

- [`activate`](#activate) - Convert to an activate [`Receiver`].
- [`activate_cloned`](#activate_cloned) - Create an activate [`Receiver`] for the associated channel.
- [`inactive_receiver_count`](#inactive_receiver_count) - Returns the number of inactive receivers for the channel.

---

## async_broadcast::InactiveReceiver::activate

*Function*

Convert to an activate [`Receiver`].

Consumes `self`. Use [`InactiveReceiver::activate_cloned`] if you want to keep `self`.

# Examples

```
use async_broadcast::{broadcast, TrySendError};

let (s, r) = broadcast(1);
let inactive = r.deactivate();
assert_eq!(s.try_broadcast(10), Err(TrySendError::Inactive(10)));

let mut r = inactive.activate();
assert_eq!(s.try_broadcast(10), Ok(None));
assert_eq!(r.try_recv(), Ok(10));
```

```rust
fn activate(self: Self) -> Receiver<T>
```



## async_broadcast::InactiveReceiver::activate_cloned

*Function*

Create an activate [`Receiver`] for the associated channel.

# Examples

```
use async_broadcast::{broadcast, TrySendError};

let (s, r) = broadcast(1);
let inactive = r.deactivate();
assert_eq!(s.try_broadcast(10), Err(TrySendError::Inactive(10)));

let mut r = inactive.activate_cloned();
assert_eq!(s.try_broadcast(10), Ok(None));
assert_eq!(r.try_recv(), Ok(10));
```

```rust
fn activate_cloned(self: &Self) -> Receiver<T>
```



## async_broadcast::InactiveReceiver::inactive_receiver_count

*Function*

Returns the number of inactive receivers for the channel.

# Examples

```
use async_broadcast::broadcast;

let (s, r) = broadcast::<()>(1);
assert_eq!(s.receiver_count(), 1);
let r = r.deactivate();
assert_eq!(s.receiver_count(), 0);

let r2 = r.activate_cloned();
assert_eq!(r.receiver_count(), 1);
assert_eq!(r.inactive_receiver_count(), 1);
```

```rust
fn inactive_receiver_count(self: &Self) -> usize
```



