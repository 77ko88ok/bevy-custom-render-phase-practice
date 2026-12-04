**bevy_ecs > error > bevy_error > BevyError**

# Module: error::bevy_error::BevyError

## Contents

**Functions**

- [`new`](#new) - Constructs a new [`BevyError`] with the given [`Severity`].
- [`take_payload`](#take_payload) - Use in an error handler to take the payload and use it to resume unwinding or

---

## bevy_ecs::error::bevy_error::BevyError::new

*Function*

Constructs a new [`BevyError`] with the given [`Severity`].

The error will be stored as a `Box<dyn Error + Send + Sync>`.

The easiest way to use this is to pass in a string.
This works because any type that can be converted into a `Box<dyn Error + Send + Sync>` can be used,
and [`str`] is one such type.

# Examples

```
# use bevy_ecs::error::{BevyError, Severity};

fn some_function(val: i64) -> Result<(), BevyError> {
    if val < 0 {
        // Consider using the bevy_error! or even the bail! macro for format! support
        let error =
            BevyError::new(Severity::Panic, format!("Value can't be negative {val}"));
        return Err(error);
    }

    // ...
    Ok(())
}
```

```rust
fn new<E>(severity: Severity, error: E) -> Self
```



## bevy_ecs::error::bevy_error::BevyError::take_payload

*Function*

Use in an error handler to take the payload and use it to resume unwinding or
add it to logging.

```rust
fn take_payload(self: & mut Self) -> Option<Box<dyn Any>>
```



