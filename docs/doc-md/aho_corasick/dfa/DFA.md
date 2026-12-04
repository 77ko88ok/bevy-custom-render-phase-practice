**aho_corasick > dfa > DFA**

# Module: dfa::DFA

## Contents

**Functions**

- [`new`](#new) - Create a new Aho-Corasick DFA using the default configuration.

---

## aho_corasick::dfa::DFA::new

*Function*

Create a new Aho-Corasick DFA using the default configuration.

Use a [`Builder`] if you want to change the configuration.

```rust
fn new<I, P>(patterns: I) -> Result<DFA, BuildError>
```



