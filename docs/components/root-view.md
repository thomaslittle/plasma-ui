# Root View

Keep one root per window lifetime. It owns the active focus stack, panels and announcement decisions.

## In a view

```blood
namespace demo

pub fn mount(lifetime: ui.Id) -> plasma.RootView {
    plasma.RootView.new(lifetime)
}

pub fn may_handle(root: plasma.RootView, owner: plasma.FocusScope) -> bool {
    root.attached() && root.owns(owner)
}
```

## API and states

Create `RootView.new` with a fresh nonempty lifetime ID. `attached` reports whether the root can render. `render` takes the view, stack key, `Theme`, `SystemAppearance` and a callback receiving a palette and plane. A detached root draws nothing. A mounted root draws `.Content` first and only the current `.Layer` above it. `close` retires the root without focusing a closing window.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | The active surface supplies traversal. |
| Escape | Route to the active layer after its focused child. |

## Accessibility

A layer supplies its own input barrier and semantics. `notify` decides whether to announce a change. The host must deliver an accepted announcement through its bridge.

**Use** the current owner to validate delayed events. **Avoid** recycling lifetime IDs when reopening a window.

[Root guide](../root.md) · [Source](../../plasma/root.blood)
