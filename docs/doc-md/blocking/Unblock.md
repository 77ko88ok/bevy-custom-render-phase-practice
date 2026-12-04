**blocking > Unblock**

# Module: Unblock

## Contents

**Functions**

- [`with_capacity`](#with_capacity) - Wraps a blocking I/O handle into the async [`Unblock`] interface with a custom buffer

---

## blocking::Unblock::with_capacity

*Function*

Wraps a blocking I/O handle into the async [`Unblock`] interface with a custom buffer
capacity.

When communicating with the inner [`Stream`]/[`Read`]/[`Write`] type from async code, data
transferred between blocking and async code goes through a buffer of limited capacity. This
constructor configures that capacity.

The default capacity is:

* For [`Iterator`] types: 8192 items.
* For [`Read`]/[`Write`] types: 8 MB.

# Examples

```no_run
use blocking::Unblock;

let stdout = Unblock::with_capacity(64 * 1024, std::io::stdout());
```

```rust
fn with_capacity(cap: usize, io: T) -> Unblock<T>
```



