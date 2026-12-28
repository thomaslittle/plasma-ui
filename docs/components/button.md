# Button

Use a button for one action. Here the app can save a draft only after an edit.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, changed: bool, p: plasma.Palette) {
    let spec = plasma.ButtonSpec { kind: .Primary, disabled: !changed }
    plasma.button_with(mut v, "save", "Save draft", spec, p, .Save)
}
```

## API and states

`button` takes a stable key, a visible label, an `Action`, the palette and a message. `button_with` replaces the action argument with `ButtonSpec`. Its defaults are `.Normal`, `.Hug`, height `0.0` (use density) and enabled. Choose `.Primary`, `.Quiet`, `.Warning` or `.Danger` to match the action. The control draws hover, press and focus feedback. Loading and icon-only naming need application support.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Move between enabled controls. |
| Enter / Space | Send the focused button's message. |

## Accessibility

The visible label names the button. A disabled button leaves the tab order and rejects activation. Guard the save operation in the handler too, in case state changed after drawing.

**Use** a precise verb such as “Delete draft”. **Avoid** relying on the danger color to explain what “OK” will do.

[Button source](../../plasma/controls.blood) · [Consumer tests](../../examples/gallery/consumer_tests.blood)
