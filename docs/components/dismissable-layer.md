# Dismissable layer

Use a dismissal policy when an outside click, a focus change and an explicit Close need different treatment.

## In a view

```blood
namespace demo

pub fn allow(root: plasma.RootView, current: plasma.DismissableLayer,
    request: plasma.DismissRequest, dirty: bool) -> bool {
    if !current.accepts(root, request) { return false }
    if request.reason is .Close { return true }
    !dirty
}
```

## API and states

`DismissableLayer` takes an owner and panel ID. A base-plane surface also needs a fresh nonzero `instance` on every opening. `outside` and `escape` default to true, `focus_outside` to false. `request` carries the layer and reason. `accepts` checks the current policy and lifetime.

## Keyboard

| Key | Result |
| --- | --- |
| Escape | Let the focused child handle it before considering layer dismissal. |
| Tab / Shift+Tab | Focus departure requests dismissal only when enabled. |

## Accessibility

Keep the scrim out of the tab order. Use `DismissGesture.host` to inspect the initial press and matching release. Let `.Pass` continue, stop on `.Consume` or `.Request`, and recheck the top panel before closing.

**Use** the original request in the message handler. **Avoid** passing a vetoed outside click through to controls underneath.

[Dismissal guide](../layer.md) · [Source](../../plasma/layer.blood)
