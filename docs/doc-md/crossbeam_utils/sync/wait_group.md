**crossbeam_utils > sync > wait_group**

# Module: sync::wait_group

## Contents

**Structs**

- [`WaitGroup`](#waitgroup) - Enables threads to synchronize the beginning or end of some computation.

---

## crossbeam_utils::sync::wait_group::WaitGroup

*Struct*

Enables threads to synchronize the beginning or end of some computation.

# Wait groups vs barriers

`WaitGroup` is very similar to [`Barrier`], but there are a few differences:

* [`Barrier`] needs to know the number of threads at construction, while `WaitGroup` is cloned to
  register more threads.

* A [`Barrier`] can be reused even after all threads have synchronized, while a `WaitGroup`
  synchronizes threads only once.

* All threads wait for others to reach the [`Barrier`]. With `WaitGroup`, each thread can choose
  to either wait for other threads or to continue without blocking.

# Examples

```
use crossbeam_utils::sync::WaitGroup;
use std::thread;

// Create a new wait group.
let wg = WaitGroup::new();

for _ in 0..4 {
    // Create another reference to the wait group.
    let wg = wg.clone();

    thread::spawn(move || {
        // Do some work.

        // Drop the reference to the wait group.
        drop(wg);
    });
}

// Block until all threads have finished their work.
wg.wait();
# std::thread::sleep(std::time::Duration::from_millis(500)); // wait for background threads closed: https://github.com/rust-lang/miri/issues/1371
```

[`Barrier`]: std::sync::Barrier

**Methods:**

- `fn new() -> Self` - Creates a new wait group and returns the single reference to it.
- `fn wait(self: Self)` - Drops this reference and waits until all other references are dropped.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Default**
  - `fn default() -> Self`



