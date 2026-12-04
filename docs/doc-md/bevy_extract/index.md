# bevy_extract

This crate provides a way to extract component information from
an app’s main world into a sub world.

The easiest way to set up extract is to add the [`ExtractPlugin`] for your [`AppLabel`](`bevy_app::AppLabel`).

Then derive `ExtractComponent` or `ExtractResource` - ensure that you specify the `extract_app` attribute.

```ignore
#[derive(Component, Clone, Debug, ExtractComponent)]
#[extract_app(SomeApp)]
struct SomeComponent;
```

This adds `SyncComponent` to first sync the entities from the main world to the sub world.
And then sync the component data from the main entity to the sub entity.

More complex use cases may want to manually implement the `ExtractComponent` or `ExtractResource` traits directly.

For higher performance needs use the [`ExtractInstance`](`crate::extract_instances::ExtractInstance`) trait.

The sub app can access the main world in the [`ExtractSchedule`](`crate::ExtractSchedule`).
Adding a system with a query wrapped in [`Extract`](`crate::Extract`) and it will run against the main app world.

[`SyncComponent`]: crate::sync_component::SyncComponent
[`ExtractComponent`]: crate::extract_component::ExtractComponent
[`ExtractResource`]: crate::extract_resource::ExtractResource

## Modules

### [`bevy_extract`](bevy_extract.md)

*7 modules*

### [`extract_component`](extract_component.md)

*1 struct, 1 trait*

### [`extract_instances`](extract_instances.md)

*1 trait, 2 structs*

### [`extract_param`](extract_param.md)

*1 struct*

### [`extract_plugin`](extract_plugin.md)

*1 function, 3 structs*

### [`extract_resource`](extract_resource.md)

*1 function, 1 struct, 1 trait*

### [`sync_component`](sync_component.md)

*1 struct, 1 trait*

### [`sync_world`](sync_world.md)

*2 type aliases, 5 structs*

