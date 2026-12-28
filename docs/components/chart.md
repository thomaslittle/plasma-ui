# Chart

Show a current count and a short history with activity bars. Use equally spaced samples in chronological order.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    plasma.activity(mut v, "files", "Import rate", "files/s", [2, 5, 3], p)
}
```

## API and states

`activity` takes a stable key, label, unit, unsigned samples, palette and optional `plot_width`. The header shows the latest value or a localized empty message. The strip keeps the last 40 samples. Use `Labels.activity` to supply a locale.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Skip this display element. |
| Enter / Space | No action is attached. |

## Accessibility

The bars are decorative. The legend shows sample count and peak as text. Supply a text summary when the trend matters and a table when people need exact readings.

**Use** an empty slice for no data. **Avoid** substituting zero for an unknown value.

[Activity source](../../plasma/activity.blood)
