**bevy_ecs > system > input**

# Module: system::input

## Contents

**Structs**

- [`In`](#in) - A [`SystemInput`] type which denotes that a [`System`] receives
- [`InMut`](#inmut) - A [`SystemInput`] type which denotes that a [`System`] receives
- [`InRef`](#inref) - A [`SystemInput`] type which denotes that a [`System`] receives
- [`StaticSystemInput`](#staticsysteminput) - A helper for using [`SystemInput`]s in generic contexts.

**Traits**

- [`FromInput`](#frominput) - A type that may be constructed from the input of a [`System`].
- [`SystemInput`](#systeminput) - Trait for types that can be used as input to [`System`]s.

**Type Aliases**

- [`SystemIn`](#systemin) - Shorthand way to get the [`System::In`] for a [`System`] as a [`SystemInput::Inner`].

---

## bevy_ecs::system::input::FromInput

*Trait*

A type that may be constructed from the input of a [`System`].
This is used to allow systems whose first parameter is a `StaticSystemInput<In>`
to take an `In` as input, and can be implemented for user types to allow
similar conversions.

**Methods:**

- `from_inner`: Converts the system input's inner representation into this type's



## bevy_ecs::system::input::In

*Struct*

A [`SystemInput`] type which denotes that a [`System`] receives
an input value of type `T` from its caller.

[`System`]s may take an optional input which they require to be passed to them when they
are being [`run`](System::run). For [`FunctionSystem`]s the input may be marked
with this `In` type, but only the first param of a function may be tagged as an input. This also
means a system can only have one or zero input parameters.

See [`SystemInput`] to learn more about system inputs in general.

# Examples

Here is a simple example of a system that takes a [`usize`] and returns the square of it.

```
# use bevy_ecs::prelude::*;
#
fn square(In(input): In<usize>) -> usize {
    input * input
}

let mut world = World::new();
let mut square_system = IntoSystem::into_system(square);
square_system.initialize(&mut world);

assert_eq!(square_system.run(12, &mut world).unwrap(), 144);
```

[`SystemParam`]: crate::system::SystemParam
[`FunctionSystem`]: crate::system::FunctionSystem

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **SystemInput**
  - `fn wrap(this: <Self as >::Inner) -> <Self as >::Param`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::system::input::InMut

*Struct*

A [`SystemInput`] type which denotes that a [`System`] receives
a mutable reference to a value of type `T` from its caller.

This is similar to [`In`] but takes a mutable reference to a value instead of the value itself.
See [`InRef`] for the read-only version.

See [`SystemInput`] to learn more about system inputs in general.

# Examples

Here is a simple example of a system that takes a `&mut usize` and squares it.

```
# use bevy_ecs::prelude::*;
#
fn square(InMut(input): InMut<usize>) {
    *input *= *input;
}

let mut world = World::new();
let mut square_system = IntoSystem::into_system(square);
square_system.initialize(&mut world);
     
let mut value = 12;
square_system.run(&mut value, &mut world);
assert_eq!(value, 144);
```

[`SystemParam`]: crate::system::SystemParam

**Generic Parameters:**
- 'a
- T

**Tuple Struct**: `(&'a  mut T)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **SystemInput**
  - `fn wrap(this: <Self as >::Inner) -> <Self as >::Param`



## bevy_ecs::system::input::InRef

*Struct*

A [`SystemInput`] type which denotes that a [`System`] receives
a read-only reference to a value of type `T` from its caller.

This is similar to [`In`] but takes a reference to a value instead of the value itself.
See [`InMut`] for the mutable version.

See [`SystemInput`] to learn more about system inputs in general.

# Examples

Here is a simple example of a system that logs the passed in message.

```
# use bevy_ecs::prelude::*;
# use std::fmt::Write as _;
#
#[derive(Resource, Default)]
struct Log(String);

fn log(InRef(msg): InRef<str>, mut log: ResMut<Log>) {
    writeln!(log.0, "{}", msg).unwrap();
}

let mut world = World::new();
world.init_resource::<Log>();
let mut log_system = IntoSystem::into_system(log);
log_system.initialize(&mut world);

log_system.run("Hello, world!", &mut world);
# assert_eq!(world.get_resource::<Log>().unwrap().0, "Hello, world!\n");
```

[`SystemParam`]: crate::system::SystemParam

**Generic Parameters:**
- 'i
- T

**Tuple Struct**: `(&'i T)`

**Trait Implementations:**

- **SystemInput**
  - `fn wrap(this: <Self as >::Inner) -> <Self as >::Param`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_ecs::system::input::StaticSystemInput

*Struct*

A helper for using [`SystemInput`]s in generic contexts.

This type is a [`SystemInput`] adapter which always has
`Self::Param == Self` (ignoring lifetimes for brevity),
no matter the argument [`SystemInput`] (`I`).

This makes it useful for having arbitrary [`SystemInput`]s in
function systems.

See [`SystemInput`] to learn more about system inputs in general.

**Generic Parameters:**
- 'a
- I

**Tuple Struct**: `(<I as >::Inner)`

**Trait Implementations:**

- **FromInput**
  - `fn from_inner<'i>(inner: <In as >::Inner) -> <Self as >::Inner`
- **SystemInput**
  - `fn wrap(this: <Self as >::Inner) -> <Self as >::Param`



## bevy_ecs::system::input::SystemIn

*Type Alias*: `<<S as System>::In as SystemInput>::Inner`

Shorthand way to get the [`System::In`] for a [`System`] as a [`SystemInput::Inner`].



## bevy_ecs::system::input::SystemInput

*Trait*

Trait for types that can be used as input to [`System`]s.

Provided implementations are:
- `()`: No input
- [`In<T>`]: For values
- [`InRef<T>`]: For read-only references to values
- [`InMut<T>`]: For mutable references to values
- [`On<E, B>`]: For [`ObserverSystem`]s
- [`StaticSystemInput<I>`]: For arbitrary [`SystemInput`]s in generic contexts
- `Option<I>`: For optional inputs of some [`SystemInput`] `I`
- Tuples of [`SystemInput`]s up to 8 elements

For advanced usecases, you can implement this trait for your own types.

# Examples

## Tuples of [`SystemInput`]s

```
use bevy_ecs::prelude::*;

fn add((InMut(a), In(b)): (InMut<usize>, In<usize>)) {
    *a += b;
}
# let mut world = World::new();
# let mut add = IntoSystem::into_system(add);
# add.initialize(&mut world);
# let mut a = 12;
# let b = 24;
# add.run((&mut a, b), &mut world);
# assert_eq!(a, 36);
```

[`ObserverSystem`]: crate::system::ObserverSystem

**Methods:**

- `Param`: The wrapper input type that is defined as the first argument to [`FunctionSystem`]s.
- `Inner`: The inner input type that is passed to functions that run systems,
- `wrap`: Converts a [`SystemInput::Inner`] into a [`SystemInput::Param`].



