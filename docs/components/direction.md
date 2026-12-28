# Direction

Set reading direction at a layout boundary so all children inherit it.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    let style = plasma.direction_style(mut v, .RightToLeft)
    v.row("actions", ui.Box { style }) { mut v =>
        plasma.button(mut v, "save", "Save", .Primary, p, .Save)
    }
}
```

## API and states

`direction_style` takes the current view, `ui.Direction` and an optional base style. Choose `.RightToLeft`, `.LeftToRight` or `.Inherit`. An inheriting root uses left-to-right. Read `reading_direction` inside the container for overlays mounted elsewhere.

## Keyboard

| Key | Result |
| --- | --- |
| Tab | Follow focus order through the controls. |
| Left / Right | Direction-aware groups mirror horizontal movement. |

## Accessibility

Direction controls geometry. Use `inline_x` or `align_popup` for logical alignment. Translate labels separately and keep IDs and logical selection order stable. Pass the resolved direction to a keyboard group with `directed`.

**Use** one source order in both directions. **Avoid** also reversing the items by hand.

[Direction guide](../direction.md) · [Source](../../plasma/direction.blood)
