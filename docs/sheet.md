# Sheet

A controlled edge modal built from the existing [Portal](portal.md),
[RootView](stack.md), focus and [DismissableLayer](layer.md) primitives. The
application owns visibility, focus order and data. The sheet keeps its title,
optional description and localized Close above one scrolling body.

```blood
pub struct Sheet {
    title: str
    description: str = ""
    edge: Edge = .End
    size: f32 = 360.0
    direction: ui.Direction = .Inherit
    outside: bool = true
    escape: bool = true
}
```

`edge` uses the shared logical `Edge` type. `Start` and `End` mirror under
`RightToLeft`; `Above` and `Below` never mirror. `size` is the panel thickness:
width for `Start`/`End`, height for `Above`/`Below`. Non-positive or non-finite
sizes fall back to 360. Every size clamps to the viewport. `direction: .Inherit`
resolves from the current view; pass an explicit direction when rendering in
the window root for an RTL application.

## Public API

```blood
pub fn sheet_bounds(edge: Edge, direction: ui.Direction,
    viewport: ui.Rect, size: f32) -> ui.Rect
pub fn sheet_body(owner: ui.Id) -> ui.Id

pub fn Sheet.dismiss<Msg>(s: Sheet, mut root: RootView, mut cmds: ui.Cmds<Msg>,
    request: DismissRequest, parent: [FocusTarget]) -> bool
pub fn Sheet.render<Msg>(s: Sheet, mut v: ui.View<Msg>, root: RootView,
    portal: Portal, key: str, p: Palette, words: Labels,
    send: |DismissRequest| -> Msg, body: |mut ui.View<Msg>| -> ()) -> bool

pub fn sheet_reveal<Msg>(mut scene: ui.Scene<Msg>, root: RootView,
    owner: FocusScope) -> bool
pub fn sheet_page<Msg>(mut scene: ui.Scene<Msg>, root: RootView,
    owner: FocusScope, up: bool) -> bool
pub fn sheet_tab<Msg>(mut scene: ui.Scene<Msg>, root: RootView,
    owner: FocusScope, order: [FocusTarget], reverse: bool) -> Option<ui.Id>
```

`sheet_bounds` returns the physical panel rectangle inside a viewport and is
useful for geometry checks or custom hosts. `sheet_body` is the single scroll
viewport ID used by the scroll helpers.

## Usage

Open the modal with `RootView.enter` using the destination key and a current
parent focus snapshot. Include `plasma.focus_close_id(key)` in the child order;
it is the safe first target.

```blood
let spec = plasma.Sheet {
    title: "Workspace details",
    description: "Choose visible columns.",
    edge: .End,
    size: 320.0,
    direction: if rtl { .RightToLeft } else { .LeftToRight }
}
let host = ui.key("shell")
let key = host.child("details")
let entry = plasma.FocusEntry { key, opener }
let children = [plasma.FocusTarget { id: plasma.focus_close_id(key) },
    plasma.FocusTarget { id: plasma.sheet_body(key).child("apply") }]
let _ = root.enter(mut cmds, root.current(), entry, parent_order, children)
```

Render in the active Layer plane after the persistent origin, usually inside
`RootView.render`'s `.Layer(owner)` branch. Recompute geometry every frame.

```blood
let portal = plasma.Portal { host, origin: opener, owner }
let drawn = spec.render(mut v, root, portal, "details", p, words,
    { request => .SheetDismiss(request) }) { mut v =>
    plasma.button(mut v, "apply", "Apply", .Primary, p, .Apply)
}
```

Dispatch dismissals through `spec.dismiss`. Both `outside` and `escape` default
to true; setting either to false vetoes that request reason. Explicit Close is
always available. Validate the current owner before applying other actions.

```blood
if msg is .SheetDismiss(request) {
    let accepted = spec.dismiss(mut root, mut cmds, request, parent_order)
}
```

For native pointer dismissal, route the top layer through `DismissGesture` and
send its requests to the same handler. For a long body, call `sheet_tab` before
native Tab routing and dispatch the returned ID with `cmds.focus` in the same
event; use `sheet_page` for Page Up/Page Down and `sheet_reveal` once after a
resize or custom initial focus. The caller supplies the complete enabled order,
including Close.

## Limits

- No internal open state, timers or animation; the host owns lifecycle, focus
  capture and message dispatch.
- One scroll body. Nested scrolls and virtualized children need their own
  keyboard navigation.
- No drag gesture, snap points or resize handle; use Drawer for those.
- An empty title or an unusable portal renders nothing and mutates no state.
- The host must supply the live enabled focus order and validate delayed
  actions. Use `root.unmount` when retiring an ancestor.

Scene and geometry tests live in
[`examples/gallery/sheet_tests.blood`](../examples/gallery/sheet_tests.blood).
