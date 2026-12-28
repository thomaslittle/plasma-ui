# Toggle

Use a toggle for a command that stays pressed, such as bold text in an editor.

## In a view

```blood
namespace demo

pub enum Msg { Bold }

pub fn draw(mut v: ui.View<Msg>, bold: bool, p: plasma.Palette) {
    let spec = plasma.ToggleSpec { pressed: bold }
    plasma.toggle(mut v, "bold", "B", spec, p, .Bold, "Bold")
}
```

## API and states

`toggle` takes a key, label, `ToggleSpec`, palette, message and optional accessible `name`. A spec starts unpressed, enabled and `.Hug` wide. Set `pressed` from the current selection. Use `disabled` when the document cannot be edited. `width` can also fill the parent.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Move to or from an enabled toggle. |
| Enter / Space | Send Bold to the editor. |

## Accessibility

The visible label sits over a button. `toggle_id(root)` identifies that button. Blood 0.0.25 marks checked or adds localized unchecked text. The [optional Linux bridge](../toggle.md) exposes the pressed state. Without `name`, the button uses its visible label.

**Use** the same name in both states. **Avoid** changing “Bold” to “Remove bold” when selected.

[Toggle source](../../plasma/toggle.blood) · [Toggle Group](../toggle-group.md)
