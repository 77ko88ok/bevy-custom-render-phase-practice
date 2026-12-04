**regex_automata > hybrid > id > LazyStateID**

# Module: hybrid::id::LazyStateID

## Contents

**Functions**

- [`is_tagged`](#is_tagged) - Return true if and only if this lazy state ID is tagged.

---

## regex_automata::hybrid::id::LazyStateID::is_tagged

*Function*

Return true if and only if this lazy state ID is tagged.

When a lazy state ID is tagged, then one can conclude that it is one
of a match, start, dead, quit or unknown state.

```rust
fn is_tagged(self: &Self) -> bool
```



