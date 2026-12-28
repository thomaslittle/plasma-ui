# Visually hidden text

Use a persistent label for information someone can return to while browsing
the accessibility tree. Declare it on each draw, **last in an existing,
noninteractive stack** whose size is determined by its parent or fixed
dimensions. Use a unique, stable sibling key.

```blood
v.stack("page",ui.Box.fill()) { mut v =>
    v.row("actions",ui.Box { gap: 8.0 }) { mut v =>
        v.button("save","Save",1u64)
        v.button("cancel","Cancel",2u64)
    }
    plasma.visually_hidden(mut v,"destination","Saves to the shared folder")
}
```

`pub fn visually_hidden<Msg>(mut v: ui.View<Msg>, key: str, text: str)`

The example creates a separate `Label` at
`ui.key("page").child("destination")`. Updating the text keeps that ID.
An empty or ASCII-whitespace-only key or text omits the node. The helper
preserves nonblank text verbatim. It adds no action, hit target, Tab stop
or live announcement. Use the control's own accessible name for its action.
Avoid clickable ancestors and later unnamed actions in the stack because
Blood can infer their names from nearby text.

## Blood 0.0.25 constraints

- In `pkg/ui/a11y.blood`, the tree builder requires positive visible area
  and node alpha. A zero-sized child disappears. A flow child can also
  introduce a gap even at zero size. The helper returns without declaring
  anything outside a stack or when either stack dimension is `Hug`.
- Supply at least one point of visible content in each axis after padding.
  Keep fill dimensions independently constrained, including through
  ancestors that measure intrinsic content. The label occupies a fixed
  one-point square at the stack's content origin, alongside the existing
  children. Stack placement adds no sibling gap or padding. Clipping,
  decorative ancestors and modal occlusion can suppress the label.
- The zero-point font makes `pkg/ui/gpu/encode.blood` skip glyph emission.
  Ink is clear and fixed-size text measurement is disabled. The declaration
  and semantic tree still store the text. New capacity can allocate.
  The gallery tests compare control bounds, focus, actions and semantic
  names and check warmed redraw allocations for alternating short labels.
  The [Media checks](media.md) verify the one-point label in the Linux AT-SPI tree.
