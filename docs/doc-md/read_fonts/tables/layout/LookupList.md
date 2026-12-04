**read_fonts > tables > layout > LookupList**

# Module: tables::layout::LookupList

## Contents

**Functions**

- [`lookup_offsets`](#lookup_offsets) - Array of offsets to Lookup tables, from beginning of LookupList

---

## read_fonts::tables::layout::LookupList::lookup_offsets

*Function*

Array of offsets to Lookup tables, from beginning of LookupList
— zero based (first lookup is Lookup index = 0)

```rust
fn lookup_offsets(self: &Self) -> &'a [BigEndian<Offset16>]
```



