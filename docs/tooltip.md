# Tooltip

## Contract

[plasma/tooltip.blood](../plasma/tooltip.blood) supplies a small visibility controller, a pass-through text surface and a trigger description helper. The application owns hover and focus input, pointer events, Escape routing and which trigger is active. The controller owns no frames and schedules at most one hover deadline.

```blood
plasma.Tooltip.new() -> plasma.Tooltip
tip.observe(now_ns: u64, input: plasma.TooltipInput) -> bool
tip.dismiss() -> bool
tip.reset()
tip.visible() -> bool
tip.wakeup() -> ui.Wakeup

plasma.Tooltip.surface(mut v,root,key,portal,offer,text,p) -> bool
plasma.Tooltip.describe(mut v,text)
```

- `new()` starts hidden and idle. `observe` takes monotonic nanoseconds and the trigger's current hover and focus state. It returns `true` only when visibility changed.
- Keyboard focus shows immediately and cancels any hover timer. Hover arms one deadline 500 ms (`500_000_000` ns) after entry. Showing, leaving or blurring clears the deadline. A blur while hover is still pending withdraws immediately and starts the hover delay again. An already hover-shown tooltip stays while hover remains.
- `wakeup()` is `.At { deadline_ns }` only while a hover delay is pending. It is `.Idle` while hidden, visible or latched. After display there is no repeating timer.
- `dismiss()` withdraws a visible tooltip and returns `true`. If hover or focus is active it sets a latch that cancels the deadline, keeps `wakeup()` idle and suppresses reopening even if the active state is observed again. The latch clears once neither hover nor focus remains. Calling `dismiss()` while inactive does not latch. `reset()` clears everything.
- `surface()` takes a committed `Placement` offer and renders the text in a nonmodal `Portal`. It is an overlay with `blocks_input: false`, so pointer input reaches controls underneath. The panel and text are decorative and add no focus stop, action or accessibility node. Fixed panel bounds wrap and clip the text inside `out.rect`, including a shrunk tight-space offer. Missing offers, nonpositive or nonfinite rectangles, empty text or rejected portal conditions render nothing and return `false`. Call it last in the content plane, after the trigger and its Portal origin, and recompute the offer after scene or layout changes.
- `describe()` calls `View.describe(0u8, text)` on the button just declared. Call it immediately after `button` or `button_with`. It keeps the button's visible name, action, disabled flags and Tab position unchanged. The description is the accessible value. Empty text is a no-op. The surface stays decorative so screen readers do not announce the text twice.

## Usage

```blood
let tip = plasma.Tooltip.new()

// On host hover/focus changes and Escape:
let now = std.perf.now_ns()
let changed = s.tip.observe(now,plasma.TooltipInput { hover: hovered,focus: focused })
if escape { changed = s.tip.dismiss() || changed }
if changed { scene.invalidate() }
let wake = s.tip.wakeup()

// In the content plane, after the trigger:
plasma.button_with(mut v,"copy","Copy",spec,p,.Copy)
plasma.Tooltip.describe(mut v,"Copies the current sample to the clipboard.")

// After stepping the scene, derive the offer from committed geometry:
let spec = plasma.Placement { gap: 6.0, align: .Center }
let offer = spec.at(scene,trigger_id,ui.Size { w: 220.0,h: 28.0 })

// Draw the surface last, only while visible:
let host = ui.key("shell")
if s.tip.visible() {
    let portal = plasma.Portal { host, origin: trigger_id, owner: s.root.current() }
    let _ = plasma.Tooltip.surface(mut v,s.root,"tip",portal,offer,
        "Copies the current sample to the clipboard.",s.palette())
}
```

The `Placement` spec should select the preferred side, gap, inset, direction and alignment for the trigger. `Placement.at` returns no offer when safe geometry cannot be found. Keep the tooltip hidden and discard that offer. The caller picks the requested size and wraps or abbreviates long copy. A tighter offer is clipped within its safe rectangle.

## Limits

- Blood 0.0.25 has no Tooltip role or described-by field. `describe` puts the text in the trigger's accessible value, which is the available descriptive association; the optional Linux bridge can map it to a platform description later.
- `surface` is nonmodal and requires the window-root Portal contract, so it does not render over a modal dialog or outside the root stack. It adds no focus restoration, outside dismissal, hover card path or automatic text measurement.
- Tests cover the fake clock state machine, Escape latch, pass-through pointer input, description/Tab stability and tight or missing offers in [tooltip_tests.blood](../examples/gallery/tooltip_tests.blood). In the gallery open **Button → Surfaces** and focus Save or hover for half a second.
