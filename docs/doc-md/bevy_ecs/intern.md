**bevy_ecs > intern**

# Module: intern

## Contents

**Structs**

- [`Interned`](#interned) - An interned value. Will stay valid until the end of the program and will not drop.
- [`Interner`](#interner) - A thread-safe interner which can be used to create [`Interned<T>`] from `&T`

**Traits**

- [`Internable`](#internable) - A trait for internable values.

---

## bevy_ecs::intern::Internable

*Trait*

A trait for internable values.

This is used by [`Interner<T>`] to create static references for values that are interned.

**Methods:**

- `leak`: Creates a static reference to `self`, possibly leaking memory.
- `ref_eq`: Returns `true` if the two references point to the same value.
- `ref_hash`: Feeds the reference to the hasher.



## bevy_ecs::intern::Interned

*Struct*

An interned value. Will stay valid until the end of the program and will not drop.

For details on interning, see [the module level docs](self).

# Comparisons

Interned values use reference equality, meaning they implement [`Eq`]
and [`Hash`] regardless of whether `T` implements these traits.
Two interned values are only guaranteed to compare equal if they were interned using
the same [`Interner`] instance.
```
# use bevy_ecs::intern::*;
# use std::sync::Mutex;
#[derive(PartialEq, Eq, Hash, Debug)]
struct Value(i32);
impl Internable for Value {
    // ...
# fn leak(&self) -> &'static Self { Box::leak(Box::new(Value(self.0))) }
# fn ref_eq(&self, other: &Self) -> bool { std::ptr::eq(self, other ) }
# fn ref_hash<H: std::hash::Hasher>(&self, state: &mut H) { std::ptr::hash(self, state); }
}
let interner_1 = Interner::new();
let interner_2 = Interner::new();
// Even though both values are identical, their interned forms do not
// compare equal as they use different interner instances.
assert_ne!(interner_1.intern(&Value(42)), interner_2.intern(&Value(42)));
# // Store the interners inside a `static` so
# // that miri doesn't report them as a memory leak.
# static LEAKS: Mutex<Vec<Interner<Value>>> = Mutex::new(Vec::new());
# let mut leaks = LEAKS.lock().unwrap();
# leaks.push(interner_1);
# leaks.push(interner_2);
```

**Generic Parameters:**
- T

**Tuple Struct**: `(&'static T)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **ScheduleLabel**
  - `fn dyn_clone(self: &Self) -> $crate::label::Box<dyn ScheduleLabel>`
  - `fn intern(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(value: &Interned<T>) -> Self`
- **SystemSet**
  - `fn system_type(self: &Self) -> Option<TypeId>`
  - `fn is_anonymous(self: &Self) -> bool`
  - `fn dyn_clone(self: &Self) -> $crate::label::Box<dyn SystemSet>`
  - `fn intern(self: &Self) -> Self`



## bevy_ecs::intern::Interner

*Struct*

A thread-safe interner which can be used to create [`Interned<T>`] from `&T`

For details on interning, see [the module level docs](self).

The implementation ensures that two equal values return two equal [`Interned<T>`] values.

To use an [`Interner<T>`], `T` must implement [`Internable`].

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn intern(self: &Self, value: &T) -> Interned<T>` - Return the [`Interned<T>`] corresponding to `value`.
- `fn new() -> Self` - Creates a new empty interner

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



