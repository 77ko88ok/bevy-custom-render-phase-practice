**itertools > adaptors > coalesce**

# Module: adaptors::coalesce

## Contents

**Structs**

- [`CoalesceBy`](#coalesceby)
- [`DedupEq`](#dedupeq)
- [`DedupPred2CoalescePred`](#deduppred2coalescepred)
- [`DedupPredWithCount2CoalescePred`](#deduppredwithcount2coalescepred)
- [`NoCount`](#nocount)
- [`WithCount`](#withcount)

**Traits**

- [`CoalescePredicate`](#coalescepredicate)
- [`CountItem`](#countitem)
- [`DedupPredicate`](#deduppredicate)

**Type Aliases**

- [`Coalesce`](#coalesce) - An iterator adaptor that may join together adjacent elements.
- [`Dedup`](#dedup) - An iterator adaptor that removes repeated duplicates.
- [`DedupBy`](#dedupby) - An iterator adaptor that removes repeated duplicates, determining equality using a comparison function.
- [`DedupByWithCount`](#dedupbywithcount) - An iterator adaptor that removes repeated duplicates, while keeping a count of how many
- [`DedupWithCount`](#dedupwithcount) - An iterator adaptor that removes repeated duplicates, while keeping a count of how many

---

## itertools::adaptors::coalesce::Coalesce

*Type Alias*: `CoalesceBy<I, F, NoCount>`

An iterator adaptor that may join together adjacent elements.

See [`.coalesce()`](crate::Itertools::coalesce) for more information.



## itertools::adaptors::coalesce::CoalesceBy

*Struct*

**Generic Parameters:**
- I
- F
- C



## itertools::adaptors::coalesce::CoalescePredicate

*Trait*

**Methods:**

- `coalesce_pair`



## itertools::adaptors::coalesce::CountItem

*Trait*

**Methods:**

- `CItem`
- `new`



## itertools::adaptors::coalesce::Dedup

*Type Alias*: `DedupBy<I, DedupEq>`

An iterator adaptor that removes repeated duplicates.

See [`.dedup()`](crate::Itertools::dedup) for more information.



## itertools::adaptors::coalesce::DedupBy

*Type Alias*: `CoalesceBy<I, DedupPred2CoalescePred<Pred>, NoCount>`

An iterator adaptor that removes repeated duplicates, determining equality using a comparison function.

See [`.dedup_by()`](crate::Itertools::dedup_by) or [`.dedup()`](crate::Itertools::dedup) for more information.



## itertools::adaptors::coalesce::DedupByWithCount

*Type Alias*: `CoalesceBy<I, DedupPredWithCount2CoalescePred<Pred>, WithCount>`

An iterator adaptor that removes repeated duplicates, while keeping a count of how many
repeated elements were present. This will determine equality using a comparison function.

See [`.dedup_by_with_count()`](crate::Itertools::dedup_by_with_count) or
[`.dedup_with_count()`](crate::Itertools::dedup_with_count) for more information.



## itertools::adaptors::coalesce::DedupEq

*Struct*

**Unit Struct**



## itertools::adaptors::coalesce::DedupPred2CoalescePred

*Struct*

**Generic Parameters:**
- DP

**Tuple Struct**: `()`



## itertools::adaptors::coalesce::DedupPredWithCount2CoalescePred

*Struct*

**Generic Parameters:**
- DP

**Tuple Struct**: `()`



## itertools::adaptors::coalesce::DedupPredicate

*Trait*

**Methods:**

- `dedup_pair`



## itertools::adaptors::coalesce::DedupWithCount

*Type Alias*: `DedupByWithCount<I, DedupEq>`

An iterator adaptor that removes repeated duplicates, while keeping a count of how many
repeated elements were present.

See [`.dedup_with_count()`](crate::Itertools::dedup_with_count) for more information.



## itertools::adaptors::coalesce::NoCount

*Struct*

**Unit Struct**



## itertools::adaptors::coalesce::WithCount

*Struct*

**Unit Struct**



