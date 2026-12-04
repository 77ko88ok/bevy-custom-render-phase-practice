**bevy_tasks > iter**

# Module: iter

## Contents

**Traits**

- [`ParallelIterator`](#paralleliterator) - [`ParallelIterator`] closely emulates the `std::iter::Iterator`

---

## bevy_tasks::iter::ParallelIterator

*Trait*

[`ParallelIterator`] closely emulates the `std::iter::Iterator`
interface. However, it uses `bevy_task` to compute batches in parallel.

Note that the overhead of [`ParallelIterator`] is high relative to some
workloads. In particular, if the batch size is too small or task being
run in parallel is inexpensive, *a [`ParallelIterator`] could take longer
than a normal [`Iterator`]*. Therefore, you should profile your code before
using [`ParallelIterator`].

**Methods:**

- `next_batch`: Returns the next batch of items for processing.
- `size_hint`: Returns the bounds on the remaining number of items in the
- `count`: Consumes the parallel iterator and returns the number of items.
- `last`: Consumes the parallel iterator and returns the last item.
- `nth`: Consumes the parallel iterator and returns the nth item.
- `chain`: Takes two parallel iterators and returns a parallel iterators over
- `map`: Takes a closure and creates a parallel iterator which calls that
- `for_each`: Calls a closure on each item of a parallel iterator.
- `filter`: Creates a parallel iterator which uses a closure to determine
- `filter_map`: Creates a parallel iterator that both filters and maps.
- `flat_map`: Creates a parallel iterator that works like map, but flattens
- `flatten`: Creates a parallel iterator that flattens nested structure.
- `fuse`: Creates a parallel iterator which ends after the first None.
- `inspect`: Does something with each item of a parallel iterator, passing
- `by_ref`: Borrows a parallel iterator, rather than consuming it.
- `collect`: Transforms a parallel iterator into a collection.
- `partition`: Consumes a parallel iterator, creating two collections from it.
- `fold`: Repeatedly applies a function to items of each batch of a parallel
- `all`: Tests if every element of the parallel iterator matches a predicate.
- `any`: Tests if any element of the parallel iterator matches a predicate.
- `position`: Searches for an element in a parallel iterator, returning its index.
- `max`: Returns the maximum item of a parallel iterator.
- `min`: Returns the minimum item of a parallel iterator.
- `max_by_key`: Returns the item that gives the maximum value from the specified function.
- `max_by`: Returns the item that gives the maximum value with respect to the specified comparison
- `min_by_key`: Returns the item that gives the minimum value from the specified function.
- `min_by`: Returns the item that gives the minimum value with respect to the specified comparison
- `copied`: Creates a parallel iterator which copies all of its items.
- `cloned`: Creates a parallel iterator which clones all of its items.
- `cycle`: Repeats a parallel iterator endlessly.
- `sum`: Sums the items of a parallel iterator.
- `product`: Multiplies all the items of a parallel iterator.



