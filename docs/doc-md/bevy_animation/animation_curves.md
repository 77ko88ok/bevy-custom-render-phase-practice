**bevy_animation > animation_curves**

# Module: animation_curves

## Contents

**Structs**

- [`AnimatableCurve`](#animatablecurve) - This type allows the conversion of a [curve] valued in the [property type] of an
- [`AnimatableCurveEvaluator`](#animatablecurveevaluator) - An [`AnimatableCurveEvaluator`] for [`AnimatableProperty`] instances.
- [`AnimatableKeyframeCurve`](#animatablekeyframecurve) - A [curve] defined by keyframes with values in an [animatable] type.
- [`AnimatedField`](#animatedfield) - A [`Component`] field that can be animated, defined by a function that reads the component and returns

**Enums**

- [`EvaluatorId`](#evaluatorid) - The [`EvaluatorId`] is used to look up the [`AnimationCurveEvaluator`] for an [`AnimatableProperty`].

**Traits**

- [`AnimatableProperty`](#animatableproperty) - A trait for exposing a value in an entity so that it can be animated.
- [`AnimationCompatibleCurve`](#animationcompatiblecurve) - This trait collects the additional requirements on top of [`Curve<T>`] needed for a
- [`AnimationCurve`](#animationcurve) - A low-level trait that provides control over how curves are actually applied
- [`AnimationCurveEvaluator`](#animationcurveevaluator) - A low-level trait for use in [`VariableCurve`](`crate::VariableCurve`) that provides fine

---

## bevy_animation::animation_curves::AnimatableCurve

*Struct*

This type allows the conversion of a [curve] valued in the [property type] of an
[`AnimatableProperty`] into an [`AnimationCurve`] which animates that property.

[curve]: Curve
[property type]: AnimatableProperty::Property

**Generic Parameters:**
- P
- C

**Fields:**
- `property: P` - The property selector, which defines what component to access and how to access
- `curve: C` - The inner [curve] whose values are used to animate the property.

**Methods:**

- `fn new(property: P, curve: C) -> Self` - Create an [`AnimatableCurve`] (and thus an [`AnimationCurve`]) from a curve

**Trait Implementations:**

- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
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
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> fmt::Result`
- **AnimationCurve**
  - `fn clone_value(self: &Self) -> Box<dyn AnimationCurve>`
  - `fn domain(self: &Self) -> Interval`
  - `fn evaluator_id(self: &Self) -> EvaluatorId`
  - `fn create_evaluator(self: &Self) -> Box<dyn AnimationCurveEvaluator>`
  - `fn apply(self: &Self, curve_evaluator: & mut dyn AnimationCurveEvaluator, t: f32, weight: f32, graph_node: AnimationNodeIndex) -> Result<(), AnimationEvaluationError>`
  - `fn sample_clamped(self: &Self, t: f32) -> Box<dyn Any>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_animation::animation_curves::AnimatableCurveEvaluator

*Struct*

An [`AnimatableCurveEvaluator`] for [`AnimatableProperty`] instances.

You shouldn't ordinarily need to instantiate one of these manually. Bevy
will automatically do so when you use an [`AnimatableCurve`] instance.

**Generic Parameters:**
- A

**Trait Implementations:**

- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **AnimationCurveEvaluator**
  - `fn blend(self: & mut Self, graph_node: AnimationNodeIndex) -> Result<(), AnimationEvaluationError>`
  - `fn add(self: & mut Self, graph_node: AnimationNodeIndex) -> Result<(), AnimationEvaluationError>`
  - `fn push_blend_register(self: & mut Self, weight: f32, graph_node: AnimationNodeIndex) -> Result<(), AnimationEvaluationError>`
  - `fn commit(self: & mut Self, entity: AnimationEntityMut) -> Result<(), AnimationEvaluationError>`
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
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`



## bevy_animation::animation_curves::AnimatableKeyframeCurve

*Struct*

A [curve] defined by keyframes with values in an [animatable] type.

The keyframes are interpolated using the type's [`Animatable::interpolate`] implementation.

[curve]: Curve
[animatable]: Animatable

**Generic Parameters:**
- T

**Methods:**

- `fn new<impl IntoIterator<Item = (f32, T)>>(keyframes: impl Trait) -> Result<Self, UnevenCoreError>` - Create a new [`AnimatableKeyframeCurve`] from the given `keyframes`. The values of this

**Trait Implementations:**

- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Curve**
  - `fn domain(self: &Self) -> Interval`
  - `fn sample_clamped(self: &Self, t: f32) -> T`
  - `fn sample_unchecked(self: &Self, t: f32) -> T`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`



## bevy_animation::animation_curves::AnimatableProperty

*Trait*

A trait for exposing a value in an entity so that it can be animated.

`AnimatableProperty` allows any value contained in an entity to be animated
as long as it can be obtained by mutable reference. This makes it more
flexible than [`animated_field`].

[`animated_field`]: crate::animated_field

Here, `AnimatableProperty` is used to animate a value inside an `Option`,
returning an error if the option is `None`.

    # use bevy_animation::{prelude::AnimatableProperty, AnimationEntityMut, AnimationEvaluationError, animation_curves::EvaluatorId};
    # use bevy_ecs::component::Component;
    # use std::any::TypeId;
    #[derive(Component)]
    struct ExampleComponent {
        power_level: Option<f32>
    }

    #[derive(Clone)]
    struct PowerLevelProperty;

    impl AnimatableProperty for PowerLevelProperty {
        type Property = f32;
        fn get_mut<'a>(
            &self,
            entity: &'a mut AnimationEntityMut
        ) -> Result<&'a mut Self::Property, AnimationEvaluationError> {
            let component = entity
                .get_mut::<ExampleComponent>()
                .ok_or(AnimationEvaluationError::ComponentNotPresent(
                  TypeId::of::<ExampleComponent>()
                ))?
                .into_inner();
            component.power_level.as_mut().ok_or(AnimationEvaluationError::PropertyNotPresent(
                TypeId::of::<Option<f32>>()
            ))
        }

        fn evaluator_id(&self) -> EvaluatorId {
            EvaluatorId::Type(TypeId::of::<Self>())
        }
    }


You can then create an [`AnimatableCurve`] to animate this property like so:

    # use bevy_animation::{VariableCurve, AnimationEntityMut, AnimationEvaluationError, animation_curves::EvaluatorId};
    # use bevy_animation::prelude::{AnimatableProperty, AnimatableKeyframeCurve, AnimatableCurve};
    # use bevy_ecs::{name::Name, component::Component};
    # use std::any::TypeId;
    # #[derive(Component)]
    # struct ExampleComponent { power_level: Option<f32> }
    # #[derive(Clone)]
    # struct PowerLevelProperty;
    # impl AnimatableProperty for PowerLevelProperty {
    #     type Property = f32;
    #     fn get_mut<'a>(
    #         &self,
    #         entity: &'a mut AnimationEntityMut
    #     ) -> Result<&'a mut Self::Property, AnimationEvaluationError> {
    #         let component = entity
    #             .get_mut::<ExampleComponent>()
    #             .ok_or(AnimationEvaluationError::ComponentNotPresent(
    #               TypeId::of::<ExampleComponent>()
    #             ))?
    #             .into_inner();
    #         component.power_level.as_mut().ok_or(AnimationEvaluationError::PropertyNotPresent(
    #             TypeId::of::<Option<f32>>()
    #         ))
    #     }
    #     fn evaluator_id(&self) -> EvaluatorId {
    #         EvaluatorId::Type(TypeId::of::<Self>())
    #     }
    # }
    AnimatableCurve::new(
        PowerLevelProperty,
        AnimatableKeyframeCurve::new([
            (0.0, 0.0),
            (1.0, 9001.0),
        ]).expect("Failed to create power level curve")
    );

**Methods:**

- `Property`: The animated property type.
- `get_mut`: Retrieves the property from the given `entity`.
- `evaluator_id`: The [`EvaluatorId`] used to look up the [`AnimationCurveEvaluator`] for this [`AnimatableProperty`].



## bevy_animation::animation_curves::AnimatedField

*Struct*

A [`Component`] field that can be animated, defined by a function that reads the component and returns
the accessed field / property.

The best way to create an instance of this type is via the [`animated_field`] macro.

`C` is the component being animated, `A` is the type of the [`Animatable`] field on the component, and `F` is an accessor
function that accepts a reference to `C` and retrieves the field `A`.

[`animated_field`]: crate::animated_field

**Generic Parameters:**
- C
- A
- F

**Methods:**

- `fn new_unchecked(field_name: &str, func: F) -> Self` - Creates a new instance of [`AnimatedField`]. This operates under the assumption that

**Trait Implementations:**

- **AnimatableProperty**
  - `fn get_mut<'a>(self: &Self, entity: &'a  mut AnimationEntityMut) -> Result<&'a  mut A, AnimationEvaluationError>`
  - `fn evaluator_id(self: &Self) -> EvaluatorId`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_animation::animation_curves::AnimationCompatibleCurve

*Trait*

This trait collects the additional requirements on top of [`Curve<T>`] needed for a
curve to be used as an [`AnimationCurve`].



## bevy_animation::animation_curves::AnimationCurve

*Trait*

A low-level trait that provides control over how curves are actually applied
to entities by the animation system.

Typically, this will not need to be implemented manually, since it is
automatically implemented by [`AnimatableCurve`] and other curves used by
the animation system (e.g. those that animate parts of transforms or morph
weights). However, this can be implemented manually when `AnimatableCurve`
is not sufficiently expressive.

In many respects, this behaves like a type-erased form of [`Curve`], where
the output type of the curve is remembered only in the components that are
mutated in the implementation of [`apply`].

[`apply`]: AnimationCurve::apply

**Methods:**

- `clone_value`: Returns a boxed clone of this value.
- `domain`: The range of times for which this animation is defined.
- `evaluator_id`: Returns the type ID of the [`AnimationCurveEvaluator`].
- `create_evaluator`: Returns a newly-instantiated [`AnimationCurveEvaluator`] for use with
- `apply`: Samples the curve at the given time `t`, and pushes the sampled value
- `sample_clamped`: Samples the curve at the given time `t` and returns a Boxed value.



## bevy_animation::animation_curves::AnimationCurveEvaluator

*Trait*

A low-level trait for use in [`VariableCurve`](`crate::VariableCurve`) that provides fine
control over how animations are evaluated.

You can implement this trait when the generic [`AnimatableCurveEvaluator`]
isn't sufficiently-expressive for your needs. For example, `MorphWeights`
implements this trait instead of using [`AnimatableCurveEvaluator`] because
it needs to animate arbitrarily many weights at once, which can't be done
with [`Animatable`] as that works on fixed-size values only.

If you implement this trait, you should also implement [`AnimationCurve`] on
your curve type, as that trait allows creating instances of this one.

Implementations of [`AnimatableCurveEvaluator`] should maintain a *stack* of
(value, weight, node index) triples, as well as a *blend register*, which is
either a (value, weight) pair or empty. *Value* here refers to an instance
of the value being animated: for example, [`Vec3`] in the case of
translation keyframes.  The stack stores intermediate values generated while
evaluating the [`AnimationGraph`](`crate::graph::AnimationGraph`), while the blend register
stores the result of a blend operation.

[`Vec3`]: bevy_math::Vec3

**Methods:**

- `blend`: Blends the top element of the stack with the blend register.
- `add`: Additively blends the top element of the stack with the blend register.
- `push_blend_register`: Pushes the current value of the blend register onto the stack.
- `commit`: Pops the top value off the stack and writes it into the appropriate



## bevy_animation::animation_curves::EvaluatorId

*Enum*

The [`EvaluatorId`] is used to look up the [`AnimationCurveEvaluator`] for an [`AnimatableProperty`].
For a given animated property, this ID should always be the same to allow things like animation blending to occur.

**Generic Parameters:**
- 'a

**Variants:**
- `ComponentField(&'a bevy_platform::hash::Hashed<(core::TypeId, usize)>)` - Corresponds to a specific field on a specific component type.
- `Type(core::TypeId)` - Corresponds to a custom property of a given type. This should be the [`TypeId`]

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



