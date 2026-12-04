# itertools

Extra iterator adaptors, functions and macros.

To extend [`Iterator`] with methods in this crate, import
the [`Itertools`] trait:

```
# #[allow(unused_imports)]
use itertools::Itertools;
```

Now, new methods like [`interleave`](Itertools::interleave)
are available on all iterators:

```
use itertools::Itertools;

let it = (1..3).interleave(vec![-1, -2]);
itertools::assert_equal(it, vec![1, -1, 2, -2]);
```

Most iterator methods are also provided as functions (with the benefit
that they convert parameters using [`IntoIterator`]):

```
use itertools::interleave;

for elt in interleave(&[1, 2, 3], &[2, 3, 4]) {
    /* loop body */
    # let _ = elt;
}
```

## Crate Features

- `use_std`
  - Enabled by default.
  - Disable to compile itertools using `#![no_std]`. This disables
    any item that depend on allocations (see the `use_alloc` feature)
    and hash maps (like `unique`, `counts`, `into_grouping_map` and more).
- `use_alloc`
  - Enabled by default.
  - Enables any item that depend on allocations (like `chunk_by`,
    `kmerge`, `join` and many more).

## Rust Version

This version of itertools requires Rust 1.63.0 or later.

## Modules

### [`itertools`](itertools.md)

*1 enum, 1 trait, 2 modules, 3 functions, 3 macros*

### [`adaptors`](adaptors.md)

*1 trait, 2 functions, 24 structs*

### [`adaptors::coalesce`](adaptors/coalesce.md)

*3 traits, 5 type aliases, 6 structs*

### [`adaptors::map`](adaptors/map.md)

*1 trait, 2 type aliases, 3 structs*

### [`adaptors::multi_product`](adaptors/multi_product.md)

*1 struct*

### [`combinations`](combinations.md)

*1 struct, 1 trait, 2 type aliases*

### [`combinations_with_replacement`](combinations_with_replacement.md)

*1 struct*

### [`concat_impl`](concat_impl.md)

*1 function*

### [`cons_tuples_impl`](cons_tuples_impl.md)

*1 function, 1 struct, 1 type alias*

### [`diff`](diff.md)

*1 enum, 1 function*

### [`duplicates_impl`](duplicates_impl.md)

*2 type aliases*

### [`duplicates_impl::private`](duplicates_impl/private.md)

*2 traits, 5 structs*

### [`either_or_both`](either_or_both.md)

*1 enum*

### [`either_or_both::EitherOrBoth`](either_or_both/EitherOrBoth.md)

*3 functions*

### [`exactly_one_err`](exactly_one_err.md)

*1 struct*

### [`flatten_ok`](flatten_ok.md)

*1 struct*

### [`format`](format.md)

*2 structs*

### [`groupbylazy`](groupbylazy.md)

*1 type alias, 6 structs*

### [`grouping_map`](grouping_map.md)

*1 type alias, 2 structs*

### [`grouping_map::GroupingMap`](grouping_map/GroupingMap.md)

*2 functions*

### [`intersperse`](intersperse.md)

*1 trait, 1 type alias, 2 structs*

### [`iter_index`](iter_index.md)

*1 trait*

### [`iter_index::private_iter_index`](iter_index/private_iter_index.md)

*1 trait*

### [`kmerge_impl`](kmerge_impl.md)

*1 trait, 1 type alias, 2 functions, 2 structs*

### [`lazy_buffer`](lazy_buffer.md)

*1 struct*

### [`merge_join`](merge_join.md)

*2 functions, 2 traits, 2 type aliases, 3 structs*

### [`minmax`](minmax.md)

*1 enum*

### [`multipeek_impl`](multipeek_impl.md)

*1 function, 1 struct*

### [`pad_tail`](pad_tail.md)

*1 struct*

### [`peek_nth`](peek_nth.md)

*1 function, 1 struct*

### [`peeking_take_while`](peeking_take_while.md)

*1 struct, 1 trait*

### [`permutations`](permutations.md)

*1 struct*

### [`powerset`](powerset.md)

*1 struct*

### [`process_results_impl`](process_results_impl.md)

*1 function, 1 struct*

### [`put_back_n_impl`](put_back_n_impl.md)

*1 function, 1 struct*

### [`rciter_impl`](rciter_impl.md)

*1 function, 1 struct*

### [`repeatn`](repeatn.md)

*1 function, 1 struct*

### [`sources`](sources.md)

*2 functions, 2 structs*

### [`take_while_inclusive`](take_while_inclusive.md)

*1 struct*

### [`tee`](tee.md)

*1 struct*

### [`tuple_impl`](tuple_impl.md)

*2 traits, 4 structs*

### [`tuple_impl::Tuples`](tuple_impl/Tuples.md)

*1 function*

### [`unique_impl`](unique_impl.md)

*2 structs*

### [`unziptuple`](unziptuple.md)

*1 function, 1 trait*

### [`with_position`](with_position.md)

*1 enum, 1 struct*

### [`zip_eq_impl`](zip_eq_impl.md)

*1 function, 1 struct*

### [`zip_longest`](zip_longest.md)

*1 struct*

### [`ziptuple`](ziptuple.md)

*1 function, 1 struct*

