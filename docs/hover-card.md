# Hover Card

## Usage

Hover Card is an independent controller plus an anchored renderer. It reuses
[Placement](placement.md), `Portal`, and the `Popup` identity pattern. The host
owns input routing and timer scheduling. Drawing never mutates the controller.

```blood
let card = plasma.HoverCard.new(host,trigger,"profile",
    plasma.Placement { gap: 6.0 })
let state = plasma.HoverCardState.new()

// Host input: pointer coordinates (or use hover/content/corridor separately).
if card.pointer(mut state,x,y,trigger_rect,panel_rect) is .Some(wake) {
    // Schedule one message on the host clock with wake.delay_ns().
}
// Focus, keyboard and dismissal:
let _ = card.focus(mut state,focused)
let _ = card.activate(mut state)
let _ = card.escape(mut state)

// On the scheduled message:
let _ = card.wake(mut state,wake)

// Draw last in the window root stack, after the trigger.
let drawn = s.card.render(s.state,mut v,s.root,owner,offer,plasma.Palette {}) { mut v, move _out =>
    v.text_box("body","Studio profile",.Fill,.Hug,style)
    v.button("details","Open details",msg)
}
```

Compute `offer` outside draw with `card.at(scene,size)` or
`card.place(anchor,viewport,size)`, and recompute it after geometry changes.
The trigger must already be declared in the root stack. `card.panel()` is the
panel identity for focus and hover wiring. The callback receives the `Placed`
rectangle and can use ordinary Plasma controls; content that needs a
focus-contained surface still belongs in [Popover](popover.md).

## Behavior

- Hover opens after `open_delay_ns` (default 300 ms). Focus opens immediately.
  `activate` toggles immediately for Enter or Space.
- `content` and focus retain the card. Leaving schedules the close delay
  (default 180 ms). A state change invalidates older `HoverWake` tokens.
  Clear the pending timer when `wake.current(state)` returns false.
- `hover_corridor(trigger,panel)` joins the facing edges of the two physical
  rectangles in all four directions and RTL. It is bounded by the gap and their
  overlapping cross span. `card.pointer(...)` treats the corridor as a transit
  region with one bounded grace timer (default 500 ms, never reset by repeated
  moves inside it), then closes if the pointer neither reaches the panel nor
  returns to the trigger.
- The corridor is geometry only. Rendering adds no input node in the gap; only
  the panel rectangle blocks input, so adjacent triggers keep working. Open and
  close delays are capped at 2 s and 500 ms; grace is capped at 500 ms.
- Escape closes and latches until trigger hover, panel hover and focus all
  leave. `activate` may reopen explicitly while still focused or hovered.
- `reset` clears the controller and invalidates pending wakes. Call `release`
  during owner teardown; it clears the controller once the root no longer owns
  the captured `FocusScope`. Rendering also requires a live owner and visible
  state.
- The renderer emits `overlay: true, blocks_input: true` only on the panel and
  uses Palette elevation, outline, radius, padding and density gap.

## API

```blood
pub const HOVER_CARD_OPEN_NS: u64
pub const HOVER_CARD_CLOSE_NS: u64
pub const HOVER_CARD_GRACE_NS: u64
pub const HOVER_CARD_MAX_OPEN_NS: u64
pub const HOVER_CARD_MAX_GRACE_NS: u64

pub fn HoverCard.new(host: ui.Id, trigger: ui.Id, move key: str,
    placement: Placement = Placement { gap: 6.0 },
    open_delay_ns: u64 = HOVER_CARD_OPEN_NS,
    close_delay_ns: u64 = HOVER_CARD_CLOSE_NS,
    grace_ns: u64 = HOVER_CARD_GRACE_NS) -> HoverCard
pub fn HoverCard.panel(card: HoverCard) -> ui.Id
pub fn HoverCard.trigger_id(card: HoverCard) -> ui.Id
pub fn HoverCard.place(card: HoverCard, anchor: ui.Rect, viewport: ui.Rect, size: ui.Size) -> Option<Placed>
pub fn HoverCard.at<Msg>(card: HoverCard, scene: ui.Scene<Msg>, size: ui.Size) -> Option<Placed>

pub fn HoverCardState.new() -> HoverCardState
pub fn HoverCardState.visible(s: HoverCardState) -> bool
pub fn HoverCardState.dismissed(s: HoverCardState) -> bool

pub fn hover_corridor(trigger: ui.Rect, panel: ui.Rect) -> Option<ui.Rect>
pub fn hover_corridor_contains(trigger: ui.Rect, panel: ui.Rect, x: f32, y: f32) -> bool

pub fn HoverCard.hover(card: HoverCard, mut s: HoverCardState, on: bool) -> Option<HoverWake>
pub fn HoverCard.content(card: HoverCard, mut s: HoverCardState, on: bool) -> Option<HoverWake>
pub fn HoverCard.corridor(card: HoverCard, mut s: HoverCardState, on: bool) -> Option<HoverWake>
pub fn HoverCard.focus(card: HoverCard, mut s: HoverCardState, on: bool) -> Option<HoverWake>
pub fn HoverCard.pointer(card: HoverCard, mut s: HoverCardState, x: f32, y: f32,
    trigger: ui.Rect, panel: Option<ui.Rect>) -> Option<HoverWake>
pub fn HoverCard.escape(card: HoverCard, mut s: HoverCardState) -> Option<HoverWake>
pub fn HoverCard.activate(card: HoverCard, mut s: HoverCardState) -> Option<HoverWake>
pub fn HoverCard.wake(card: HoverCard, mut s: HoverCardState, wake: HoverWake) -> bool
pub fn HoverCard.reset(card: HoverCard, mut s: HoverCardState)
pub fn HoverCard.release(card: HoverCard, mut s: HoverCardState, root: RootView, owner: FocusScope) -> bool

pub fn HoverWake.current(w: HoverWake, s: HoverCardState) -> bool
pub fn HoverWake.delay_ns(w: HoverWake) -> u64
pub fn HoverWake.open(w: HoverWake) -> bool

pub fn HoverCard.render<Msg>(card: HoverCard, s: HoverCardState, mut v: ui.View<Msg>, root: RootView,
    owner: FocusScope, offer: Option<Placed>, palette: Palette,
    body: |mut ui.View<Msg>, move Placed| -> ()) -> bool
```

## Boundaries

- The caller owns the trigger element, host event routing, timer queue and
  wake redraw. The controller does not schedule frames itself.
- `render` is nonmodal and renders only on the base window plane. A modal layer
  hides the card until the base plane returns. For modal or focus-trapped
  content use [Popover](popover.md).
- `pointer` expects window logical points and the committed trigger/panel
  rectangles. Passing a stale panel rectangle can extend or shorten the
  corridor; pass `None` while hidden.
- Controller tests live in
  `examples/gallery/hover_card_tests.blood`. They cover delayed hover,
  cancellation, stale wakes, all four corridor orientations, bounded grace,
  adjacent controls, keyboard focus retention, Escape latching, activation,
  owner release and anchored rendering. Open Button → Surfaces in the gallery to try Studio.
