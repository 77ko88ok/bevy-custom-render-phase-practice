**async_task > runnable**

# Module: runnable

## Contents

**Structs**

- [`Builder`](#builder) - A builder that creates a new task.
- [`Runnable`](#runnable) - A handle to a runnable task.
- [`ScheduleInfo`](#scheduleinfo) - Extra scheduling information that can be passed to the scheduling function.
- [`WithInfo`](#withinfo) - Pass a scheduling function with more scheduling information - a.k.a.

**Functions**

- [`spawn`](#spawn) - Creates a new task.
- [`spawn_local`](#spawn_local) - Creates a new thread-local task.
- [`spawn_unchecked`](#spawn_unchecked) - Creates a new task without [`Send`], [`Sync`], and `'static` bounds.

**Traits**

- [`Schedule`](#schedule) - The trait for scheduling functions.

---

## async_task::runnable::Builder

*Struct*

A builder that creates a new task.

**Generic Parameters:**
- M

**Methods:**

- `fn new() -> Builder<()>` - Creates a new task builder.
- `fn metadata<M>(self: Self, metadata: M) -> Builder<M>` - Adds metadata to the task.
- `fn propagate_panic(self: Self, propagate_panic: bool) -> Builder<M>` - Propagates panics that occur in the task.
- `fn spawn<F, Fut, S>(self: Self, future: F, schedule: S) -> (Runnable<M>, Task<<Fut as >::Output, M>)` - Creates a new task.
- `fn spawn_local<F, Fut, S>(self: Self, future: F, schedule: S) -> (Runnable<M>, Task<<Fut as >::Output, M>)` - Creates a new thread-local task.
- `fn spawn_unchecked<'a, F, Fut, S>(self: Self, future: F, schedule: S) -> (Runnable<M>, Task<<Fut as >::Output, M>)` - Creates a new task without [`Send`], [`Sync`], and `'static` bounds.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_task::runnable::Runnable

*Struct*

A handle to a runnable task.

Every spawned task has a single [`Runnable`] handle, which only exists when the task is
scheduled for running.

Method [`run()`][`Runnable::run()`] polls the task's future once. Then, the [`Runnable`]
vanishes and only reappears when its [`Waker`] wakes the task, thus scheduling it to be run
again.

Dropping a [`Runnable`] cancels the task, which means its future won't be polled again, and
awaiting the [`Task`] after that will result in a panic.

# Examples

```
use async_task::Runnable;
use once_cell::sync::Lazy;
use std::{panic, thread};

// A simple executor.
static QUEUE: Lazy<flume::Sender<Runnable>> = Lazy::new(|| {
    let (sender, receiver) = flume::unbounded::<Runnable>();
    thread::spawn(|| {
        for runnable in receiver {
            let _ignore_panic = panic::catch_unwind(|| runnable.run());
        }
    });
    sender
});

// Create a task with a simple future.
let schedule = |runnable| QUEUE.send(runnable).unwrap();
let (runnable, task) = async_task::spawn(async { 1 + 2 }, schedule);

// Schedule the task and await its output.
runnable.schedule();
assert_eq!(smol::future::block_on(task), 3);
```

**Generic Parameters:**
- M

**Methods:**

- `fn metadata(self: &Self) -> &M` - Get the metadata associated with this task.
- `fn schedule(self: Self)` - Schedules the task.
- `fn run(self: Self) -> bool` - Runs the task by polling its future.
- `fn waker(self: &Self) -> Waker` - Returns a waker associated with this task.
- `fn into_raw(self: Self) -> NonNull<()>` - Converts this task into a raw pointer.
- `fn from_raw(ptr: NonNull<()>) -> Self` - Converts a raw pointer into a Runnable.

**Traits:** Sync, Send

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`



## async_task::runnable::Schedule

*Trait*

The trait for scheduling functions.

**Methods:**

- `schedule`: The actual scheduling procedure.



## async_task::runnable::ScheduleInfo

*Struct*

Extra scheduling information that can be passed to the scheduling function.

The data source of this struct is directly from the actual implementation
of the crate itself, different from [`Runnable`]'s metadata, which is
managed by the caller.

# Examples

```
use async_task::{Runnable, ScheduleInfo, WithInfo};
use std::sync::{Arc, Mutex};

// The future inside the task.
let future = async {
    println!("Hello, world!");
};

// If the task gets woken up while running, it will be sent into this channel.
let (s, r) = flume::unbounded();
// Otherwise, it will be placed into this slot.
let lifo_slot = Arc::new(Mutex::new(None));
let schedule = move |runnable: Runnable, info: ScheduleInfo| {
    if info.woken_while_running {
        s.send(runnable).unwrap()
    } else {
        let last = lifo_slot.lock().unwrap().replace(runnable);
        if let Some(last) = last {
            s.send(last).unwrap()
        }
    }
};

// Create the actual scheduler to be spawned with some future.
let scheduler = WithInfo(schedule);
// Create a task with the future and the scheduler.
let (runnable, task) = async_task::spawn(future, scheduler);
```

**Fields:**
- `woken_while_running: bool` - Indicates whether the task gets woken up while running.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## async_task::runnable::WithInfo

*Struct*

Pass a scheduling function with more scheduling information - a.k.a.
[`ScheduleInfo`].

Sometimes, it's useful to pass the runnable's state directly to the
scheduling function, such as whether it's woken up while running. The
scheduler can thus use the information to determine its scheduling
strategy.

The data source of [`ScheduleInfo`] is directly from the actual
implementation of the crate itself, different from [`Runnable`]'s metadata,
which is managed by the caller.

# Examples

```
use async_task::{ScheduleInfo, WithInfo};
use std::sync::{Arc, Mutex};

// The future inside the task.
let future = async {
    println!("Hello, world!");
};

// If the task gets woken up while running, it will be sent into this channel.
let (s, r) = flume::unbounded();
// Otherwise, it will be placed into this slot.
let lifo_slot = Arc::new(Mutex::new(None));
let schedule = move |runnable, info: ScheduleInfo| {
    if info.woken_while_running {
        s.send(runnable).unwrap()
    } else {
        let last = lifo_slot.lock().unwrap().replace(runnable);
        if let Some(last) = last {
            s.send(last).unwrap()
        }
    }
};

// Create a task with the future and the schedule function.
let (runnable, task) = async_task::spawn(future, WithInfo(schedule));
```

**Generic Parameters:**
- F

**Tuple Struct**: `(F)`

**Trait Implementations:**

- **From**
  - `fn from(value: F) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Schedule**
  - `fn schedule(self: &Self, runnable: Runnable<M>, info: ScheduleInfo)`



## async_task::runnable::spawn

*Function*

Creates a new task.

The returned [`Runnable`] is used to poll the `future`, and the [`Task`] is used to await its
output.

Method [`run()`][`Runnable::run()`] polls the task's future once. Then, the [`Runnable`]
vanishes and only reappears when its [`Waker`] wakes the task, thus scheduling it to be run
again.

When the task is woken, its [`Runnable`] is passed to the `schedule` function.
The `schedule` function should not attempt to run the [`Runnable`] nor to drop it. Instead, it
should push it into a task queue so that it can be processed later.

If you need to spawn a future that does not implement [`Send`] or isn't `'static`, consider
using [`spawn_local()`] or [`spawn_unchecked()`] instead.

# Examples

```
// The future inside the task.
let future = async {
    println!("Hello, world!");
};

// A function that schedules the task when it gets woken up.
let (s, r) = flume::unbounded();
let schedule = move |runnable| s.send(runnable).unwrap();

// Create a task with the future and the schedule function.
let (runnable, task) = async_task::spawn(future, schedule);
```

```rust
fn spawn<F, S>(future: F, schedule: S) -> (Runnable, crate::Task<<F as >::Output>)
```



## async_task::runnable::spawn_local

*Function*

Creates a new thread-local task.

This function is same as [`spawn()`], except it does not require [`Send`] on `future`. If the
[`Runnable`] is used or dropped on another thread, a panic will occur.

This function is only available when the `std` feature for this crate is enabled.

# Examples

```
use async_task::Runnable;
use flume::{Receiver, Sender};
use std::rc::Rc;

thread_local! {
    // A queue that holds scheduled tasks.
    static QUEUE: (Sender<Runnable>, Receiver<Runnable>) = flume::unbounded();
}

// Make a non-Send future.
let msg: Rc<str> = "Hello, world!".into();
let future = async move {
    println!("{}", msg);
};

// A function that schedules the task when it gets woken up.
let s = QUEUE.with(|(s, _)| s.clone());
let schedule = move |runnable| s.send(runnable).unwrap();

// Create a task with the future and the schedule function.
let (runnable, task) = async_task::spawn_local(future, schedule);
```

```rust
fn spawn_local<F, S>(future: F, schedule: S) -> (Runnable, crate::Task<<F as >::Output>)
```



## async_task::runnable::spawn_unchecked

*Function*

Creates a new task without [`Send`], [`Sync`], and `'static` bounds.

This function is same as [`spawn()`], except it does not require [`Send`], [`Sync`], and
`'static` on `future` and `schedule`.

# Safety

- If `future` is not [`Send`], its [`Runnable`] must be used and dropped on the original
  thread.
- If `future` is not `'static`, borrowed variables must outlive its [`Runnable`].
- If `schedule` is not [`Send`] and [`Sync`], all instances of the [`Runnable`]'s [`Waker`]
  must be used and dropped on the original thread.
- If `schedule` is not `'static`, borrowed variables must outlive all instances of the
  [`Runnable`]'s [`Waker`].

# Examples

```
// The future inside the task.
let future = async {
    println!("Hello, world!");
};

// If the task gets woken up, it will be sent into this channel.
let (s, r) = flume::unbounded();
let schedule = move |runnable| s.send(runnable).unwrap();

// Create a task with the future and the schedule function.
let (runnable, task) = unsafe { async_task::spawn_unchecked(future, schedule) };
```

```rust
fn spawn_unchecked<F, S>(future: F, schedule: S) -> (Runnable, crate::Task<<F as >::Output>)
```



