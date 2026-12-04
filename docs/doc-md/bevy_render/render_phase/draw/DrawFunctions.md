**bevy_render > render_phase > draw > DrawFunctions**

# Module: render_phase::draw::DrawFunctions

## Contents

**Functions**

- [`read`](#read) - Accesses the draw functions in read mode.
- [`write`](#write) - Accesses the draw functions in write mode.

---

## bevy_render::render_phase::draw::DrawFunctions::read

*Function*

Accesses the draw functions in read mode.

```rust
fn read(self: &Self) -> RwLockReadGuard<DrawFunctionsInternal<P>>
```



## bevy_render::render_phase::draw::DrawFunctions::write

*Function*

Accesses the draw functions in write mode.

```rust
fn write(self: &Self) -> RwLockWriteGuard<DrawFunctionsInternal<P>>
```



