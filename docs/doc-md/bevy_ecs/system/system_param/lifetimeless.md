**bevy_ecs > system > system_param > lifetimeless**

# Module: system::system_param::lifetimeless

## Contents

**Type Aliases**

- [`Read`](#read) - A shorthand for writing `&'static T`.
- [`SCommands`](#scommands) - [`Commands`](crate::system::Commands) with `'static` lifetimes.
- [`SQuery`](#squery) - A [`Query`](super::Query) with `'static` lifetimes.
- [`SRes`](#sres) - A [`Res`](super::Res) with `'static` lifetimes.
- [`SResMut`](#sresmut) - A [`ResMut`](super::ResMut) with `'static` lifetimes.
- [`Write`](#write) - A shorthand for writing `&'static mut T`.

---

## bevy_ecs::system::system_param::lifetimeless::Read

*Type Alias*: `&'static T`

A shorthand for writing `&'static T`.



## bevy_ecs::system::system_param::lifetimeless::SCommands

*Type Alias*: `crate::system::Commands<'static, 'static>`

[`Commands`](crate::system::Commands) with `'static` lifetimes.



## bevy_ecs::system::system_param::lifetimeless::SQuery

*Type Alias*: `crate::Query<'static, 'static, D, F>`

A [`Query`](super::Query) with `'static` lifetimes.



## bevy_ecs::system::system_param::lifetimeless::SRes

*Type Alias*: `super::Res<'static, T>`

A [`Res`](super::Res) with `'static` lifetimes.



## bevy_ecs::system::system_param::lifetimeless::SResMut

*Type Alias*: `super::ResMut<'static, T>`

A [`ResMut`](super::ResMut) with `'static` lifetimes.



## bevy_ecs::system::system_param::lifetimeless::Write

*Type Alias*: `&'static  mut T`

A shorthand for writing `&'static mut T`.



