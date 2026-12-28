# Alert

Use an inline notice when a person can continue working after reading a message.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    plasma.notice(mut v, "offline", "Working offline",
        "Changes stay on this device.", .Warning, p)
}
```

## API and states

`notice` takes a key, title, detail, `Tone` and palette. The tones are `.Info`, `.Success`, `.Warning` and `.Error`. The title and supporting text stay in the layout until the host removes them.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Skip this display element. |
| Enter / Space | No action is attached. |

## Accessibility

The title is a heading and the stripe is decorative. [Live announcements](../api.md#live-announcements) require host support. State the problem in words too. A notice alone does not send an announcement, move focus or offer a dismissal action.

**Use** a notice for information. **Avoid** waiting for a reply from a passive notice.

[Form helpers](../../plasma/forms.blood)
