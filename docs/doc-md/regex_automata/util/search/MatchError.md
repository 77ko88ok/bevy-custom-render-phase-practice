**regex_automata > util > search > MatchError**

# Module: util::search::MatchError

## Contents

**Functions**

- [`gave_up`](#gave_up) - Create a new "gave up" error. The given `offset` corresponds to the
- [`quit`](#quit) - Create a new "quit" error. The given `byte` corresponds to the value

---

## regex_automata::util::search::MatchError::gave_up

*Function*

Create a new "gave up" error. The given `offset` corresponds to the
location in the haystack at which the search gave up.

This is the same as calling `MatchError::new` with a
[`MatchErrorKind::GaveUp`] kind.

```rust
fn gave_up(offset: usize) -> MatchError
```



## regex_automata::util::search::MatchError::quit

*Function*

Create a new "quit" error. The given `byte` corresponds to the value
that tripped a search's quit condition, and `offset` corresponds to the
location in the haystack at which the search quit.

This is the same as calling `MatchError::new` with a
[`MatchErrorKind::Quit`] kind.

```rust
fn quit(byte: u8, offset: usize) -> MatchError
```



