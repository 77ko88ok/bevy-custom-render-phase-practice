**litemap > store**

# Module: store

## Contents

**Traits**

- [`Store`](#store) - Trait to enable pluggable backends for [`LiteMap`].
- [`StoreBulkMut`](#storebulkmut)
- [`StoreConstEmpty`](#storeconstempty) - Trait to enable const construction of empty store.
- [`StoreFromIterable`](#storefromiterable)
- [`StoreFromIterator`](#storefromiterator) - A store that can be built from a tuple iterator.
- [`StoreIntoIterator`](#storeintoiterator)
- [`StoreIterable`](#storeiterable) - Iterator methods for the [`LiteMap`] store.
- [`StoreIterableMut`](#storeiterablemut)
- [`StoreMut`](#storemut)
- [`StoreSlice`](#storeslice)

---

## litemap::store::Store

*Trait*

Trait to enable pluggable backends for [`LiteMap`].

Some methods have default implementations provided for convenience; however, it is generally
better to implement all methods that your data store supports.

**Methods:**

- `lm_len`: Returns the number of elements in the store.
- `lm_is_empty`: Returns whether the store is empty (contains 0 elements).
- `lm_get`: Gets a key/value pair at the specified index.
- `lm_last`: Gets the last element in the store, or `None` if the store is empty.
- `lm_binary_search_by`: Searches the store for a particular element with a comparator function.



## litemap::store::StoreBulkMut

*Trait*

**Methods:**

- `lm_retain`: Retains items satisfying a predicate in this store.
- `lm_extend`: Extends this store with items from an iterator.



## litemap::store::StoreConstEmpty

*Trait*

Trait to enable const construction of empty store.

**Methods:**

- `EMPTY`: An empty store



## litemap::store::StoreFromIterable

*Trait*

**Methods:**

- `lm_sort_from_iter`: Create a sorted store from `iter`.



## litemap::store::StoreFromIterator

*Trait*

A store that can be built from a tuple iterator.



## litemap::store::StoreIntoIterator

*Trait*

**Methods:**

- `KeyValueIntoIter`
- `lm_into_iter`: Returns an iterator that moves every item from this store.
- `lm_extend_end`: Adds items from another store to the end of this store.
- `lm_extend_start`: Adds items from another store to the beginning of this store.



## litemap::store::StoreIterable

*Trait*

Iterator methods for the [`LiteMap`] store.

**Methods:**

- `KeyValueIter`
- `lm_iter`: Returns an iterator over key/value pairs.



## litemap::store::StoreIterableMut

*Trait*

**Methods:**

- `KeyValueIterMut`
- `lm_iter_mut`: Returns an iterator over key/value pairs, with a mutable value.



## litemap::store::StoreMut

*Trait*

**Methods:**

- `lm_with_capacity`: Creates a new store with the specified capacity hint.
- `lm_reserve`: Reserves additional capacity in the store.
- `lm_get_mut`: Gets a key/value pair at the specified index, with a mutable value.
- `lm_push`: Pushes one additional item onto the store.
- `lm_insert`: Inserts an item at a specific index in the store.
- `lm_remove`: Removes an item at a specific index in the store.
- `lm_clear`: Removes all items from the store.



## litemap::store::StoreSlice

*Trait*

**Methods:**

- `Slice`
- `lm_get_range`



