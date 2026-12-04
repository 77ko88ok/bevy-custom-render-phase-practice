**rodio > source > pausable > Pausable**

# Module: source::pausable::Pausable

## Contents

**Functions**

- [`inner`](#inner) - Returns a reference to the inner source.
- [`set_paused`](#set_paused) - Sets whether the filter applies.

---

## rodio::source::pausable::Pausable::inner

*Function*

Returns a reference to the inner source.

```rust
fn inner(self: &Self) -> &I
```



## rodio::source::pausable::Pausable::set_paused

*Function*

Sets whether the filter applies.

If set to true, the inner sound stops playing and no samples are processed from it.

```rust
fn set_paused(self: & mut Self, paused: bool)
```



