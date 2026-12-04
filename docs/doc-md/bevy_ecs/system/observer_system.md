**bevy_ecs > system > observer_system**

# Module: system::observer_system

## Contents

**Traits**

- [`IntoObserverSystem`](#intoobserversystem) - Implemented for systems that convert into [`ObserverSystem`].
- [`ObserverSystem`](#observersystem) - Implemented for [`System`]s that have [`On`] as the first argument.

---

## bevy_ecs::system::observer_system::IntoObserverSystem

*Trait*

Implemented for systems that convert into [`ObserverSystem`].

# Usage notes

This trait should only be used as a bound for trait implementations or as an
argument to a function. If an observer system needs to be returned from a
function or stored somewhere, use [`ObserverSystem`] instead of this trait.

**Methods:**

- `System`: The type of [`System`] that this instance converts into.
- `into_system`: Turns this value into its corresponding [`System`].



## bevy_ecs::system::observer_system::ObserverSystem

*Trait*

Implemented for [`System`]s that have [`On`] as the first argument.



