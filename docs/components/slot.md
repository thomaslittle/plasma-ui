# Slot

Attach a description or binding to one existing child without adding another layout box.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, locked: bool, p: plasma.Palette) -> plasma.SlotRef {
    plasma.slot(mut v, "Draft", locked, { mut v =>
        plasma.button(mut v, "save", "Save", .Primary, p, .Save)
    })
}
```

## API and states

Pass the view, fallback value, disabled flag and child builder to `slot`. Its `SlotRef` reports `.Empty`, `.Multiple` or `.Attached`. Only the attached case supplies a usable child ID. Bind before the next sibling and check the Boolean result. `on_click` is a fallback for passive content. It fails on the example button, which already has an action. Use `map_click` to compose that action. `on_key` preserves traversal, built-in activation, editing and duplicate shortcuts.

## Keyboard

| Key | Result |
| --- | --- |
| Tab | Visit the enabled child once. |
| Enter / Space | Use the child button's original activation. |

## Accessibility

The slot preserves an existing field label or described value. It can add a disabled state, but cannot re-enable a child. Match the visible disabled styling in the child too.

**Use** one direct child, even if that child has descendants. **Avoid** binding a rejected slot to the next sibling.

[Slot guide](../slot.md) · [Source](../../plasma/slot.blood)
