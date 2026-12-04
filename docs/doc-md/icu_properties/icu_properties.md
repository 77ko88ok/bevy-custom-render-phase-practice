**icu_properties**

# Module: icu_properties

## Contents

**Modules**

- [`props`](#props) - This module defines all available properties.
- [`provider`](#provider) - 🚧 \[Unstable\] Data provider struct definitions for this ICU4X component.
- [`script`](#script) - Data and APIs for supporting `Script_Extensions` property

---

## Module: props

This module defines all available properties.

Properties may be empty marker types and implement [`BinaryProperty`], or enumerations[^1]
and implement [`EnumeratedProperty`].

[`BinaryProperty`]s are queried through a [`CodePointSetData`](crate::CodePointSetData),
while [`EnumeratedProperty`]s are queried through [`CodePointMapData`](crate::CodePointMapData).

In addition, some [`EnumeratedProperty`]s also implement [`ParseableEnumeratedProperty`] or
[`NamedEnumeratedProperty`]. For these properties, [`PropertyParser`](crate::PropertyParser),
[`PropertyNamesLong`](crate::PropertyNamesLong), and [`PropertyNamesShort`](crate::PropertyNamesShort)
can be constructed.

[^1]: either Rust `enum`s, or Rust `struct`s with associated constants (open enums)



## Module: provider

🚧 \[Unstable\] Data provider struct definitions for this ICU4X component.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

Read more about data providers: [`icu_provider`]



## Module: script

Data and APIs for supporting `Script_Extensions` property
values in an efficient structure.



