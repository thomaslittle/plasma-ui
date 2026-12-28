# Popup

Anchor a nonmodal panel to a control. Use this primitive when the application supplies its own surface and actions.

## In a view

```blood
namespace demo

pub fn request(root: plasma.RootView, host: ui.Id,
    trigger: ui.Id) -> plasma.PopupOpen {
    let popup = plasma.Popup.new(host, trigger, "tools")
    popup.request(root)
}
```

## API and states

`Popup.new` takes host ID, trigger ID and a nonempty destination key. Keep that key for `render`. Capture `request(root)` at activation. `open` needs the request, current placement, parent and child targets, optional initial target and overlay policy. Missing placement leaves the panel closed. Drawing alone does not handle Escape or outside clicks. Call `Popup.host` before ordinary dispatch and send `.Request` to the handler. Only `.Pass` continues.

## Keyboard

| Key | Result |
| --- | --- |
| Enter / Space on the trigger | Ask the host to open the panel. |
| Tab / Shift+Tab | Follow the enabled targets without a modal trap. |
| Escape | Request dismissal according to policy. |

## Accessibility

Name the panel and supply live targets. `layer` identifies an active panel. `registered` also finds a covered one for teardown. A focus departure can retain the newly focused destination.

**Use** a fresh placement after resize. **Avoid** treating a stored opening request as permission to reopen a retired panel.

[Popup contract](../popup.md) · [Placement](../placement.md)
