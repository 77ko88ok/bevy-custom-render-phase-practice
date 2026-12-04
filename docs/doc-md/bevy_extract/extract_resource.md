**bevy_extract > extract_resource**

# Module: extract_resource

## Contents

**Structs**

- [`ExtractResourcePlugin`](#extractresourceplugin) - This plugin extracts the resources into the "sub world".

**Functions**

- [`extract_resource`](#extract_resource) - This system extracts the resource of the corresponding [`Resource`] type

**Traits**

- [`ExtractResource`](#extractresource) - Describes how a resource gets extracted for processing.

---

## bevy_extract::extract_resource::ExtractResource

*Trait*

Describes how a resource gets extracted for processing.

Therefore the resource is transferred from the "main world" into the "sub world"
in the [`ExtractSchedule`] step.

The marker type `F` is only used as a way to bypass the orphan rules. To
implement the trait for a foreign type you can use a local type as the
marker, e.g. the type of the plugin that calls [`ExtractResourcePlugin`].

**Methods:**

- `Source`
- `extract_resource`: Defines how the resource is transferred into the "sub world".



## bevy_extract::extract_resource::ExtractResourcePlugin

*Struct*

This plugin extracts the resources into the "sub world".

Therefore it sets up the[`ExtractSchedule`] step
for the specified [`Resource`].

The marker type `F` is only used as a way to bypass the orphan rules. To
implement the trait for a foreign type you can use a local type as the
marker, e.g. the type of the plugin that calls [`ExtractResourcePlugin`].

**Generic Parameters:**
- R
- L
- F

**Tuple Struct**: `()`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_extract::extract_resource::extract_resource

*Function*

This system extracts the resource of the corresponding [`Resource`] type

```rust
fn extract_resource<R, L, F>(commands: Commands, main_resource: crate::Extract<Option<Res<<R as >::Source>>>, target_resource: Option<ResMut<R>>)
```



