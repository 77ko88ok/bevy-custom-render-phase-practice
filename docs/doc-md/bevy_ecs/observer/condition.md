**bevy_ecs > observer > condition**

# Module: observer::condition

## Contents

**Structs**

- [`ObserverWithCondition`](#observerwithcondition) - An observer system with run conditions that preserves event type information.

---

## bevy_ecs::observer::condition::ObserverWithCondition

*Struct*

An observer system with run conditions that preserves event type information.

This type is returned by [`ObserverSystemExt::run_if`](super::ObserverSystemExt::run_if)
and allows `entity.observe(system.run_if(cond))` to work with compile-time
verification that the event implements [`EntityEvent`](crate::event::EntityEvent).

**Generic Parameters:**
- E
- M
- S

**Methods:**

- `fn run_if<C, CM>(self: Self, condition: C) -> Self` - Adds another run condition to this observer.



