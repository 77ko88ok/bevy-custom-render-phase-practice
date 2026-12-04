**winit > platform > modifier_supplement**

# Module: platform::modifier_supplement

## Contents

**Traits**

- [`KeyEventExtModifierSupplement`](#keyeventextmodifiersupplement) - Additional methods for the `KeyEvent` which cannot be implemented on all

---

## winit::platform::modifier_supplement::KeyEventExtModifierSupplement

*Trait*

Additional methods for the `KeyEvent` which cannot be implemented on all
platforms.

**Methods:**

- `text_with_all_modifiers`: Identical to `KeyEvent::text` but this is affected by <kbd>Ctrl</kbd>.
- `key_without_modifiers`: This value ignores all modifiers including,



