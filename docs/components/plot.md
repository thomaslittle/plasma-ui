# Plot

Use a fixed-width activity strip when the available inner width is known. The helper draws a single series of bars.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    plasma.activity(mut v, "queue", "Queue depth", "items", [0, 1, 4, 2], p, 240.0)
}
```

## API and states

Supply `activity` with a key, label, unit, unsigned samples and palette. Positive `plot_width` draws one canvas with 40 slots. Zero uses flexible layout. Each plot scales to its own visible peak. A zero gets a short baseline mark.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Skip this display element. |
| Enter / Space | No action is attached. |

## Accessibility

The legend shows the count and peak. The plot provides no hit targets, axis navigation or accessible data table. Keep units in the header and offer the underlying values elsewhere.

**Use** a known inner width after subtracting padding. **Avoid** comparing bar heights across plots with different peaks.

[Activity source](../../plasma/activity.blood) · [Chart](chart.md)
