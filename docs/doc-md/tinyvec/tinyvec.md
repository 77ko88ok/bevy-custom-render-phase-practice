**tinyvec**

# Module: tinyvec

## Contents

**Macros**

- [`array_vec`](#array_vec) - Helper to make an `ArrayVec`.
- [`tiny_vec`](#tiny_vec) - Helper to make a `TinyVec`.

---

## tinyvec::array_vec

*Declarative Macro*

Helper to make an `ArrayVec`.

You specify the backing array type, and optionally give all the elements you
want to initially place into the array.

```rust
use tinyvec::*;

// The backing array type can be specified in the macro call
let empty_av = array_vec!([u8; 16]);
let some_ints = array_vec!([i32; 4] => 1, 2, 3);

// Or left to inference
let empty_av: ArrayVec<[u8; 10]> = array_vec!();
let some_ints: ArrayVec<[u8; 10]> = array_vec!(5, 6, 7, 8);
```

```rust
macro_rules! array_vec {
    ($array_type:ty => $($elem:expr),* $(,)?) => { ... };
    ($array_type:ty) => { ... };
    ($($elem:expr),*) => { ... };
    ($elem:expr; $n:expr) => { ... };
    () => { ... };
}
```



## tinyvec::tiny_vec

*Declarative Macro*

Helper to make a `TinyVec`.

You specify the backing array type, and optionally give all the elements you
want to initially place into the array.

```rust
use tinyvec::*;

// The backing array type can be specified in the macro call
let empty_tv = tiny_vec!([u8; 16]);
let some_ints = tiny_vec!([i32; 4] => 1, 2, 3);
let many_ints = tiny_vec!([i32; 4] => 1, 2, 3, 4, 5, 6, 7, 8, 9, 10);

// Or left to inference
let empty_tv: TinyVec<[u8; 16]> = tiny_vec!();
let some_ints: TinyVec<[i32; 4]> = tiny_vec!(1, 2, 3);
let many_ints: TinyVec<[i32; 4]> = tiny_vec!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10);
```

```rust
macro_rules! tiny_vec {
    ($array_type:ty => $($elem:expr),* $(,)?) => { ... };
    ($array_type:ty) => { ... };
    ($($elem:expr),*) => { ... };
    ($elem:expr; $n:expr) => { ... };
    () => { ... };
}
```



