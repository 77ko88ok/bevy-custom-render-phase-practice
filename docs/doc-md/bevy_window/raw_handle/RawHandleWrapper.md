**bevy_window > raw_handle > RawHandleWrapper**

# Module: raw_handle::RawHandleWrapper

## Contents

**Functions**

- [`get_handle`](#get_handle) - Returns a [`HasWindowHandle`] + [`HasDisplayHandle`] impl, which exposes [`WindowHandle`] and [`DisplayHandle`].

---

## bevy_window::raw_handle::RawHandleWrapper::get_handle

*Function*

Returns a [`HasWindowHandle`] + [`HasDisplayHandle`] impl, which exposes [`WindowHandle`] and [`DisplayHandle`].

# Safety

Some platforms have constraints on where/how this handle can be used. For example, some platforms don't support doing window
operations off of the main thread. The caller must ensure the [`RawHandleWrapper`] is only used in valid contexts.

```rust
fn get_handle(self: &Self) -> ThreadLockedRawWindowHandleWrapper
```



