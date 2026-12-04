**anstream > auto > AutoStream**

# Module: auto::AutoStream

## Contents

**Functions**

- [`choice`](#choice) - Report the desired choice for the given stream
- [`lock`](#lock) - Get exclusive access to the `AutoStream`

---

## anstream::auto::AutoStream::choice

*Function*

Report the desired choice for the given stream

```rust
fn choice(raw: &S) -> ColorChoice
```



## anstream::auto::AutoStream::lock

*Function*

Get exclusive access to the `AutoStream`

Why?
- Faster performance when writing in a loop
- Avoid other threads interleaving output with the current thread

```rust
fn lock(self: Self) -> AutoStream<std::io::StdoutLock<'static>>
```



