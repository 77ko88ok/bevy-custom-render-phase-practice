**futures_util > future > maybe_done > MaybeDone**

# Module: future::maybe_done::MaybeDone

## Contents

**Functions**

- [`take_output`](#take_output) - Attempt to take the output of a `MaybeDone` without driving it

---

## futures_util::future::maybe_done::MaybeDone::take_output

*Function*

Attempt to take the output of a `MaybeDone` without driving it
towards completion.

```rust
fn take_output(self: Pin<& mut Self>) -> Option<<Fut as >::Output>
```



