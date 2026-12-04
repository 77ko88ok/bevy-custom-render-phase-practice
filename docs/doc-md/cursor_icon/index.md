# cursor_icon

The cross platform cursor icon type.

This type is intended to be used as a standard interoperability type between
GUI frameworks in order to convey the cursor icon type.

# Example

```
use cursor_icon::CursorIcon;

# fn main() -> Result<(), Box<dyn std::error::Error>> {
// Parse a cursor icon from the string that describes it.
let cursor_name = "pointer";
let cursor_icon: CursorIcon = cursor_name.parse()?;
println!("The cursor icon is {:?}", cursor_icon);
# Ok(())
# }
```

## Modules

### [`cursor_icon`](cursor_icon.md)

*1 enum, 1 struct*

### [`CursorIcon`](CursorIcon.md)

*1 function*

