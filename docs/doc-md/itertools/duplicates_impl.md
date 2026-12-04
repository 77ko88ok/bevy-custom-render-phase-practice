**itertools > duplicates_impl**

# Module: duplicates_impl

## Contents

**Type Aliases**

- [`Duplicates`](#duplicates) - An iterator adapter to filter out duplicate elements.
- [`DuplicatesBy`](#duplicatesby) - An iterator adapter to filter for duplicate elements.

---

## itertools::duplicates_impl::Duplicates

*Type Alias*: `private::DuplicatesBy<I, <I as Iterator>::Item, private::ById>`

An iterator adapter to filter out duplicate elements.

See [`.duplicates()`](crate::Itertools::duplicates) for more information.



## itertools::duplicates_impl::DuplicatesBy

*Type Alias*: `private::DuplicatesBy<I, V, private::ByFn<F>>`

An iterator adapter to filter for duplicate elements.

See [`.duplicates_by()`](crate::Itertools::duplicates_by) for more information.



