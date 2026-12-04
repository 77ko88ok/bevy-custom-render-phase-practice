**cursor_icon > CursorIcon**

# Module: CursorIcon

## Contents

**Functions**

- [`name`](#name) - The name of the cursor icon as defined in the w3c standard.

---

## cursor_icon::CursorIcon::name

*Function*

The name of the cursor icon as defined in the w3c standard.
Non-standard cursors such as "DndAsk" and "AllResize" are translated as
"dnd-ask" and "all-resize" respectively.

This name most of the time could be passed as is to cursor loading
libraries on X11/Wayland and could be used as-is on web.

# Examples

```no_run
use cursor_icon::CursorIcon;
use wayland_cursor::CursorTheme;

# use wayland_client::Connection;
# use wayland_client::protocol::wl_shm::WlShm;
# fn test(conn: &Connection, shm: WlShm) -> Result<(), Box<dyn std::error::Error>> {
// Choose a cursor to load.
let cursor = CursorIcon::Help;

// Load the Wayland cursor theme.
let mut cursor_theme = CursorTheme::load(conn, shm, 32)?;

// Load the cursor.
let cursor = cursor_theme.get_cursor(cursor.name());
if let Some(cursor) = cursor {
    println!("Total number of images: {}", cursor.image_count());
}
# Ok(())
# }
```

```rust
fn name(self: &Self) -> &'static str
```



