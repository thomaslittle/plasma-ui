# Radio group

For one required choice, the current library offers a row of segmented buttons. Use it only when button semantics suit the task.

## In a view

```blood
namespace demo

pub enum Msg { Pick(u64) }

pub fn draw(mut v: ui.View<Msg>, unit: u64, p: plasma.Palette) {
    plasma.segments(mut v, "unit", ["Inches", "Centimeters"],
        unit, p, { i => .Pick(i) })
}
```

## API and states

`segments` takes the group key, an ordered slice of labels, a zero-based selection, the palette and an index-to-message function. An empty slice draws nothing. An invalid index leaves every button unselected. For two items `choice` uses a Boolean for the second option. There is no disabled-item argument.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Visit individual buttons. |
| Left / Right | Propose an adjacent index with wrapping. Direction follows the layout. |
| Enter / Space | Pick the focused button. |

## Accessibility

Each button reports selection and position. The group lacks a radio role, shared accessible name and single tab stop. When accepting `.Pick(i)`, the host can focus `segment_id(group, i)` so focus follows selection.

**Use** mutually exclusive, descriptive labels. **Avoid** promising radio-group navigation or screen-reader output with this fallback.

[Segment source](../../plasma/controls.blood) · [Current coverage](../PARITY.md)
