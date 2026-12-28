# Standalone switch

Use `plasma.Switch` for an inline on/off setting. Use `plasma.switch_row` for
a full settings row with a second line of detail.

```blood
let audio = plasma.Switch { checked: s.audio, disabled: s.locked, rtl: v.rtl() }
audio.render(mut v,"audio","Audio output",p,.FlipAudio)

let mute = plasma.Switch { checked: s.muted, disabled: false,
    size: .Small, placement: .Hidden, rtl: v.rtl() }
mute.render(mut v,"mute","Mute microphone",p,.FlipMute)
```

The application updates `checked` when it receives the message. Keep the key
and localized label stable as the value changes. To focus the native target,
pass the entire scoped switch ID to `plasma.switch_id`. Inside a top-level
row keyed `"sound"`, use `plasma.switch_id(ui.key("sound").child("audio"))`.

## Layout

The control hugs its contents. `SwitchLabel.After` places the label after the
rail in reading order. `.Before` places it first. Pass `rtl: v.rtl()` to
follow an enclosing direction scope. The default is left to right. In RTL,
the checked thumb sits on the left and the default label appears on the left.

`.Hidden` omits the visible text while retaining the full accessible name.
Use it where the surrounding UI identifies the setting. An empty or
ASCII-whitespace-only label omits the switch in every placement.

| ButtonSize | Rail (pt) | Regular minimum height (pt) | Compact minimum height (pt) |
| --- | --- | ---: | ---: |
| Small | 26 × 16 | 24 | 24 |
| Normal (default) | 30 × 18 | 28 | 24 |
| Large | 38 × 22 | 36 | 32 |

## Interaction

The label, gap and rail share one native target. Tab focuses an enabled
switch. Space, Enter, accessible activation or a click sends the same message.
Disabled switches skip focus and activation. Blood's `describe_switch`
exposes the switch role and checked bit. Blood 0.0.25's scene speech helper
says “checked” only when the bit is set and “dimmed” when disabled.

[Scene tests](../examples/gallery/switch_tests.blood) cover layout, focus,
activation and the heap allocation counter during warmed state changes.
See the [routing checks](choices.md) for Linux host behavior.
