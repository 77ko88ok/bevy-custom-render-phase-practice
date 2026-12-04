**naga > proc > terminator**

# Module: proc::terminator

## Contents

**Functions**

- [`ensure_block_returns`](#ensure_block_returns) - Ensure that the given block has return statements

---

## naga::proc::terminator::ensure_block_returns

*Function*

Ensure that the given block has return statements
at the end of its control flow.

Note: we don't want to blindly append a return statement
to the end, because it may be either redundant or invalid,
e.g. when the user already has returns in if/else branches.

```rust
fn ensure_block_returns(block: & mut crate::Block)
```



