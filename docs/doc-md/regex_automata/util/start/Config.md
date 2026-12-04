**regex_automata > util > start > Config**

# Module: util::start::Config

## Contents

**Functions**

- [`anchored`](#anchored) - Set the anchored mode of a search.
- [`look_behind`](#look_behind) - Set the look-behind byte at the start of a search.

---

## regex_automata::util::start::Config::anchored

*Function*

Set the anchored mode of a search.

The default is an unanchored search.

```rust
fn anchored(self: Self, mode: Anchored) -> Config
```



## regex_automata::util::start::Config::look_behind

*Function*

Set the look-behind byte at the start of a search.

Unless the search is intended to logically start at the beginning of a
haystack, this should _always_ be set to the byte immediately preceding
the start of the search. If no look-behind byte is set, then the start
configuration will assume it is at the beginning of the haystack. For
example, the anchor `^` will match.

The default is that no look-behind byte is set.

```rust
fn look_behind(self: Self, byte: Option<u8>) -> Config
```



