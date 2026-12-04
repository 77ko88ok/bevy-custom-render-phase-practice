**winit > keyboard**

# Module: keyboard

## Contents

**Structs**

- [`ModifiersState`](#modifiersstate) - Represents the current state of the keyboard modifiers

**Enums**

- [`Key`](#key) - Key represents the meaning of a keypress.
- [`KeyCode`](#keycode) - Code representing the location of a physical key
- [`KeyLocation`](#keylocation) - The location of the key on the keyboard.
- [`ModifiersKeyState`](#modifierskeystate) - The state of the particular modifiers key.
- [`NamedKey`](#namedkey) - A [`Key::Named`] value
- [`NativeKey`](#nativekey) - Contains the platform-native logical key identifier
- [`NativeKeyCode`](#nativekeycode) - Contains the platform-native physical key identifier
- [`PhysicalKey`](#physicalkey) - Represents the location of a physical key.

---

## winit::keyboard::Key

*Enum*

Key represents the meaning of a keypress.

This is a superset of the UI Events Specification's [`KeyboardEvent.key`] with
additions:
- All simple variants are wrapped under the `Named` variant
- The `Unidentified` variant here, can still identify a key through it's `NativeKeyCode`.
- The `Dead` variant here, can specify the character which is inserted when pressing the
  dead-key twice.

[`KeyboardEvent.key`]: https://w3c.github.io/uievents-key/

**Generic Parameters:**
- Str

**Variants:**
- `Named(NamedKey)` - A simple (unparameterised) action
- `Character(Str)` - A key string that corresponds to the character typed by the user, taking into account the
- `Unidentified(NativeKey)` - This variant is used when the key cannot be translated to any other variant.
- `Dead(Option<char>)` - Contains the text representation of the dead-key when available.

**Methods:**

- `fn to_text(self: &Self) -> Option<&str>` - Convert a key to its approximate textual equivalent.
- `fn as_ref(self: &Self) -> Key<&str>` - Convert `Key::Character(SmolStr)` to `Key::Character(&str)` so you can more easily match on

**Traits:** Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &NamedKey) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &&str) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &NativeKey) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(action: NamedKey) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &str) -> bool`
- **From**
  - `fn from(code: NativeKey) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## winit::keyboard::KeyCode

*Enum*

Code representing the location of a physical key

This mostly conforms to the UI Events Specification's [`KeyboardEvent.code`] with a few
exceptions:
- The keys that the specification calls "MetaLeft" and "MetaRight" are named "SuperLeft" and
  "SuperRight" here.
- The key that the specification calls "Super" is reported as `Unidentified` here.

[`KeyboardEvent.code`]: https://w3c.github.io/uievents-code/#code-value-tables

**Variants:**
- `Backquote` - <kbd>`</kbd> on a US keyboard. This is also called a backtick or grave.
- `Backslash` - Used for both the US <kbd>\\</kbd> (on the 101-key layout) and also for the key
- `BracketLeft` - <kbd>[</kbd> on a US keyboard.
- `BracketRight` - <kbd>]</kbd> on a US keyboard.
- `Comma` - <kbd>,</kbd> on a US keyboard.
- `Digit0` - <kbd>0</kbd> on a US keyboard.
- `Digit1` - <kbd>1</kbd> on a US keyboard.
- `Digit2` - <kbd>2</kbd> on a US keyboard.
- `Digit3` - <kbd>3</kbd> on a US keyboard.
- `Digit4` - <kbd>4</kbd> on a US keyboard.
- `Digit5` - <kbd>5</kbd> on a US keyboard.
- `Digit6` - <kbd>6</kbd> on a US keyboard.
- `Digit7` - <kbd>7</kbd> on a US keyboard.
- `Digit8` - <kbd>8</kbd> on a US keyboard.
- `Digit9` - <kbd>9</kbd> on a US keyboard.
- `Equal` - <kbd>=</kbd> on a US keyboard.
- `IntlBackslash` - Located between the left <kbd>Shift</kbd> and <kbd>Z</kbd> keys.
- `IntlRo` - Located between the <kbd>/</kbd> and right <kbd>Shift</kbd> keys.
- `IntlYen` - Located between the <kbd>=</kbd> and <kbd>Backspace</kbd> keys.
- `KeyA` - <kbd>a</kbd> on a US keyboard.
- `KeyB` - <kbd>b</kbd> on a US keyboard.
- `KeyC` - <kbd>c</kbd> on a US keyboard.
- `KeyD` - <kbd>d</kbd> on a US keyboard.
- `KeyE` - <kbd>e</kbd> on a US keyboard.
- `KeyF` - <kbd>f</kbd> on a US keyboard.
- `KeyG` - <kbd>g</kbd> on a US keyboard.
- `KeyH` - <kbd>h</kbd> on a US keyboard.
- `KeyI` - <kbd>i</kbd> on a US keyboard.
- `KeyJ` - <kbd>j</kbd> on a US keyboard.
- `KeyK` - <kbd>k</kbd> on a US keyboard.
- `KeyL` - <kbd>l</kbd> on a US keyboard.
- `KeyM` - <kbd>m</kbd> on a US keyboard.
- `KeyN` - <kbd>n</kbd> on a US keyboard.
- `KeyO` - <kbd>o</kbd> on a US keyboard.
- `KeyP` - <kbd>p</kbd> on a US keyboard.
- `KeyQ` - <kbd>q</kbd> on a US keyboard.
- `KeyR` - <kbd>r</kbd> on a US keyboard.
- `KeyS` - <kbd>s</kbd> on a US keyboard.
- `KeyT` - <kbd>t</kbd> on a US keyboard.
- `KeyU` - <kbd>u</kbd> on a US keyboard.
- `KeyV` - <kbd>v</kbd> on a US keyboard.
- `KeyW` - <kbd>w</kbd> on a US keyboard.
- `KeyX` - <kbd>x</kbd> on a US keyboard.
- `KeyY` - <kbd>y</kbd> on a US keyboard.
- `KeyZ` - <kbd>z</kbd> on a US keyboard.
- `Minus` - <kbd>-</kbd> on a US keyboard.
- `Period` - <kbd>.</kbd> on a US keyboard.
- `Quote` - <kbd>'</kbd> on a US keyboard.
- `Semicolon` - <kbd>;</kbd> on a US keyboard.
- `Slash` - <kbd>/</kbd> on a US keyboard.
- `AltLeft` - <kbd>Alt</kbd>, <kbd>Option</kbd>, or <kbd>⌥</kbd>.
- `AltRight` - <kbd>Alt</kbd>, <kbd>Option</kbd>, or <kbd>⌥</kbd>.
- `Backspace` - <kbd>Backspace</kbd> or <kbd>⌫</kbd>.
- `CapsLock` - <kbd>CapsLock</kbd> or <kbd>⇪</kbd>
- `ContextMenu` - The application context menu key, which is typically found between the right
- `ControlLeft` - <kbd>Control</kbd> or <kbd>⌃</kbd>
- `ControlRight` - <kbd>Control</kbd> or <kbd>⌃</kbd>
- `Enter` - <kbd>Enter</kbd> or <kbd>↵</kbd>. Labeled <kbd>Return</kbd> on Apple keyboards.
- `SuperLeft` - The Windows, <kbd>⌘</kbd>, <kbd>Command</kbd>, or other OS symbol key.
- `SuperRight` - The Windows, <kbd>⌘</kbd>, <kbd>Command</kbd>, or other OS symbol key.
- `ShiftLeft` - <kbd>Shift</kbd> or <kbd>⇧</kbd>
- `ShiftRight` - <kbd>Shift</kbd> or <kbd>⇧</kbd>
- `Space` - <kbd> </kbd> (space)
- `Tab` - <kbd>Tab</kbd> or <kbd>⇥</kbd>
- `Convert` - Japanese: <kbd>変</kbd> (henkan)
- `KanaMode` - Japanese: <kbd>カタカナ</kbd>/<kbd>ひらがな</kbd>/<kbd>ローマ字</kbd>
- `Lang1` - Korean: HangulMode <kbd>한/영</kbd> (han/yeong)
- `Lang2` - Korean: Hanja <kbd>한</kbd> (hanja)
- `Lang3` - Japanese (word-processing keyboard): Katakana
- `Lang4` - Japanese (word-processing keyboard): Hiragana
- `Lang5` - Japanese (word-processing keyboard): Zenkaku/Hankaku
- `NonConvert` - Japanese: <kbd>無変換</kbd> (muhenkan)
- `Delete` - <kbd>⌦</kbd>. The forward delete key.
- `End` - <kbd>Page Down</kbd>, <kbd>End</kbd>, or <kbd>↘</kbd>
- `Help` - <kbd>Help</kbd>. Not present on standard PC keyboards.
- `Home` - <kbd>Home</kbd> or <kbd>↖</kbd>
- `Insert` - <kbd>Insert</kbd> or <kbd>Ins</kbd>. Not present on Apple keyboards.
- `PageDown` - <kbd>Page Down</kbd>, <kbd>PgDn</kbd>, or <kbd>⇟</kbd>
- `PageUp` - <kbd>Page Up</kbd>, <kbd>PgUp</kbd>, or <kbd>⇞</kbd>
- `ArrowDown` - <kbd>↓</kbd>
- `ArrowLeft` - <kbd>←</kbd>
- `ArrowRight` - <kbd>→</kbd>
- `ArrowUp` - <kbd>↑</kbd>
- `NumLock` - On the Mac, this is used for the numpad <kbd>Clear</kbd> key.
- `Numpad0` - <kbd>0 Ins</kbd> on a keyboard. <kbd>0</kbd> on a phone or remote control
- `Numpad1` - <kbd>1 End</kbd> on a keyboard. <kbd>1</kbd> or <kbd>1 QZ</kbd> on a phone or remote
- `Numpad2` - <kbd>2 ↓</kbd> on a keyboard. <kbd>2 ABC</kbd> on a phone or remote control
- `Numpad3` - <kbd>3 PgDn</kbd> on a keyboard. <kbd>3 DEF</kbd> on a phone or remote control
- `Numpad4` - <kbd>4 ←</kbd> on a keyboard. <kbd>4 GHI</kbd> on a phone or remote control
- `Numpad5` - <kbd>5</kbd> on a keyboard. <kbd>5 JKL</kbd> on a phone or remote control
- `Numpad6` - <kbd>6 →</kbd> on a keyboard. <kbd>6 MNO</kbd> on a phone or remote control
- `Numpad7` - <kbd>7 Home</kbd> on a keyboard. <kbd>7 PQRS</kbd> or <kbd>7 PRS</kbd> on a phone
- `Numpad8` - <kbd>8 ↑</kbd> on a keyboard. <kbd>8 TUV</kbd> on a phone or remote control
- `Numpad9` - <kbd>9 PgUp</kbd> on a keyboard. <kbd>9 WXYZ</kbd> or <kbd>9 WXY</kbd> on a phone
- `NumpadAdd` - <kbd>+</kbd>
- `NumpadBackspace` - Found on the Microsoft Natural Keyboard.
- `NumpadClear` - <kbd>C</kbd> or <kbd>A</kbd> (All Clear). Also for use with numpads that have a
- `NumpadClearEntry` - <kbd>C</kbd> (Clear Entry)
- `NumpadComma` - <kbd>,</kbd> (thousands separator). For locales where the thousands separator
- `NumpadDecimal` - <kbd>. Del</kbd>. For locales where the decimal separator is "," (e.g.,
- `NumpadDivide` - <kbd>/</kbd>
- `NumpadEnter`
- `NumpadEqual` - <kbd>=</kbd>
- `NumpadHash` - <kbd>#</kbd> on a phone or remote control device. This key is typically found
- `NumpadMemoryAdd` - <kbd>M</kbd> Add current entry to the value stored in memory.
- `NumpadMemoryClear` - <kbd>M</kbd> Clear the value stored in memory.
- `NumpadMemoryRecall` - <kbd>M</kbd> Replace the current entry with the value stored in memory.
- `NumpadMemoryStore` - <kbd>M</kbd> Replace the value stored in memory with the current entry.
- `NumpadMemorySubtract` - <kbd>M</kbd> Subtract current entry from the value stored in memory.
- `NumpadMultiply` - <kbd>*</kbd> on a keyboard. For use with numpads that provide mathematical
- `NumpadParenLeft` - <kbd>(</kbd> Found on the Microsoft Natural Keyboard.
- `NumpadParenRight` - <kbd>)</kbd> Found on the Microsoft Natural Keyboard.
- `NumpadStar` - <kbd>*</kbd> on a phone or remote control device.
- `NumpadSubtract` - <kbd>-</kbd>
- `Escape` - <kbd>Esc</kbd> or <kbd>⎋</kbd>
- `Fn` - <kbd>Fn</kbd> This is typically a hardware key that does not generate a separate code.
- `FnLock` - <kbd>FLock</kbd> or <kbd>FnLock</kbd>. Function Lock key. Found on the Microsoft
- `PrintScreen` - <kbd>PrtScr SysRq</kbd> or <kbd>Print Screen</kbd>
- `ScrollLock` - <kbd>Scroll Lock</kbd>
- `Pause` - <kbd>Pause Break</kbd>
- `BrowserBack` - Some laptops place this key to the left of the <kbd>↑</kbd> key.
- `BrowserFavorites`
- `BrowserForward` - Some laptops place this key to the right of the <kbd>↑</kbd> key.
- `BrowserHome` - The "home" button on Android.
- `BrowserRefresh`
- `BrowserSearch`
- `BrowserStop`
- `Eject` - <kbd>Eject</kbd> or <kbd>⏏</kbd>. This key is placed in the function section on some Apple
- `LaunchApp1` - Sometimes labelled <kbd>My Computer</kbd> on the keyboard
- `LaunchApp2` - Sometimes labelled <kbd>Calculator</kbd> on the keyboard
- `LaunchMail`
- `MediaPlayPause`
- `MediaSelect`
- `MediaStop`
- `MediaTrackNext`
- `MediaTrackPrevious`
- `Power` - This key is placed in the function section on some Apple keyboards, replacing the
- `Sleep`
- `AudioVolumeDown`
- `AudioVolumeMute`
- `AudioVolumeUp`
- `WakeUp`
- `Meta`
- `Hyper`
- `Turbo`
- `Abort`
- `Resume`
- `Suspend`
- `Again` - Found on Sun’s USB keyboard.
- `Copy` - Found on Sun’s USB keyboard.
- `Cut` - Found on Sun’s USB keyboard.
- `Find` - Found on Sun’s USB keyboard.
- `Open` - Found on Sun’s USB keyboard.
- `Paste` - Found on Sun’s USB keyboard.
- `Props` - Found on Sun’s USB keyboard.
- `Select` - Found on Sun’s USB keyboard.
- `Undo` - Found on Sun’s USB keyboard.
- `Hiragana` - Use for dedicated <kbd>ひらがな</kbd> key found on some Japanese word processing keyboards.
- `Katakana` - Use for dedicated <kbd>カタカナ</kbd> key found on some Japanese word processing keyboards.
- `F1` - General-purpose function key.
- `F2` - General-purpose function key.
- `F3` - General-purpose function key.
- `F4` - General-purpose function key.
- `F5` - General-purpose function key.
- `F6` - General-purpose function key.
- `F7` - General-purpose function key.
- `F8` - General-purpose function key.
- `F9` - General-purpose function key.
- `F10` - General-purpose function key.
- `F11` - General-purpose function key.
- `F12` - General-purpose function key.
- `F13` - General-purpose function key.
- `F14` - General-purpose function key.
- `F15` - General-purpose function key.
- `F16` - General-purpose function key.
- `F17` - General-purpose function key.
- `F18` - General-purpose function key.
- `F19` - General-purpose function key.
- `F20` - General-purpose function key.
- `F21` - General-purpose function key.
- `F22` - General-purpose function key.
- `F23` - General-purpose function key.
- `F24` - General-purpose function key.
- `F25` - General-purpose function key.
- `F26` - General-purpose function key.
- `F27` - General-purpose function key.
- `F28` - General-purpose function key.
- `F29` - General-purpose function key.
- `F30` - General-purpose function key.
- `F31` - General-purpose function key.
- `F32` - General-purpose function key.
- `F33` - General-purpose function key.
- `F34` - General-purpose function key.
- `F35` - General-purpose function key.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PhysicalKeyExtScancode**
  - `fn to_scancode(self: Self) -> Option<u32>`
  - `fn from_scancode(scancode: u32) -> PhysicalKey`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &PhysicalKey) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## winit::keyboard::KeyLocation

*Enum*

The location of the key on the keyboard.

Certain physical keys on the keyboard can have the same value, but are in different locations.
For instance, the Shift key can be on the left or right side of the keyboard, or the number
keys can be above the letters or on the numpad. This enum allows the user to differentiate
them.

See the documentation for the [`location`] field on the [`KeyEvent`] struct for more
information.

[`location`]: ../event/struct.KeyEvent.html#structfield.location
[`KeyEvent`]: crate::event::KeyEvent

**Variants:**
- `Standard` - The key is in its "normal" location on the keyboard.
- `Left` - The key is on the left side of the keyboard.
- `Right` - The key is on the right side of the keyboard.
- `Numpad` - The key is on the numpad.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::keyboard::ModifiersKeyState

*Enum*

The state of the particular modifiers key.

**Variants:**
- `Pressed` - The particular key is pressed.
- `Unknown` - The state of the key is unknown.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`



## winit::keyboard::ModifiersState

*Struct*

Represents the current state of the keyboard modifiers

Each flag represents a modifier and is set if this modifier is active.

**Tuple Struct**: `()`

**Methods:**

- `fn shift_key(self: &Self) -> bool` - Returns `true` if the shift key is pressed.
- `fn control_key(self: &Self) -> bool` - Returns `true` if the control key is pressed.
- `fn alt_key(self: &Self) -> bool` - Returns `true` if the alt key is pressed.
- `fn super_key(self: &Self) -> bool` - Returns `true` if the super key is pressed.
- `fn iter(self: &Self) -> $crate::iter::Iter<ModifiersState>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<ModifiersState>` - Yield a set of contained named flags values.
- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u32` - Get the underlying bits value.
- `fn from_bits(bits: u32) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u32) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u32) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.

**Traits:** Copy, PublicFlags, Eq

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **BitOr**
  - `fn bitor(self: Self, other: ModifiersState) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Flags**
  - `fn bits(self: &Self) -> u32`
  - `fn from_bits_retain(bits: u32) -> ModifiersState`
  - `fn all_named() -> ModifiersState`
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## winit::keyboard::NamedKey

*Enum*

A [`Key::Named`] value

This mostly conforms to the UI Events Specification's [`KeyboardEvent.key`] with a few
exceptions:
- The `Super` variant here, is named `Meta` in the aforementioned specification. (There's
  another key which the specification calls `Super`. That does not exist here.)
- The `Space` variant here, can be identified by the character it generates in the
  specification.

[`KeyboardEvent.key`]: https://w3c.github.io/uievents-key/

**Variants:**
- `Alt` - The `Alt` (Alternative) key.
- `AltGraph` - The Alternate Graphics (<kbd>AltGr</kbd> or <kbd>AltGraph</kbd>) key.
- `CapsLock` - The `Caps Lock` (Capital) key.
- `Control` - The `Control` or `Ctrl` key.
- `Fn` - The Function switch `Fn` key. Activating this key simultaneously with another key changes
- `FnLock` - The Function-Lock (`FnLock` or `F-Lock`) key. Activating this key switches the mode of the
- `NumLock` - The `NumLock` or Number Lock key. Used to toggle numpad mode function for interpreting
- `ScrollLock` - Toggle between scrolling and cursor movement modes.
- `Shift` - Used to enable shift modifier function for interpreting concurrent or subsequent keyboard
- `Symbol` - The Symbol modifier key (used on some virtual keyboards).
- `SymbolLock`
- `Meta`
- `Hyper`
- `Super` - Used to enable "super" modifier function for interpreting concurrent or subsequent keyboard
- `Enter` - The `Enter` or `↵` key. Used to activate current selection or accept current input. This
- `Tab` - The Horizontal Tabulation `Tab` key.
- `Space` - Used in text to insert a space between words. Usually located below the character keys.
- `ArrowDown` - Navigate or traverse downward. (`KEYCODE_DPAD_DOWN`)
- `ArrowLeft` - Navigate or traverse leftward. (`KEYCODE_DPAD_LEFT`)
- `ArrowRight` - Navigate or traverse rightward. (`KEYCODE_DPAD_RIGHT`)
- `ArrowUp` - Navigate or traverse upward. (`KEYCODE_DPAD_UP`)
- `End` - The End key, used with keyboard entry to go to the end of content (`KEYCODE_MOVE_END`).
- `Home` - The Home key, used with keyboard entry, to go to start of content (`KEYCODE_MOVE_HOME`).
- `PageDown` - Scroll down or display next page of content.
- `PageUp` - Scroll up or display previous page of content.
- `Backspace` - Used to remove the character to the left of the cursor. This key value is also used for
- `Clear` - Remove the currently selected input.
- `Copy` - Copy the current selection. (`APPCOMMAND_COPY`)
- `CrSel` - The Cursor Select key.
- `Cut` - Cut the current selection. (`APPCOMMAND_CUT`)
- `Delete` - Used to delete the character to the right of the cursor. This key value is also used for
- `EraseEof` - The Erase to End of Field key. This key deletes all characters from the current cursor
- `ExSel` - The Extend Selection (Exsel) key.
- `Insert` - Toggle between text modes for insertion or overtyping.
- `Paste` - The Paste key. (`APPCOMMAND_PASTE`)
- `Redo` - Redo the last action. (`APPCOMMAND_REDO`)
- `Undo` - Undo the last action. (`APPCOMMAND_UNDO`)
- `Accept` - The Accept (Commit, OK) key. Accept current option or input method sequence conversion.
- `Again` - Redo or repeat an action.
- `Attn` - The Attention (Attn) key.
- `Cancel`
- `ContextMenu` - Show the application’s context menu.
- `Escape` - The `Esc` key. This key was originally used to initiate an escape sequence, but is
- `Execute`
- `Find` - Open the Find dialog. (`APPCOMMAND_FIND`)
- `Help` - Open a help dialog or toggle display of help information. (`APPCOMMAND_HELP`,
- `Pause` - Pause the current state or application (as appropriate).
- `Play` - Play or resume the current state or application (as appropriate).
- `Props` - The properties (Props) key.
- `Select`
- `ZoomIn` - The ZoomIn key. (`KEYCODE_ZOOM_IN`)
- `ZoomOut` - The ZoomOut key. (`KEYCODE_ZOOM_OUT`)
- `BrightnessDown` - The Brightness Down key. Typically controls the display brightness.
- `BrightnessUp` - The Brightness Up key. Typically controls the display brightness. (`KEYCODE_BRIGHTNESS_UP`)
- `Eject` - Toggle removable media to eject (open) and insert (close) state. (`KEYCODE_MEDIA_EJECT`)
- `LogOff`
- `Power` - Toggle power state. (`KEYCODE_POWER`)
- `PowerOff` - The `PowerOff` key. Sometime called `PowerDown`.
- `PrintScreen` - Initiate print-screen function.
- `Hibernate` - The Hibernate key. This key saves the current state of the computer to disk so that it can
- `Standby` - The Standby key. This key turns off the display and places the computer into a low-power
- `WakeUp` - The WakeUp key. (`KEYCODE_WAKEUP`)
- `AllCandidates` - Initiate the multi-candidate mode.
- `Alphanumeric`
- `CodeInput` - Initiate the Code Input mode to allow characters to be entered by
- `Compose` - The Compose key, also known as "Multi_key" on the X Window System. This key acts in a
- `Convert` - Convert the current input method sequence.
- `FinalMode` - The Final Mode `Final` key used on some Asian keyboards, to enable the final mode for IMEs.
- `GroupFirst` - Switch to the first character group. (ISO/IEC 9995)
- `GroupLast` - Switch to the last character group. (ISO/IEC 9995)
- `GroupNext` - Switch to the next character group. (ISO/IEC 9995)
- `GroupPrevious` - Switch to the previous character group. (ISO/IEC 9995)
- `ModeChange` - Toggle between or cycle through input modes of IMEs.
- `NextCandidate`
- `NonConvert` - Accept current input method sequence without
- `PreviousCandidate`
- `Process`
- `SingleCandidate`
- `HangulMode` - Toggle between Hangul and English modes.
- `HanjaMode`
- `JunjaMode`
- `Eisu` - The Eisu key. This key may close the IME, but its purpose is defined by the current IME.
- `Hankaku` - The (Half-Width) Characters key.
- `Hiragana` - The Hiragana (Japanese Kana characters) key.
- `HiraganaKatakana` - The Hiragana/Katakana toggle key. (`KEYCODE_KATAKANA_HIRAGANA`)
- `KanaMode` - The Kana Mode (Kana Lock) key. This key is used to enter hiragana mode (typically from
- `KanjiMode` - The Kanji (Japanese name for ideographic characters of Chinese origin) Mode key. This key
- `Katakana` - The Katakana (Japanese Kana characters) key.
- `Romaji` - The Roman characters function key.
- `Zenkaku` - The Zenkaku (Full-Width) Characters key.
- `ZenkakuHankaku` - The Zenkaku/Hankaku (full-width/half-width) toggle key. (`KEYCODE_ZENKAKU_HANKAKU`)
- `Soft1` - General purpose virtual function key, as index 1.
- `Soft2` - General purpose virtual function key, as index 2.
- `Soft3` - General purpose virtual function key, as index 3.
- `Soft4` - General purpose virtual function key, as index 4.
- `ChannelDown` - Select next (numerically or logically) lower channel. (`APPCOMMAND_MEDIA_CHANNEL_DOWN`,
- `ChannelUp` - Select next (numerically or logically) higher channel. (`APPCOMMAND_MEDIA_CHANNEL_UP`,
- `Close` - Close the current document or message (Note: This doesn’t close the application).
- `MailForward` - Open an editor to forward the current message. (`APPCOMMAND_FORWARD_MAIL`)
- `MailReply` - Open an editor to reply to the current message. (`APPCOMMAND_REPLY_TO_MAIL`)
- `MailSend` - Send the current message. (`APPCOMMAND_SEND_MAIL`)
- `MediaClose` - Close the current media, for example to close a CD or DVD tray. (`KEYCODE_MEDIA_CLOSE`)
- `MediaFastForward` - Initiate or continue forward playback at faster than normal speed, or increase speed if
- `MediaPause` - Pause the currently playing media. (`APPCOMMAND_MEDIA_PAUSE`, `KEYCODE_MEDIA_PAUSE`)
- `MediaPlay` - Initiate or continue media playback at normal speed, if not currently playing at normal
- `MediaPlayPause` - Toggle media between play and pause states. (`APPCOMMAND_MEDIA_PLAY_PAUSE`,
- `MediaRecord` - Initiate or resume recording of currently selected media. (`APPCOMMAND_MEDIA_RECORD`,
- `MediaRewind` - Initiate or continue reverse playback at faster than normal speed, or increase speed if
- `MediaStop` - Stop media playing, pausing, forwarding, rewinding, or recording, if not already stopped.
- `MediaTrackNext` - Seek to next media or program track. (`APPCOMMAND_MEDIA_NEXTTRACK`, `KEYCODE_MEDIA_NEXT`)
- `MediaTrackPrevious` - Seek to previous media or program track. (`APPCOMMAND_MEDIA_PREVIOUSTRACK`,
- `New` - Open a new document or message. (`APPCOMMAND_NEW`)
- `Open` - Open an existing document or message. (`APPCOMMAND_OPEN`)
- `Print` - Print the current document or message. (`APPCOMMAND_PRINT`)
- `Save` - Save the current document or message. (`APPCOMMAND_SAVE`)
- `SpellCheck` - Spellcheck the current document or selection. (`APPCOMMAND_SPELL_CHECK`)
- `Key11` - The `11` key found on media numpads that
- `Key12` - The `12` key found on media numpads that
- `AudioBalanceLeft` - Adjust audio balance leftward. (`VK_AUDIO_BALANCE_LEFT`)
- `AudioBalanceRight` - Adjust audio balance rightward. (`VK_AUDIO_BALANCE_RIGHT`)
- `AudioBassBoostDown` - Decrease audio bass boost or cycle down through bass boost states. (`APPCOMMAND_BASS_DOWN`,
- `AudioBassBoostToggle` - Toggle bass boost on/off. (`APPCOMMAND_BASS_BOOST`)
- `AudioBassBoostUp` - Increase audio bass boost or cycle up through bass boost states. (`APPCOMMAND_BASS_UP`,
- `AudioFaderFront` - Adjust audio fader towards front. (`VK_FADER_FRONT`)
- `AudioFaderRear` - Adjust audio fader towards rear. (`VK_FADER_REAR`)
- `AudioSurroundModeNext` - Advance surround audio mode to next available mode. (`VK_SURROUND_MODE_NEXT`)
- `AudioTrebleDown` - Decrease treble. (`APPCOMMAND_TREBLE_DOWN`)
- `AudioTrebleUp` - Increase treble. (`APPCOMMAND_TREBLE_UP`)
- `AudioVolumeDown` - Decrease audio volume. (`APPCOMMAND_VOLUME_DOWN`, `KEYCODE_VOLUME_DOWN`)
- `AudioVolumeUp` - Increase audio volume. (`APPCOMMAND_VOLUME_UP`, `KEYCODE_VOLUME_UP`)
- `AudioVolumeMute` - Toggle between muted state and prior volume level. (`APPCOMMAND_VOLUME_MUTE`,
- `MicrophoneToggle` - Toggle the microphone on/off. (`APPCOMMAND_MIC_ON_OFF_TOGGLE`)
- `MicrophoneVolumeDown` - Decrease microphone volume. (`APPCOMMAND_MICROPHONE_VOLUME_DOWN`)
- `MicrophoneVolumeUp` - Increase microphone volume. (`APPCOMMAND_MICROPHONE_VOLUME_UP`)
- `MicrophoneVolumeMute` - Mute the microphone. (`APPCOMMAND_MICROPHONE_VOLUME_MUTE`, `KEYCODE_MUTE`)
- `SpeechCorrectionList` - Show correction list when a word is incorrectly identified. (`APPCOMMAND_CORRECTION_LIST`)
- `SpeechInputToggle` - Toggle between dictation mode and command/control mode.
- `LaunchApplication1` - The first generic "LaunchApplication" key. This is commonly associated with launching "My
- `LaunchApplication2` - The second generic "LaunchApplication" key. This is commonly associated with launching
- `LaunchCalendar` - The "Calendar" key. (`KEYCODE_CALENDAR`)
- `LaunchContacts` - The "Contacts" key. (`KEYCODE_CONTACTS`)
- `LaunchMail` - The "Mail" key. (`APPCOMMAND_LAUNCH_MAIL`)
- `LaunchMediaPlayer` - The "Media Player" key. (`APPCOMMAND_LAUNCH_MEDIA_SELECT`)
- `LaunchMusicPlayer`
- `LaunchPhone`
- `LaunchScreenSaver`
- `LaunchSpreadsheet`
- `LaunchWebBrowser`
- `LaunchWebCam`
- `LaunchWordProcessor`
- `BrowserBack` - Navigate to previous content or page in current history. (`APPCOMMAND_BROWSER_BACKWARD`)
- `BrowserFavorites` - Open the list of browser favorites. (`APPCOMMAND_BROWSER_FAVORITES`)
- `BrowserForward` - Navigate to next content or page in current history. (`APPCOMMAND_BROWSER_FORWARD`)
- `BrowserHome` - Go to the user’s preferred home page. (`APPCOMMAND_BROWSER_HOME`)
- `BrowserRefresh` - Refresh the current page or content. (`APPCOMMAND_BROWSER_REFRESH`)
- `BrowserSearch` - Call up the user’s preferred search page. (`APPCOMMAND_BROWSER_SEARCH`)
- `BrowserStop` - Stop loading the current page or content. (`APPCOMMAND_BROWSER_STOP`)
- `AppSwitch` - The Application switch key, which provides a list of recent apps to switch between.
- `Call` - The Call key. (`KEYCODE_CALL`)
- `Camera` - The Camera key. (`KEYCODE_CAMERA`)
- `CameraFocus` - The Camera focus key. (`KEYCODE_FOCUS`)
- `EndCall` - The End Call key. (`KEYCODE_ENDCALL`)
- `GoBack` - The Back key. (`KEYCODE_BACK`)
- `GoHome` - The Home key, which goes to the phone’s main screen. (`KEYCODE_HOME`)
- `HeadsetHook` - The Headset Hook key. (`KEYCODE_HEADSETHOOK`)
- `LastNumberRedial`
- `Notification` - The Notification key. (`KEYCODE_NOTIFICATION`)
- `MannerMode` - Toggle between manner mode state: silent, vibrate, ring, ... (`KEYCODE_MANNER_MODE`)
- `VoiceDial`
- `TV` - Switch to viewing TV. (`KEYCODE_TV`)
- `TV3DMode` - TV 3D Mode. (`KEYCODE_3D_MODE`)
- `TVAntennaCable` - Toggle between antenna and cable input. (`KEYCODE_TV_ANTENNA_CABLE`)
- `TVAudioDescription` - Audio description. (`KEYCODE_TV_AUDIO_DESCRIPTION`)
- `TVAudioDescriptionMixDown` - Audio description mixing volume down. (`KEYCODE_TV_AUDIO_DESCRIPTION_MIX_DOWN`)
- `TVAudioDescriptionMixUp` - Audio description mixing volume up. (`KEYCODE_TV_AUDIO_DESCRIPTION_MIX_UP`)
- `TVContentsMenu` - Contents menu. (`KEYCODE_TV_CONTENTS_MENU`)
- `TVDataService` - Contents menu. (`KEYCODE_TV_DATA_SERVICE`)
- `TVInput` - Switch the input mode on an external TV. (`KEYCODE_TV_INPUT`)
- `TVInputComponent1` - Switch to component input #1. (`KEYCODE_TV_INPUT_COMPONENT_1`)
- `TVInputComponent2` - Switch to component input #2. (`KEYCODE_TV_INPUT_COMPONENT_2`)
- `TVInputComposite1` - Switch to composite input #1. (`KEYCODE_TV_INPUT_COMPOSITE_1`)
- `TVInputComposite2` - Switch to composite input #2. (`KEYCODE_TV_INPUT_COMPOSITE_2`)
- `TVInputHDMI1` - Switch to HDMI input #1. (`KEYCODE_TV_INPUT_HDMI_1`)
- `TVInputHDMI2` - Switch to HDMI input #2. (`KEYCODE_TV_INPUT_HDMI_2`)
- `TVInputHDMI3` - Switch to HDMI input #3. (`KEYCODE_TV_INPUT_HDMI_3`)
- `TVInputHDMI4` - Switch to HDMI input #4. (`KEYCODE_TV_INPUT_HDMI_4`)
- `TVInputVGA1` - Switch to VGA input #1. (`KEYCODE_TV_INPUT_VGA_1`)
- `TVMediaContext` - Media context menu. (`KEYCODE_TV_MEDIA_CONTEXT_MENU`)
- `TVNetwork` - Toggle network. (`KEYCODE_TV_NETWORK`)
- `TVNumberEntry` - Number entry. (`KEYCODE_TV_NUMBER_ENTRY`)
- `TVPower` - Toggle the power on an external TV. (`KEYCODE_TV_POWER`)
- `TVRadioService` - Radio. (`KEYCODE_TV_RADIO_SERVICE`)
- `TVSatellite` - Satellite. (`KEYCODE_TV_SATELLITE`)
- `TVSatelliteBS` - Broadcast Satellite. (`KEYCODE_TV_SATELLITE_BS`)
- `TVSatelliteCS` - Communication Satellite. (`KEYCODE_TV_SATELLITE_CS`)
- `TVSatelliteToggle` - Toggle between available satellites. (`KEYCODE_TV_SATELLITE_SERVICE`)
- `TVTerrestrialAnalog` - Analog Terrestrial. (`KEYCODE_TV_TERRESTRIAL_ANALOG`)
- `TVTerrestrialDigital` - Digital Terrestrial. (`KEYCODE_TV_TERRESTRIAL_DIGITAL`)
- `TVTimer` - Timer programming. (`KEYCODE_TV_TIMER_PROGRAMMING`)
- `AVRInput` - Switch the input mode on an external AVR (audio/video receiver). (`KEYCODE_AVR_INPUT`)
- `AVRPower` - Toggle the power on an external AVR (audio/video receiver). (`KEYCODE_AVR_POWER`)
- `ColorF0Red` - General purpose color-coded media function key, as index 0 (red). (`VK_COLORED_KEY_0`,
- `ColorF1Green` - General purpose color-coded media function key, as index 1 (green). (`VK_COLORED_KEY_1`,
- `ColorF2Yellow` - General purpose color-coded media function key, as index 2 (yellow). (`VK_COLORED_KEY_2`,
- `ColorF3Blue` - General purpose color-coded media function key, as index 3 (blue). (`VK_COLORED_KEY_3`,
- `ColorF4Grey` - General purpose color-coded media function key, as index 4 (grey). (`VK_COLORED_KEY_4`)
- `ColorF5Brown` - General purpose color-coded media function key, as index 5 (brown). (`VK_COLORED_KEY_5`)
- `ClosedCaptionToggle` - Toggle the display of Closed Captions. (`VK_CC`, `KEYCODE_CAPTIONS`)
- `Dimmer` - Adjust brightness of device, by toggling between or cycling through states. (`VK_DIMMER`)
- `DisplaySwap` - Swap video sources. (`VK_DISPLAY_SWAP`)
- `DVR` - Select Digital Video Recorder. (`KEYCODE_DVR`)
- `Exit` - Exit the current application. (`VK_EXIT`)
- `FavoriteClear0` - Clear program or content stored as favorite 0. (`VK_CLEAR_FAVORITE_0`)
- `FavoriteClear1` - Clear program or content stored as favorite 1. (`VK_CLEAR_FAVORITE_1`)
- `FavoriteClear2` - Clear program or content stored as favorite 2. (`VK_CLEAR_FAVORITE_2`)
- `FavoriteClear3` - Clear program or content stored as favorite 3. (`VK_CLEAR_FAVORITE_3`)
- `FavoriteRecall0` - Select (recall) program or content stored as favorite 0. (`VK_RECALL_FAVORITE_0`)
- `FavoriteRecall1` - Select (recall) program or content stored as favorite 1. (`VK_RECALL_FAVORITE_1`)
- `FavoriteRecall2` - Select (recall) program or content stored as favorite 2. (`VK_RECALL_FAVORITE_2`)
- `FavoriteRecall3` - Select (recall) program or content stored as favorite 3. (`VK_RECALL_FAVORITE_3`)
- `FavoriteStore0` - Store current program or content as favorite 0. (`VK_STORE_FAVORITE_0`)
- `FavoriteStore1` - Store current program or content as favorite 1. (`VK_STORE_FAVORITE_1`)
- `FavoriteStore2` - Store current program or content as favorite 2. (`VK_STORE_FAVORITE_2`)
- `FavoriteStore3` - Store current program or content as favorite 3. (`VK_STORE_FAVORITE_3`)
- `Guide` - Toggle display of program or content guide. (`VK_GUIDE`, `KEYCODE_GUIDE`)
- `GuideNextDay` - If guide is active and displayed, then display next day’s content. (`VK_NEXT_DAY`)
- `GuidePreviousDay` - If guide is active and displayed, then display previous day’s content. (`VK_PREV_DAY`)
- `Info` - Toggle display of information about currently selected context or media. (`VK_INFO`,
- `InstantReplay` - Toggle instant replay. (`VK_INSTANT_REPLAY`)
- `Link` - Launch linked content, if available and appropriate. (`VK_LINK`)
- `ListProgram` - List the current program. (`VK_LIST`)
- `LiveContent` - Toggle display listing of currently available live content or programs. (`VK_LIVE`)
- `Lock` - Lock or unlock current content or program. (`VK_LOCK`)
- `MediaApps` - Show a list of media applications: audio/video players and image viewers. (`VK_APPS`)
- `MediaAudioTrack` - Audio track key. (`KEYCODE_MEDIA_AUDIO_TRACK`)
- `MediaLast` - Select previously selected channel or media. (`VK_LAST`, `KEYCODE_LAST_CHANNEL`)
- `MediaSkipBackward` - Skip backward to next content or program. (`KEYCODE_MEDIA_SKIP_BACKWARD`)
- `MediaSkipForward` - Skip forward to next content or program. (`VK_SKIP`, `KEYCODE_MEDIA_SKIP_FORWARD`)
- `MediaStepBackward` - Step backward to next content or program. (`KEYCODE_MEDIA_STEP_BACKWARD`)
- `MediaStepForward` - Step forward to next content or program. (`KEYCODE_MEDIA_STEP_FORWARD`)
- `MediaTopMenu` - Media top menu. (`KEYCODE_MEDIA_TOP_MENU`)
- `NavigateIn` - Navigate in. (`KEYCODE_NAVIGATE_IN`)
- `NavigateNext` - Navigate to next key. (`KEYCODE_NAVIGATE_NEXT`)
- `NavigateOut` - Navigate out. (`KEYCODE_NAVIGATE_OUT`)
- `NavigatePrevious` - Navigate to previous key. (`KEYCODE_NAVIGATE_PREVIOUS`)
- `NextFavoriteChannel` - Cycle to next favorite channel (in favorites list). (`VK_NEXT_FAVORITE_CHANNEL`)
- `NextUserProfile` - Cycle to next user profile (if there are multiple user profiles). (`VK_USER`)
- `OnDemand` - Access on-demand content or programs. (`VK_ON_DEMAND`)
- `Pairing` - Pairing key to pair devices. (`KEYCODE_PAIRING`)
- `PinPDown` - Move picture-in-picture window down. (`VK_PINP_DOWN`)
- `PinPMove` - Move picture-in-picture window. (`VK_PINP_MOVE`)
- `PinPToggle` - Toggle display of picture-in-picture window. (`VK_PINP_TOGGLE`)
- `PinPUp` - Move picture-in-picture window up. (`VK_PINP_UP`)
- `PlaySpeedDown` - Decrease media playback speed. (`VK_PLAY_SPEED_DOWN`)
- `PlaySpeedReset` - Reset playback to normal speed. (`VK_PLAY_SPEED_RESET`)
- `PlaySpeedUp` - Increase media playback speed. (`VK_PLAY_SPEED_UP`)
- `RandomToggle` - Toggle random media or content shuffle mode. (`VK_RANDOM_TOGGLE`)
- `RcLowBattery` - Not a physical key, but this key code is sent when the remote control battery is low.
- `RecordSpeedNext` - Toggle or cycle between media recording speeds. (`VK_RECORD_SPEED_NEXT`)
- `RfBypass` - Toggle RF (radio frequency) input bypass mode (pass RF input directly to the RF output).
- `ScanChannelsToggle` - Toggle scan channels mode. (`VK_SCAN_CHANNELS_TOGGLE`)
- `ScreenModeNext` - Advance display screen mode to next available mode. (`VK_SCREEN_MODE_NEXT`)
- `Settings` - Toggle display of device settings screen. (`VK_SETTINGS`, `KEYCODE_SETTINGS`)
- `SplitScreenToggle` - Toggle split screen mode. (`VK_SPLIT_SCREEN_TOGGLE`)
- `STBInput` - Switch the input mode on an external STB (set top box). (`KEYCODE_STB_INPUT`)
- `STBPower` - Toggle the power on an external STB (set top box). (`KEYCODE_STB_POWER`)
- `Subtitle` - Toggle display of subtitles, if available. (`VK_SUBTITLE`)
- `Teletext` - Toggle display of teletext, if available (`VK_TELETEXT`, `KEYCODE_TV_TELETEXT`).
- `VideoModeNext` - Advance video mode to next available mode. (`VK_VIDEO_MODE_NEXT`)
- `Wink` - Cause device to identify itself in some manner, e.g., audibly or visibly. (`VK_WINK`)
- `ZoomToggle` - Toggle between full-screen and scaled content, or alter magnification level. (`VK_ZOOM`,
- `F1` - General-purpose function key.
- `F2` - General-purpose function key.
- `F3` - General-purpose function key.
- `F4` - General-purpose function key.
- `F5` - General-purpose function key.
- `F6` - General-purpose function key.
- `F7` - General-purpose function key.
- `F8` - General-purpose function key.
- `F9` - General-purpose function key.
- `F10` - General-purpose function key.
- `F11` - General-purpose function key.
- `F12` - General-purpose function key.
- `F13` - General-purpose function key.
- `F14` - General-purpose function key.
- `F15` - General-purpose function key.
- `F16` - General-purpose function key.
- `F17` - General-purpose function key.
- `F18` - General-purpose function key.
- `F19` - General-purpose function key.
- `F20` - General-purpose function key.
- `F21` - General-purpose function key.
- `F22` - General-purpose function key.
- `F23` - General-purpose function key.
- `F24` - General-purpose function key.
- `F25` - General-purpose function key.
- `F26` - General-purpose function key.
- `F27` - General-purpose function key.
- `F28` - General-purpose function key.
- `F29` - General-purpose function key.
- `F30` - General-purpose function key.
- `F31` - General-purpose function key.
- `F32` - General-purpose function key.
- `F33` - General-purpose function key.
- `F34` - General-purpose function key.
- `F35` - General-purpose function key.

**Methods:**

- `fn to_text(self: &Self) -> Option<&str>` - Convert an action to its approximate textual equivalent.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## winit::keyboard::NativeKey

*Enum*

Contains the platform-native logical key identifier

Exactly what that means differs from platform to platform, but the values are to some degree
tied to the currently active keyboard layout. The same key on the same keyboard may also report
different values on different platforms, which is one of the reasons this is a per-platform
enum.

This enum is primarily used to store raw keysym when Winit doesn't map a given native logical
key identifier to a meaningful [`Key`] variant. This lets you use [`Key`], and let the user
define keybinds which work in the presence of identifiers we haven't mapped for you yet.

**Variants:**
- `Unidentified`
- `Android(u32)` - An Android "keycode", which is similar to a "virtual-key code" on Windows.
- `MacOS(u16)` - A macOS "scancode". There does not appear to be any direct analogue to either keysyms or
- `Windows(u16)` - A Windows "virtual-key code".
- `Xkb(u32)` - An XKB "keysym".
- `Web(SmolStr)` - A "key value string".

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, rhs: &NativeKeyCode) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &Key<Str>) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **From**
  - `fn from(code: NativeKeyCode) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`



## winit::keyboard::NativeKeyCode

*Enum*

Contains the platform-native physical key identifier

The exact values vary from platform to platform (which is part of why this is a per-platform
enum), but the values are primarily tied to the key's physical location on the keyboard.

This enum is primarily used to store raw keycodes when Winit doesn't map a given native
physical key identifier to a meaningful [`KeyCode`] variant. In the presence of identifiers we
haven't mapped for you yet, this lets you use use [`KeyCode`] to:

- Correctly match key press and release events.
- On non-web platforms, support assigning keybinds to virtually any key through a UI.

**Variants:**
- `Unidentified`
- `Android(u32)` - An Android "scancode".
- `MacOS(u16)` - A macOS "scancode".
- `Windows(u16)` - A Windows "scancode".
- `Xkb(u32)` - An XKB "keycode".

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &PhysicalKey) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &NativeKey) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## winit::keyboard::PhysicalKey

*Enum*

Represents the location of a physical key.

This type is a superset of [`KeyCode`], including an [`Unidentified`][Self::Unidentified]
variant.

**Variants:**
- `Code(KeyCode)` - A known key code
- `Unidentified(NativeKeyCode)` - This variant is used when the key cannot be translated to a [`KeyCode`]

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, rhs: &KeyCode) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(code: KeyCode) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, rhs: &NativeKeyCode) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(code: NativeKeyCode) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PhysicalKeyExtScancode**
  - `fn to_scancode(self: Self) -> Option<u32>`
  - `fn from_scancode(scancode: u32) -> PhysicalKey`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



