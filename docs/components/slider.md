# Slider

Use a slider to adjust one bounded value. Keep the rail, thumb and formatted value in sync as the person moves through the range.

## In a view

```blood
namespace demo

pub enum Msg { Gain(f32) }

pub fn draw(mut v: ui.View<Msg>, gain: f32, p: plasma.Palette) {
    let spec = plasma.SliderSpec { min: -60.0, max: 0.0, step: 1.0, vertical: true }
    plasma.slider(mut v, "gain", "Voice", gain, "$gain dB",
        spec, p, { value => .Gain(value) })
}
```

## API and states

`slider` accepts a key, name, value, formatted text, `SliderSpec`, palette and change mapper. The default range is `0.0` to `1.0`. Step `0.0` gives continuous pointer input and one-percent key steps. Length defaults to 160 logical points. `vertical` and `disabled` default to false. Drag the thumb or click the rail. Wheel movement changes one step, with horizontal scrolling mirrored in right-to-left layouts. An invalid range disables the slider. `slider_travel` measures the distance between thumb stops.

## Keyboard

| Key | Result |
| --- | --- |
| Up / Down | Increase / decrease one step. |
| Right / Left | Increase / decrease. Horizontal sliders reverse these keys in right-to-left layouts. |
| Page Up / Page Down | Move ten steps. |
| Home / End | Jump to a bound. |
| Enter / Space | Propose one increment. |

## Accessibility

The SDK marks the range, but the [desktop tree](../slider.md#desktop-accessibility) reports a button with formatted text. There is no second thumb. Focus it with `slider_id(root)`. A disabled slider rejects changes and leaves the tab order.

**Use** a unit in the formatted value. **Avoid** rounding the stored value just to shorten its label.

[Slider source](../../plasma/slider.blood) · [Gallery checks](../slider.md)
