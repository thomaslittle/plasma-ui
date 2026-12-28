# Switch

Use a switch when the setting takes effect immediately. Pair the track and thumb with a stable label and, when needed, a short explanation.

## In a view

```blood
namespace demo

pub enum Msg { Flip }

pub fn draw(mut v: ui.View<Msg>, auto: bool, locked: bool, p: plasma.Palette) {
    let spec = plasma.SwitchSpec { checked: auto, disabled: locked }
    plasma.switch_row(mut v, "save", "Auto save",
        "Save after every edit", spec, p, .Flip)
}
```

## API and states

`switch_row` takes a key, label, detail, `SwitchSpec`, palette and message. `checked` and `disabled` default to false. Height `0.0` follows density. A positive height respects the [minimum for the row](../../plasma/density.blood). `setting_row` takes a detail and optional availability. Standalone sizes and alternate label placement are unavailable. Update the Boolean on `.Flip` and draw again. `setting` omits the detail and uses an enabled switch.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Reach or leave an enabled row. |
| Enter / Space | Send Flip once on activation. |

## Accessibility

The row button owns the switch description and checked state. The track is decoration. Avoid adding a second focus stop for the thumb.

**Use** “Auto save” in both states. **Avoid** changing the name to “Turn off auto save”.

[Switch source](../../plasma/controls.blood) · [Semantics](../semantics.md)
