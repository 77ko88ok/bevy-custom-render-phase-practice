# euclid

A collection of strongly typed math tools for computer graphics with an inclination
towards 2d graphics and layout.

All types are generic over the scalar type of their component (`f32`, `i32`, etc.),
and tagged with a generic Unit parameter which is useful to prevent mixing
values from different spaces. For example it should not be legal to translate
a screen-space position by a world-space vector and this can be expressed using
the generic Unit parameter.

This unit system is not mandatory and all structures have an alias
with the default unit: `UnknownUnit`.
for example ```default::Point2D<T>``` is equivalent to ```Point2D<T, UnknownUnit>```.
Client code typically creates a set of aliases for each type and doesn't need
to deal with the specifics of typed units further. For example:

```rust
use euclid::*;
pub struct ScreenSpace;
pub type ScreenPoint = Point2D<f32, ScreenSpace>;
pub type ScreenSize = Size2D<f32, ScreenSpace>;
pub struct WorldSpace;
pub type WorldPoint = Point3D<f32, WorldSpace>;
pub type ProjectionMatrix = Transform3D<f32, WorldSpace, ScreenSpace>;
// etc...
```

All euclid types are marked `#[repr(C)]` in order to facilitate exposing them to
foreign function interfaces (provided the underlying scalar type is also `repr(C)`).


## Modules

### [`euclid`](euclid.md)

*1 struct, 3 modules*

### [`angle`](angle.md)

*1 struct*

### [`approxord`](approxord.md)

*2 functions*

### [`box2d`](box2d.md)

*1 struct*

### [`box2d::Box2D`](box2d/Box2D.md)

*10 functions*

### [`box3d`](box3d.md)

*1 function, 1 struct*

### [`box3d::Box3D`](box3d/Box3D.md)

*6 functions*

### [`default`](default.md)

*21 type aliases*

### [`homogen`](homogen.md)

*1 struct*

### [`length`](length.md)

*1 struct*

### [`num`](num.md)

*5 traits*

### [`point`](point.md)

*2 functions, 2 structs*

### [`point::Point2D`](point/Point2D.md)

*4 functions*

### [`point::Point3D`](point/Point3D.md)

*4 functions*

### [`rect`](rect.md)

*1 function, 1 struct*

### [`rect::Rect`](rect/Rect.md)

*6 functions*

### [`rigid`](rigid.md)

*1 struct*

### [`rotation`](rotation.md)

*2 structs*

### [`rotation::Rotation3D`](rotation/Rotation3D.md)

*1 function*

### [`scale`](scale.md)

*1 struct*

### [`side_offsets`](side_offsets.md)

*1 struct*

### [`size`](size.md)

*2 functions, 2 structs*

### [`size::Size2D`](size/Size2D.md)

*3 functions*

### [`size::Size3D`](size/Size3D.md)

*3 functions*

### [`transform2d`](transform2d.md)

*2 structs*

### [`transform2d::ScaleOffset2D`](transform2d/ScaleOffset2D.md)

*2 functions*

### [`transform2d::Transform2D`](transform2d/Transform2D.md)

*2 functions*

### [`transform3d`](transform3d.md)

*1 struct*

### [`transform3d::Transform3D`](transform3d/Transform3D.md)

*2 functions*

### [`translation`](translation.md)

*2 structs*

### [`vector`](vector.md)

*4 functions, 4 structs*

### [`vector::Vector2D`](vector/Vector2D.md)

*3 functions*

### [`vector::Vector3D`](vector/Vector3D.md)

*3 functions*

