**futures_util > future > try_maybe_done > TryMaybeDone**

# Module: future::try_maybe_done::TryMaybeDone

## Contents

**Functions**

- [`take_output`](#take_output) - Attempt to take the output of a `TryMaybeDone` without driving it

---

## futures_util::future::try_maybe_done::TryMaybeDone::take_output

*Function*

Attempt to take the output of a `TryMaybeDone` without driving it
towards completion.

```rust
fn take_output(self: Pin<& mut Self>) -> Option<<Fut as >::Ok>
```



