# Vector icons

[Icon](../plasma/icon.blood) draws a square, passive Blood canvas. Choose
`Camera`, `Mic`, `Music`, `Headphones`, `Arrow`, `Check`, `Close`, `Alert`,
`Monitor` or `Sliders` from `plasma.Glyph`. The enum makes unknown glyphs a
compile-time error.

```blood
let next = plasma.Icon { glyph: .Arrow, rtl: rtl }
next.decorative(mut v,"next-mark",p)

let mic = plasma.Icon { glyph: .Mic, size: 20.0, color: .Some(p.accent) }
mic.named(mut v,"source","Microphone",p)
```

Use a stable sibling key. Use `decorative` beside equivalent text or inside a
named control. The control owns its accessible name, hit target, keyboard
handling and focus. For standalone information, pass a localized name to
`named`. It calls `describe_image` on the canvas. Empty or whitespace-only
names fall back to decorative graphics. Neither method registers a control.

Size defaults to 16 logical points in either density. Nonpositive and
nonfinite sizes fall back to 16. Positive finite sizes are clamped to 8–512
points. Reserve enough space for the square. Stroke width scales with size.
Only Arrow follows `rtl`, pointing right by default and left when set.
Pass the application's direction explicitly. The default ink follows
`p.text` on each draw. A supplied opaque RGB value overrides the palette,
so check its contrast in each theme.

The painter emits lines and arcs directly into Blood's static canvas without
building a path list or loading fonts or image assets. Blood 0.0.25 handles
these primitives in the Linux `pkg/ui/linux/shaders.wgsl.inc` stroke shader.
The icon requests no animation. If an enclosing view uses memoization,
include the glyph, size, direction, resolved color and accessible name in
its stamp.

[Scene tests](../examples/gallery/icon_tests.blood) inspect the declared
strokes, layout and accessibility tree across redraws. See the [Media checks](media.md) for native rendering, reader output and allocation costs.
