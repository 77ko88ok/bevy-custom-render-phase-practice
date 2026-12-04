**bevy_material > labels**

# Module: labels

## Contents

**Structs**

- [`DrawFunctionId`](#drawfunctionid) - An identifier for a [`Draw`](https://docs.rs/bevy/latest/bevy/render/render_phase/trait.Draw.html)

**Traits**

- [`DrawFunctionLabel`](#drawfunctionlabel) - Labels used to uniquely identify types of material shaders
- [`ShaderLabel`](#shaderlabel) - Labels used to uniquely identify types of material shaders

**Type Aliases**

- [`InternedDrawFunctionLabel`](#interneddrawfunctionlabel)
- [`InternedShaderLabel`](#internedshaderlabel) - A shorthand for `Interned<dyn RenderSubGraph>`.

---

## bevy_material::labels::DrawFunctionId

*Struct*

An identifier for a [`Draw`](https://docs.rs/bevy/latest/bevy/render/render_phase/trait.Draw.html)
function stored in [`DrawFunctions`](https://docs.rs/bevy/latest/bevy/render/render_phase/struct.DrawFunctions.html).

**Tuple Struct**: `(u32)`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_material::labels::DrawFunctionLabel

*Trait*

Labels used to uniquely identify types of material shaders

**Methods:**

- `dyn_clone`:  Clones this `
- `intern`: Returns an [`Interned`] value corresponding to `self`.



## bevy_material::labels::InternedDrawFunctionLabel

*Type Alias*: `bevy_ecs::intern::Interned<dyn DrawFunctionLabel>`



## bevy_material::labels::InternedShaderLabel

*Type Alias*: `bevy_ecs::intern::Interned<dyn ShaderLabel>`

A shorthand for `Interned<dyn RenderSubGraph>`.



## bevy_material::labels::ShaderLabel

*Trait*

Labels used to uniquely identify types of material shaders

**Methods:**

- `dyn_clone`:  Clones this `
- `intern`: Returns an [`Interned`] value corresponding to `self`.



