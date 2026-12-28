# Tabs

Use tabs for peer views of the same document. This example requests a view change. The host draws the matching content below the strip.

## In a view

```blood
namespace demo

pub enum Msg { Page(u64) }

pub fn draw(mut v: ui.View<Msg>, page: u64, p: plasma.Palette) {
    plasma.tabs(mut v, "pages", ["Preview", "Details"], page, p,
        { index => .Page(index) })
}
```

## API and states

`tabs` takes a key, labels, selected index, palette and message mapper. An empty list draws nothing. An invalid index leaves all buttons unselected. The strip is horizontal and has no disabled-item option. The active button has a mark. Keep the selected index valid and call `tab_id(group, i)` to focus the requested button after accepting a change.

## Keyboard

| Key | Result |
| --- | --- |
| Left / Right | Request an adjacent page with wrapping and layout direction. |
| Home / End | Request the first or last page. |
| Enter / Space | Activate the focused button. |

## Accessibility

This helper exposes selectable buttons with position and selection information. The host supplies the content. Do not assume a tab-panel association or one tab stop across the strip.

**Use** a stable page order. **Avoid** putting unrelated commands in the page list.

[Tabs source](../../plasma/controls.blood) · [Coverage](../PARITY.md)
