# Toggle group

Use segments when exactly one mode must stay selected. For independent or optional choices, use [`toggle_group`](../toggle-group.md) instead.

## In a view

```blood
namespace demo

pub enum Msg { View(u64) }

pub fn draw(mut v: ui.View<Msg>, mode: u64, p: plasma.Palette) {
    plasma.segments(mut v, "mode", ["List", "Grid", "Details"],
        mode, p, { index => .View(index) })
}
```

## API and states

`segments` builds a horizontal rail from a key, labels, selected index, palette and message mapper. An empty list draws nothing. The selected segment has a border and a different fill. This helper has no vertical layout, per-item disabling, optional clearing or multiple selection.

## Keyboard

| Key | Result |
| --- | --- |
| Left / Right | Request the adjacent choice, wrapping in layout direction. |
| Enter / Space | Request the focused choice. |
| Tab / Shift+Tab | Visit buttons individually. |

## Accessibility

The rail exposes selectable buttons with position and selected state. The host can call `segment_id` to focus the accepted index. For a single roving tab stop, use `toggle_group` with a `KeyGroup`.

**Use** labels that describe different views of the same content. **Avoid** presenting independent options as mutually exclusive.

[Segment source](../../plasma/controls.blood) · [Toggle](toggle.md)
