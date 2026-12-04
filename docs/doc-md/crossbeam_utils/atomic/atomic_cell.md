**crossbeam_utils > atomic > atomic_cell**

# Module: atomic::atomic_cell

## Contents

**Structs**

- [`AtomicCell`](#atomiccell) - A thread-safe mutable memory location.

---

## crossbeam_utils::atomic::atomic_cell::AtomicCell

*Struct*

A thread-safe mutable memory location.

This type is equivalent to [`Cell`], except it can also be shared among multiple threads.

Operations on `AtomicCell`s use atomic instructions whenever possible, and synchronize using
global locks otherwise. You can call [`AtomicCell::<T>::is_lock_free()`] to check whether
atomic instructions or locks will be used.

Atomic loads use the [`Acquire`] ordering and atomic stores use the [`Release`] ordering.

[`Cell`]: std::cell::Cell
[`AtomicCell::<T>::is_lock_free()`]: AtomicCell::is_lock_free
[`Acquire`]: std::sync::atomic::Ordering::Acquire
[`Release`]: std::sync::atomic::Ordering::Release

**Generic Parameters:**
- T

**Methods:**

- `fn fetch_add(self: &Self, val: u32) -> u32` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: u32) -> u32` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: u32) -> u32` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: u32) -> u32` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: u32) -> u32` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: u32) -> u32` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: u32) -> u32` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: u32) -> u32` - Compares and sets the minimum of the current value and `val`,
- `fn fetch_add(self: &Self, val: i8) -> i8` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: i8) -> i8` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: i8) -> i8` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: i8) -> i8` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: i8) -> i8` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: i8) -> i8` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: i8) -> i8` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: i8) -> i8` - Compares and sets the minimum of the current value and `val`,
- `fn load(self: &Self) -> T` - Loads a value from the atomic cell.
- `fn fetch_add(self: &Self, val: isize) -> isize` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: isize) -> isize` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: isize) -> isize` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: isize) -> isize` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: isize) -> isize` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: isize) -> isize` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: isize) -> isize` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: isize) -> isize` - Compares and sets the minimum of the current value and `val`,
- `fn fetch_add(self: &Self, val: u128) -> u128` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: u128) -> u128` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: u128) -> u128` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: u128) -> u128` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: u128) -> u128` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: u128) -> u128` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: u128) -> u128` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: u128) -> u128` - Compares and sets the minimum of the current value and `val`,
- `fn fetch_add(self: &Self, val: i32) -> i32` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: i32) -> i32` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: i32) -> i32` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: i32) -> i32` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: i32) -> i32` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: i32) -> i32` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: i32) -> i32` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: i32) -> i32` - Compares and sets the minimum of the current value and `val`,
- `fn fetch_add(self: &Self, val: u16) -> u16` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: u16) -> u16` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: u16) -> u16` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: u16) -> u16` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: u16) -> u16` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: u16) -> u16` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: u16) -> u16` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: u16) -> u16` - Compares and sets the minimum of the current value and `val`,
- `fn fetch_add(self: &Self, val: i128) -> i128` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: i128) -> i128` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: i128) -> i128` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: i128) -> i128` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: i128) -> i128` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: i128) -> i128` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: i128) -> i128` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: i128) -> i128` - Compares and sets the minimum of the current value and `val`,
- `fn take(self: &Self) -> T` - Takes the value of the atomic cell, leaving `Default::default()` in its place.
- `fn fetch_add(self: &Self, val: u64) -> u64` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: u64) -> u64` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: u64) -> u64` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: u64) -> u64` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: u64) -> u64` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: u64) -> u64` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: u64) -> u64` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: u64) -> u64` - Compares and sets the minimum of the current value and `val`,
- `fn fetch_and(self: &Self, val: bool) -> bool` - Applies logical "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: bool) -> bool` - Applies logical "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: bool) -> bool` - Applies logical "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: bool) -> bool` - Applies logical "xor" to the current value and returns the previous value.
- `fn new(val: T) -> AtomicCell<T>` - Creates a new atomic cell initialized with `val`.
- `fn into_inner(self: Self) -> T` - Consumes the atomic and returns the contained value.
- `fn is_lock_free() -> bool` - Returns `true` if operations on values of this type are lock-free.
- `fn store(self: &Self, val: T)` - Stores `val` into the atomic cell.
- `fn swap(self: &Self, val: T) -> T` - Stores `val` into the atomic cell and returns the previous value.
- `fn as_ptr(self: &Self) -> *mut T` - Returns a raw pointer to the underlying data in this atomic cell.
- `fn fetch_add(self: &Self, val: i16) -> i16` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: i16) -> i16` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: i16) -> i16` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: i16) -> i16` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: i16) -> i16` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: i16) -> i16` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: i16) -> i16` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: i16) -> i16` - Compares and sets the minimum of the current value and `val`,
- `fn fetch_add(self: &Self, val: u8) -> u8` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: u8) -> u8` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: u8) -> u8` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: u8) -> u8` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: u8) -> u8` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: u8) -> u8` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: u8) -> u8` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: u8) -> u8` - Compares and sets the minimum of the current value and `val`,
- `fn compare_and_swap(self: &Self, current: T, new: T) -> T` - If the current value equals `current`, stores `new` into the atomic cell.
- `fn compare_exchange(self: &Self, current: T, new: T) -> Result<T, T>` - If the current value equals `current`, stores `new` into the atomic cell.
- `fn fetch_update<F>(self: &Self, f: F) -> Result<T, T>` - Fetches the value, and applies a function to it that returns an optional
- `fn fetch_add(self: &Self, val: usize) -> usize` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: usize) -> usize` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: usize) -> usize` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: usize) -> usize` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: usize) -> usize` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: usize) -> usize` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: usize) -> usize` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: usize) -> usize` - Compares and sets the minimum of the current value and `val`,
- `fn fetch_add(self: &Self, val: i64) -> i64` - Increments the current value by `val` and returns the previous value.
- `fn fetch_sub(self: &Self, val: i64) -> i64` - Decrements the current value by `val` and returns the previous value.
- `fn fetch_and(self: &Self, val: i64) -> i64` - Applies bitwise "and" to the current value and returns the previous value.
- `fn fetch_nand(self: &Self, val: i64) -> i64` - Applies bitwise "nand" to the current value and returns the previous value.
- `fn fetch_or(self: &Self, val: i64) -> i64` - Applies bitwise "or" to the current value and returns the previous value.
- `fn fetch_xor(self: &Self, val: i64) -> i64` - Applies bitwise "xor" to the current value and returns the previous value.
- `fn fetch_max(self: &Self, val: i64) -> i64` - Compares and sets the maximum of the current value and `val`,
- `fn fetch_min(self: &Self, val: i64) -> i64` - Compares and sets the minimum of the current value and `val`,

**Traits:** Sync, Send

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(val: T) -> AtomicCell<T>`
- **Default**
  - `fn default() -> AtomicCell<T>`



