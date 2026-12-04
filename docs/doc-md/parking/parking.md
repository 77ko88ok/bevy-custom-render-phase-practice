**parking**

# Module: parking

## Contents

**Structs**

- [`Parker`](#parker) - Waits for a notification.
- [`Unparker`](#unparker) - Notifies a parker.

**Functions**

- [`pair`](#pair) - Creates a parker and an associated unparker.

---

## parking::Parker

*Struct*

Waits for a notification.

**Methods:**

- `fn new() -> Parker` - Creates a new parker.
- `fn park(self: &Self)` - Blocks until notified and then goes back into unnotified state.
- `fn park_timeout(self: &Self, duration: Duration) -> bool` - Blocks until notified and then goes back into unnotified state, or times out after
- `fn park_deadline(self: &Self, instant: Instant) -> bool` - Blocks until notified and then goes back into unnotified state, or times out at `instant`.
- `fn unpark(self: &Self) -> bool` - Notifies the parker.
- `fn unparker(self: &Self) -> Unparker` - Returns a handle for unparking.

**Trait Implementations:**

- **Default**
  - `fn default() -> Parker`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## parking::Unparker

*Struct*

Notifies a parker.

**Methods:**

- `fn unpark(self: &Self) -> bool` - Notifies the associated parker.
- `fn will_unpark(self: &Self, parker: &Parker) -> bool` - Indicates whether this unparker will unpark the associated parker.
- `fn same_parker(self: &Self, other: &Unparker) -> bool` - Indicates whether two unparkers will unpark the same parker.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Unparker`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## parking::pair

*Function*

Creates a parker and an associated unparker.

# Examples

```
let (p, u) = parking::pair();
```

```rust
fn pair() -> (Parker, Unparker)
```



