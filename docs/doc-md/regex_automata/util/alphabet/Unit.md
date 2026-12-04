**regex_automata > util > alphabet > Unit**

# Module: util::alphabet::Unit

## Contents

**Functions**

- [`eoi`](#eoi) - Create a new "end of input" haystack unit.

---

## regex_automata::util::alphabet::Unit::eoi

*Function*

Create a new "end of input" haystack unit.

The value given is the sentinel value used by this unit to represent
the "end of input." The value should be the total number of equivalence
classes in the corresponding alphabet. Its maximum value is `256`,
which occurs when every byte is its own equivalence class.

# Panics

This panics when `num_byte_equiv_classes` is greater than `256`.

```rust
fn eoi(num_byte_equiv_classes: usize) -> Unit
```



