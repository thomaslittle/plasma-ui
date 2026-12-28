# Portal

Place an overlay at a window host while preserving the identity of its control in the original layout.

## In a view

```blood
namespace demo

pub enum Msg { Close }

pub fn draw(mut v: ui.View<Msg>, root: plasma.RootView,
    portal: plasma.Portal, p: plasma.Palette) -> bool {
    portal.render(mut v, root, "tools", plasma.PortalLayout {}, { mut v =>
        plasma.button(mut v, "close", "Close tools", .Normal, p, .Close)
    })
}
```

## API and states

A `Portal` carries a host ID, origin ID and owning `FocusScope`. Call directly in the top-level host stack after emitting a distinct origin. `render` returns false in nested containers, under a modal, for a stale owner or with an empty or duplicate destination key. `render` takes the current root, destination key, `PortalLayout` and content builder. Alignment and justification default to center with zero padding. The result reports whether the destination was accepted.

## Keyboard

| Key | Result |
| --- | --- |
| Tab | Follow the declared focusable children. |
| Escape | Requires a binding or dismissal policy from the host. |

## Accessibility

A plain portal leaves the workspace interactive. It supplies neither modal semantics nor focus containment. Use `portal.id(key)` for the destination identity.

**Use** the direction resolved at the trigger when the host differs. **Avoid** mounting a second copy of the trigger.

[Portal guide](../portal.md) · [Source](../../plasma/portal.blood)
