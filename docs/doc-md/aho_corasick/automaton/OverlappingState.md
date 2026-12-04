**aho_corasick > automaton > OverlappingState**

# Module: automaton::OverlappingState

## Contents

**Functions**

- [`get_match`](#get_match) - Return the match result of the most recent search to execute with this
- [`start`](#start) - Create a new overlapping state that begins at the start state.

---

## aho_corasick::automaton::OverlappingState::get_match

*Function*

Return the match result of the most recent search to execute with this
state.

Every search will clear this result automatically, such that if no
match is found, this will always correctly report `None`.

```rust
fn get_match(self: &Self) -> Option<Match>
```



## aho_corasick::automaton::OverlappingState::start

*Function*

Create a new overlapping state that begins at the start state.

```rust
fn start() -> OverlappingState
```



