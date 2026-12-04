**rodio > source > position > TrackPosition**

# Module: source::position::TrackPosition

## Contents

**Functions**

- [`get_pos`](#get_pos) - Returns the position of the underlying source relative to its start.

---

## rodio::source::position::TrackPosition::get_pos

*Function*

Returns the position of the underlying source relative to its start.

If a speedup and or delay is applied after applying a
[`Source::track_position`] it will not be reflected in the position
returned by [`get_pos`](TrackPosition::get_pos).

This can get confusing when using [`get_pos()`](TrackPosition::get_pos)
together with [`Source::try_seek()`] as the the latter does take all
speedup's and delay's into account. Its recommended therefore to apply
track_position after speedup's and delay's.

```rust
fn get_pos(self: &Self) -> Duration
```



