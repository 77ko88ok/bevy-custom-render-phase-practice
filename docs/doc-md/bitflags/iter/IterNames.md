**bitflags > iter > IterNames**

# Module: iter::IterNames

## Contents

**Functions**

- [`remaining`](#remaining) - Get a flags value of any remaining bits that haven't been yielded yet.

---

## bitflags::iter::IterNames::remaining

*Function*

Get a flags value of any remaining bits that haven't been yielded yet.

Once the iterator has finished, this method can be used to
check whether or not there are any bits that didn't correspond
to a contained, defined, named flag remaining.

```rust
fn remaining(self: &Self) -> &B
```



