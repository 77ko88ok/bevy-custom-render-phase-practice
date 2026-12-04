**bevy_tasks > task_pool > Scope**

# Module: task_pool::Scope

## Contents

**Functions**

- [`spawn`](#spawn) - Spawns a scoped future onto the thread pool. The scope *must* outlive
- [`spawn_on_scope`](#spawn_on_scope) - Spawns a scoped future onto the thread the scope is run on. The scope *must* outlive

---

## bevy_tasks::task_pool::Scope::spawn

*Function*

Spawns a scoped future onto the thread pool. The scope *must* outlive
the provided future. The results of the future will be returned as a part of
[`TaskPool::scope`]'s return value.

For futures that should run on the thread `scope` is called on [`Scope::spawn_on_scope`] should be used
instead.

For more information, see [`TaskPool::scope`].

```rust
fn spawn<Fut>(self: &Self, f: Fut)
```



## bevy_tasks::task_pool::Scope::spawn_on_scope

*Function*

Spawns a scoped future onto the thread the scope is run on. The scope *must* outlive
the provided future. The results of the future will be returned as a part of
[`TaskPool::scope`]'s return value.  Users should generally prefer to use
[`Scope::spawn`] instead, unless the provided future needs to run on the scope's thread.

For more information, see [`TaskPool::scope`].

```rust
fn spawn_on_scope<Fut>(self: &Self, f: Fut)
```



