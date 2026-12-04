**regex_automata > dfa > automaton > OverlappingState**

# Module: dfa::automaton::OverlappingState

## Contents

**Functions**

- [`get_match`](#get_match) - Return the match result of the most recent search to execute with this
- [`start`](#start) - Create a new overlapping state that begins at the start state of any

---

## regex_automata::dfa::automaton::OverlappingState::get_match

*Function*

Return the match result of the most recent search to execute with this
state.

A searches will clear this result automatically, such that if no
match is found, this will correctly report `None`.

```rust
fn get_match(self: &Self) -> Option<HalfMatch>
```



## regex_automata::dfa::automaton::OverlappingState::start

*Function*

Create a new overlapping state that begins at the start state of any
automaton.

```rust
fn start() -> OverlappingState
```



