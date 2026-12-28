# Settings

Add a single preference with a short description of its effect. The host owns the setting and any storage.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, keep: bool, p: plasma.Palette) {
    plasma.setting_row(mut v, "drafts", "Keep drafts",
        "Store unfinished edits on this device", keep, 0.0, p, .Save)
}
```

## API and states

`setting` takes a key, label, checked Boolean, palette and message. `setting_row` adds detail, height and optional availability. Height zero follows density. A positive height respects the [row minimum](../../plasma/density.blood). See `switch_row` for the equivalent spec. `.Disabled` keeps the value visible but prevents activation. The default is `.Enabled`.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Visit enabled preferences. |
| Enter / Space | Request a change. Redraw from the accepted value. |

## Accessibility

The button reports the switch state. Include the reason in the detail when another setting makes this row unavailable.

**Use** a short label and explain dependencies. **Avoid** assuming that the row saves preferences or implements search and reset.

[Control helpers](../../plasma/controls.blood)
