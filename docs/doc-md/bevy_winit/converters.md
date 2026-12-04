**bevy_winit > converters**

# Module: converters

## Contents

**Functions**

- [`convert_element_state`](#convert_element_state) - Converts a [`winit::event::ElementState`] to a Bevy [`ButtonState`]
- [`convert_enabled_buttons`](#convert_enabled_buttons) - Converts a Bevy [`EnabledButtons`] to a [`winit::window::WindowButtons`]
- [`convert_keyboard_input`](#convert_keyboard_input) - Converts a [`winit::event::KeyEvent`] and a window [`Entity`] to a Bevy [`KeyboardInput`]
- [`convert_logical_key`](#convert_logical_key) - Converts a [`winit::keyboard::Key`] to a Bevy [`bevy_input::keyboard::Key`]
- [`convert_mouse_button`](#convert_mouse_button) - Converts a [`winit::event::MouseButton`] to a Bevy [`MouseButton`]
- [`convert_native_key`](#convert_native_key) - Converts a [`winit::keyboard::NativeKey`] to a Bevy [`NativeKey`](bevy_input::keyboard::NativeKey)
- [`convert_physical_key_code`](#convert_physical_key_code) - Converts a [`winit::keyboard::PhysicalKey`] to a Bevy [`KeyCode`]
- [`convert_physical_native_key_code`](#convert_physical_native_key_code) - Converts a [`winit::keyboard::NativeKeyCode`] to a Bevy [`NativeKeyCode`]
- [`convert_resize_direction`](#convert_resize_direction) - Converts a Bevy [`CompassOctant`] to a [`winit::window::ResizeDirection`]
- [`convert_system_cursor_icon`](#convert_system_cursor_icon) - Converts a Bevy [`SystemCursorIcon`] to a [`winit::window::CursorIcon`].
- [`convert_touch_input`](#convert_touch_input) - Converts a [`winit::event::Touch`], [`winit::dpi::LogicalPosition<f64>`] and window [`Entity`] to a Bevy [`TouchInput`]
- [`convert_touch_phase`](#convert_touch_phase) - Converts a [`winit::event::TouchPhase`] to a Bevy [`TouchPhase`].
- [`convert_window_level`](#convert_window_level) - Converts a Bevy [`WindowLevel`] to a [`winit::window::WindowLevel`]
- [`convert_window_theme`](#convert_window_theme) - Converts a Bevy [`WindowTheme`] to a [`winit::window::Theme`]
- [`convert_winit_theme`](#convert_winit_theme) - Converts a [`winit::window::Theme`] to a Bevy [`WindowTheme`]

---

## bevy_winit::converters::convert_element_state

*Function*

Converts a [`winit::event::ElementState`] to a Bevy [`ButtonState`]

```rust
fn convert_element_state(element_state: winit::event::ElementState) -> bevy_input::ButtonState
```



## bevy_winit::converters::convert_enabled_buttons

*Function*

Converts a Bevy [`EnabledButtons`] to a [`winit::window::WindowButtons`]

```rust
fn convert_enabled_buttons(enabled_buttons: bevy_window::EnabledButtons) -> winit::window::WindowButtons
```



## bevy_winit::converters::convert_keyboard_input

*Function*

Converts a [`winit::event::KeyEvent`] and a window [`Entity`] to a Bevy [`KeyboardInput`]

```rust
fn convert_keyboard_input(keyboard_input: &winit::event::KeyEvent, window: bevy_ecs::entity::Entity) -> bevy_input::KeyboardInput
```



## bevy_winit::converters::convert_logical_key

*Function*

Converts a [`winit::keyboard::Key`] to a Bevy [`bevy_input::keyboard::Key`]

```rust
fn convert_logical_key(logical_key_code: &winit::keyboard::Key) -> bevy_input::keyboard::Key
```



## bevy_winit::converters::convert_mouse_button

*Function*

Converts a [`winit::event::MouseButton`] to a Bevy [`MouseButton`]

```rust
fn convert_mouse_button(mouse_button: winit::event::MouseButton) -> bevy_input::mouse::MouseButton
```



## bevy_winit::converters::convert_native_key

*Function*

Converts a [`winit::keyboard::NativeKey`] to a Bevy [`NativeKey`](bevy_input::keyboard::NativeKey)

```rust
fn convert_native_key(native_key: &winit::keyboard::NativeKey) -> bevy_input::keyboard::NativeKey
```



## bevy_winit::converters::convert_physical_key_code

*Function*

Converts a [`winit::keyboard::PhysicalKey`] to a Bevy [`KeyCode`]

```rust
fn convert_physical_key_code(virtual_key_code: winit::keyboard::PhysicalKey) -> bevy_input::KeyCode
```



## bevy_winit::converters::convert_physical_native_key_code

*Function*

Converts a [`winit::keyboard::NativeKeyCode`] to a Bevy [`NativeKeyCode`]

```rust
fn convert_physical_native_key_code(native_key_code: winit::keyboard::NativeKeyCode) -> bevy_input::NativeKeyCode
```



## bevy_winit::converters::convert_resize_direction

*Function*

Converts a Bevy [`CompassOctant`] to a [`winit::window::ResizeDirection`]

```rust
fn convert_resize_direction(resize_direction: bevy_math::CompassOctant) -> winit::window::ResizeDirection
```



## bevy_winit::converters::convert_system_cursor_icon

*Function*

Converts a Bevy [`SystemCursorIcon`] to a [`winit::window::CursorIcon`].

```rust
fn convert_system_cursor_icon(cursor_icon: bevy_window::SystemCursorIcon) -> winit::window::CursorIcon
```



## bevy_winit::converters::convert_touch_input

*Function*

Converts a [`winit::event::Touch`], [`winit::dpi::LogicalPosition<f64>`] and window [`Entity`] to a Bevy [`TouchInput`]

```rust
fn convert_touch_input(touch_input: winit::event::Touch, location: winit::dpi::LogicalPosition<f64>, window_entity: bevy_ecs::entity::Entity) -> bevy_input::TouchInput
```



## bevy_winit::converters::convert_touch_phase

*Function*

Converts a [`winit::event::TouchPhase`] to a Bevy [`TouchPhase`].

```rust
fn convert_touch_phase(phase: winit::event::TouchPhase) -> bevy_input::TouchPhase
```



## bevy_winit::converters::convert_window_level

*Function*

Converts a Bevy [`WindowLevel`] to a [`winit::window::WindowLevel`]

```rust
fn convert_window_level(window_level: bevy_window::WindowLevel) -> winit::window::WindowLevel
```



## bevy_winit::converters::convert_window_theme

*Function*

Converts a Bevy [`WindowTheme`] to a [`winit::window::Theme`]

```rust
fn convert_window_theme(theme: bevy_window::WindowTheme) -> winit::window::Theme
```



## bevy_winit::converters::convert_winit_theme

*Function*

Converts a [`winit::window::Theme`] to a Bevy [`WindowTheme`]

```rust
fn convert_winit_theme(theme: winit::window::Theme) -> bevy_window::WindowTheme
```



