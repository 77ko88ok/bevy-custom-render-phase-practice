**regex_automata > util > look > Look**

# Module: util::look::Look

## Contents

**Functions**

- [`from_repr`](#from_repr) - Given the underlying representation of a `Look` value, return the

---

## regex_automata::util::look::Look::from_repr

*Function*

Given the underlying representation of a `Look` value, return the
corresponding `Look` value if the representation is valid. Otherwise
`None` is returned.

```rust
fn from_repr(repr: u32) -> Option<Look>
```



