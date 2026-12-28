# Checkbox

Use a checkbox for membership in a set. A parent box can summarize a partial selection.

## In a view

```blood
namespace demo

pub enum Msg { SelectAll }

pub fn draw(mut v: ui.View<Msg>, count: u64, total: u64, p: plasma.Palette) {
    let state = if count == 0 { plasma.CheckState.Unchecked }
        else if count == total { plasma.CheckState.Checked }
        else { plasma.CheckState.Mixed }
    let spec = plasma.CheckboxSpec { state, disabled: total == 0 }
    plasma.checkbox_with(mut v, "all", "Select all", spec, p, .SelectAll)
}
```

## API and states

`checkbox` takes a Boolean. `checkbox_with` accepts a `CheckboxSpec` with `state` (`.Unchecked` by default, `.Checked` or `.Mixed`) and `disabled` (false by default). Both take the same key, label, palette and message. Decide in the handler how a mixed box resolves.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Skip disabled boxes. |
| Enter / Space | Send SelectAll. The app updates the individual choices. |

## Accessibility

Blood 0.0.25 uses switch semantics. Checked sets the checked bit, unchecked adds localized text and mixed adds the literal `mixed`. There is no separate checkbox role or native mixed flag. Check the spoken value with your bridge.

**Use** the number of selectable rows to derive the state. **Avoid** counting unavailable rows that the action cannot change.

[Checkbox source](../../plasma/controls.blood) · [Semantics](../semantics.md)
