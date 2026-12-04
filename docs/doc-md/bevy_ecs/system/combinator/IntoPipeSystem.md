**bevy_ecs > system > combinator > IntoPipeSystem**

# Module: system::combinator::IntoPipeSystem

## Contents

**Functions**

- [`with_first_name`](#with_first_name) - Set the name of the output [`PipeSystem`] to the name of the first system.
- [`with_name`](#with_name) - Set the name of the output [`PipeSystem`] to the given string.
- [`with_name_fn`](#with_name_fn) - Set the name of the output [`PipeSystem`] to the output of a function.
- [`with_second_name`](#with_second_name) - Set the name of the output [`PipeSystem`] to the name of the second system.

---

## bevy_ecs::system::combinator::IntoPipeSystem::with_first_name

*Function*

Set the name of the output [`PipeSystem`] to the name of the first system.

Note that the "first" system is the one passed as `self` to [`IntoSystem::pipe`].
When piping multiple systems, that may itself by another [`PipeSystem`]!

```
# use bevy_ecs::prelude::*;
# let a = IntoSystem::into_system(|| {}).with_name("a");
# let b = IntoSystem::into_system(|| {}).with_name("b");
# let c = IntoSystem::into_system(|| {}).with_name("c");
let system = a.pipe(b).pipe(c).with_first_name();
assert_eq!("Pipe(a, b)", &*IntoSystem::into_system(system).name());
# let a = IntoSystem::into_system(|| {}).with_name("a");
# let b = IntoSystem::into_system(|| {}).with_name("b");
# let c = IntoSystem::into_system(|| {}).with_name("c");
let system = a.pipe(b.pipe(c)).with_first_name();
assert_eq!("a", &*IntoSystem::into_system(system).name());
```

```rust
fn with_first_name(self: Self) -> IntoPipeSystem<A, B, impl Trait>
```



## bevy_ecs::system::combinator::IntoPipeSystem::with_name

*Function*

Set the name of the output [`PipeSystem`] to the given string.

```rust
fn with_name<impl Into<DebugName>>(self: Self, name: impl Trait) -> IntoPipeSystem<A, B, impl Trait>
```



## bevy_ecs::system::combinator::IntoPipeSystem::with_name_fn

*Function*

Set the name of the output [`PipeSystem`] to the output of a function.

The parameters to the function are the names of the two systems.
The first system is the one passed as `self` to [`IntoSystem::pipe`],
and the second system is the one passed as a parameter.

Note that when piping multiple systems, they may themselves be [`PipeSystem`]s!

```rust
fn with_name_fn<impl FnOnce(DebugName, DebugName) -> DebugName>(self: Self, name: impl Trait) -> IntoPipeSystem<A, B, impl Trait>
```



## bevy_ecs::system::combinator::IntoPipeSystem::with_second_name

*Function*

Set the name of the output [`PipeSystem`] to the name of the second system.
   
Note that the "second" system is the one passed as a parameter to [`IntoSystem::pipe`].
When piping multiple systems, that may itself by another [`PipeSystem`]!

```
# use bevy_ecs::prelude::*;
# let a = IntoSystem::into_system(|| {}).with_name("a");
# let b = IntoSystem::into_system(|| {}).with_name("b");
# let c = IntoSystem::into_system(|| {}).with_name("c");
let system = a.pipe(b).pipe(c).with_second_name();
assert_eq!("c", &*IntoSystem::into_system(system).name());
# let a = IntoSystem::into_system(|| {}).with_name("a");
# let b = IntoSystem::into_system(|| {}).with_name("b");
# let c = IntoSystem::into_system(|| {}).with_name("c");
let system = a.pipe(b.pipe(c)).with_second_name();
assert_eq!("Pipe(b, c)", &*IntoSystem::into_system(system).name());
```

```rust
fn with_second_name(self: Self) -> IntoPipeSystem<A, B, impl Trait>
```



