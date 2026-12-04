**once_cell > sync**

# Module: sync

## Contents

**Structs**

- [`Lazy`](#lazy) - A value which is initialized on the first access.
- [`OnceCell`](#oncecell) - A thread-safe cell which can be written to only once.

---

## once_cell::sync::Lazy

*Struct*

A value which is initialized on the first access.

This type is thread-safe and can be used in statics.

# Example

```
use std::collections::HashMap;

use once_cell::sync::Lazy;

static HASHMAP: Lazy<HashMap<i32, String>> = Lazy::new(|| {
    println!("initializing");
    let mut m = HashMap::new();
    m.insert(13, "Spica".to_string());
    m.insert(74, "Hoyten".to_string());
    m
});

fn main() {
    println!("ready");
    std::thread::spawn(|| {
        println!("{:?}", HASHMAP.get(&13));
    }).join().unwrap();
    println!("{:?}", HASHMAP.get(&74));

    // Prints:
    //   ready
    //   initializing
    //   Some("Spica")
    //   Some("Hoyten")
}
```

**Generic Parameters:**
- T
- F

**Methods:**

- `fn force(this: &Lazy<T, F>) -> &T` - Forces the evaluation of this lazy value and
- `fn force_mut(this: & mut Lazy<T, F>) -> & mut T` - Forces the evaluation of this lazy value and
- `fn get(this: &Lazy<T, F>) -> Option<&T>` - Gets the reference to the result of this lazy value if
- `fn get_mut(this: & mut Lazy<T, F>) -> Option<& mut T>` - Gets the reference to the result of this lazy value if
- `fn new(f: F) -> Lazy<T, F>` - Creates a new lazy value with the given initializing
- `fn into_value(this: Lazy<T, F>) -> Result<T, F>` - Consumes this `Lazy` returning the stored value.

**Traits:** Sync

**Trait Implementations:**

- **Default**
  - `fn default() -> Lazy<T>` - Creates a new lazy value using `Default` as the initializing function.
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut T`
- **Deref**
  - `fn deref(self: &Self) -> &T`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## once_cell::sync::OnceCell

*Struct*

A thread-safe cell which can be written to only once.

`OnceCell` provides `&` references to the contents without RAII guards.

Reading a non-`None` value out of `OnceCell` establishes a
happens-before relationship with a corresponding write. For example, if
thread A initializes the cell with `get_or_init(f)`, and thread B
subsequently reads the result of this call, B also observes all the side
effects of `f`.

# Example
```
use once_cell::sync::OnceCell;

static CELL: OnceCell<String> = OnceCell::new();
assert!(CELL.get().is_none());

std::thread::spawn(|| {
    let value: &String = CELL.get_or_init(|| {
        "Hello, World!".to_string()
    });
    assert_eq!(value, "Hello, World!");
}).join().unwrap();

let value: Option<&String> = CELL.get();
assert!(value.is_some());
assert_eq!(value.unwrap().as_str(), "Hello, World!");
```

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> OnceCell<T>` - Creates a new empty cell.
- `fn with_value(value: T) -> OnceCell<T>` - Creates a new initialized cell.
- `fn get(self: &Self) -> Option<&T>` - Gets the reference to the underlying value.
- `fn wait(self: &Self) -> &T` - Gets the reference to the underlying value, blocking the current
- `fn get_mut(self: & mut Self) -> Option<& mut T>` - Gets the mutable reference to the underlying value.
- `fn get_unchecked(self: &Self) -> &T` - Get the reference to the underlying value, without checking if the
- `fn set(self: &Self, value: T) -> Result<(), T>` - Sets the contents of this cell to `value`.
- `fn try_insert(self: &Self, value: T) -> Result<&T, (&T, T)>` - Like [`set`](Self::set), but also returns a reference to the final cell value.
- `fn get_or_init<F>(self: &Self, f: F) -> &T` - Gets the contents of the cell, initializing it with `f` if the cell
- `fn get_or_try_init<F, E>(self: &Self, f: F) -> Result<&T, E>` - Gets the contents of the cell, initializing it with `f` if
- `fn take(self: & mut Self) -> Option<T>` - Takes the value out of this `OnceCell`, moving it back to an uninitialized state.
- `fn into_inner(self: Self) -> Option<T>` - Consumes the `OnceCell`, returning the wrapped value. Returns

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &OnceCell<T>) -> bool`
- **From**
  - `fn from(value: T) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> OnceCell<T>`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> OnceCell<T>`



