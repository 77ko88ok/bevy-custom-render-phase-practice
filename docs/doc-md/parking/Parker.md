**parking > Parker**

# Module: Parker

## Contents

**Functions**

- [`park`](#park) - Blocks until notified and then goes back into unnotified state.

---

## parking::Parker::park

*Function*

Blocks until notified and then goes back into unnotified state.

# Examples

```
use parking::Parker;

let p = Parker::new();
let u = p.unparker();

// Notify the parker.
u.unpark();

// Wakes up immediately because the parker is notified.
p.park();
```

```rust
fn park(self: &Self)
```



