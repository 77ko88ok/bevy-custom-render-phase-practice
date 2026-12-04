**parley > layout > line_break > BreakLines**

# Module: layout::line_break::BreakLines

## Contents

**Functions**

- [`break_next`](#break_next) - Computes the next line in the paragraph. Returns the advance and size
- [`revert_to`](#revert_to) - Reverts the to an externally saved state.

---

## parley::layout::line_break::BreakLines::break_next

*Function*

Computes the next line in the paragraph. Returns the advance and size
(width and height for horizontal layouts) of the line.

```rust
fn break_next(self: & mut Self) -> Option<YieldData>
```



## parley::layout::line_break::BreakLines::revert_to

*Function*

Reverts the to an externally saved state.

```rust
fn revert_to(self: & mut Self, state: BreakerState)
```



