**itertools > adaptors > map**

# Module: adaptors::map

## Contents

**Structs**

- [`MapSpecialCase`](#mapspecialcase)
- [`MapSpecialCaseFnInto`](#mapspecialcasefninto)
- [`MapSpecialCaseFnOk`](#mapspecialcasefnok)

**Traits**

- [`MapSpecialCaseFn`](#mapspecialcasefn)

**Type Aliases**

- [`MapInto`](#mapinto) - An iterator adapter to apply `Into` conversion to each element.
- [`MapOk`](#mapok) - An iterator adapter to apply a transformation within a nested `Result::Ok`.

---

## itertools::adaptors::map::MapInto

*Type Alias*: `MapSpecialCase<I, MapSpecialCaseFnInto<R>>`

An iterator adapter to apply `Into` conversion to each element.

See [`.map_into()`](crate::Itertools::map_into) for more information.



## itertools::adaptors::map::MapOk

*Type Alias*: `MapSpecialCase<I, MapSpecialCaseFnOk<F>>`

An iterator adapter to apply a transformation within a nested `Result::Ok`.

See [`.map_ok()`](crate::Itertools::map_ok) for more information.



## itertools::adaptors::map::MapSpecialCase

*Struct*

**Generic Parameters:**
- I
- F



## itertools::adaptors::map::MapSpecialCaseFn

*Trait*

**Methods:**

- `Out`
- `call`



## itertools::adaptors::map::MapSpecialCaseFnInto

*Struct*

**Generic Parameters:**
- U

**Tuple Struct**: `()`



## itertools::adaptors::map::MapSpecialCaseFnOk

*Struct*

**Generic Parameters:**
- F

**Tuple Struct**: `()`



