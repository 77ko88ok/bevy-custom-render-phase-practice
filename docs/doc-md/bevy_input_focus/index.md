# bevy_input_focus

A UI-centric focus system for Bevy.

This crate provides a system for managing input focus in Bevy applications, including:
* [`InputFocus`], a resource for tracking which entity has input focus.
* Methods for getting and setting input focus via [`InputFocus`] and [`IsFocusedHelper`].
* Events for when entities gain or lose focus: [`FocusGained`] and [`FocusLost`].
* A generic [`FocusedInput`] event to send input events which bubble up from the focused entity.
* Various navigation frameworks for moving input focus between entities based on user input, such as [`tab_navigation`] and [`directional_navigation`].
* [`pointer_focus`], which focuses (or blurs) entities in response to pointer clicks, independently of any navigation framework (requires the `bevy_picking` feature).

This crate does *not* provide any integration with UI widgets: this is the responsibility of the widget crate,
which should depend on [`bevy_input_focus`](crate).

## Modules

### [`bevy_input_focus`](bevy_input_focus.md)

*1 enum, 1 trait, 3 functions, 4 modules, 9 structs*

### [`InputFocus`](InputFocus.md)

*1 function*

### [`autofocus`](autofocus.md)

*1 struct*

### [`directional_navigation`](directional_navigation.md)

*1 function, 1 trait, 2 enums, 6 structs*

### [`directional_navigation::DirectionalNavigation`](directional_navigation/DirectionalNavigation.md)

*1 function*

### [`directional_navigation::DirectionalNavigationMap`](directional_navigation/DirectionalNavigationMap.md)

*6 functions*

### [`directional_navigation::NavNeighbors`](directional_navigation/NavNeighbors.md)

*3 functions*

### [`gained_and_lost`](gained_and_lost.md)

*1 enum, 1 function, 2 structs*

### [`navigator`](navigator.md)

*1 function*

### [`pointer_focus`](pointer_focus.md)

*1 struct*

### [`tab_navigation`](tab_navigation.md)

*2 enums, 2 functions, 3 structs*

