# Drawer

[Drawer](../plasma/drawer.blood) owns the size, snap points and active pointer. The [gallery](../examples/gallery/surfaces.blood) uses a bottom [Sheet](sheet.md) for focus containment, the title and the close button. Open **Button → Surfaces → Activity**.

## Size and direction

```blood
let spec = plasma.DrawerSpec { edge: .Bottom, snap_points: [0.44,0.65,0.88,0.0] }
let drawer = plasma.Drawer.new(spec,viewport)
let _ = drawer.snap_to(0)
```

Use up to four fractions of the viewport's main axis. The controller sorts unique finite fractions in (0, 1] and falls back to full size when none qualify. Construction selects the largest snap. Start and End mirror in right-to-left layouts. Top and Bottom stay physical.

Use `bounds()` for the current panel rectangle and `size()` for its extent in logical points. `snap()` returns the committed index. `snap_count()`, `snap_point(i)` and `snap_bounds(i)` expose the resolved stops. Call `resize(viewport)` with the new logical rectangle when the window changes. A valid change cancels the drag and preserves the snap index. Invalid or unchanged rectangles leave state alone.

## Input

- Feed the handle's `ui.DragEvent` to `drawer.drag(ev,pointer)`. The pointer defaults to zero. Only its owner can move or end a session. Inspect `dragging()` and `pointer()` for capture state.
- Movement along the main axis previews a clamped size. Releasing commits the nearest snap. A tie chooses the smaller size. Below half the smallest stop, release requests closure and restores the committed size. Cancellation, nonfinite motion or `cancel()` restore the committed position.
- Pass an unmodified key to `drawer.key(key,mods)`. Arrows on the active axis step between stops. Home selects the smallest, End the largest and Escape requests closure. Keyboard changes pause during a drag.
- Handle `.Preview` and `.Snap(index)` by redrawing. On `.Close` the owner decides whether to dismiss and restore focus. `.None` needs no redraw.

The controller tracks one pointer and has no inertia or animation clock. See the [controller tests](../examples/gallery/drawer_tests.blood) and [gallery checks](../examples/gallery/surfaces_tests.blood).
