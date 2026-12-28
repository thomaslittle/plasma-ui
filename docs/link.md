# Link

Use [link](../plasma/link.blood) for a named navigation request. The application decides which destination it trusts and updates the visited state after accepting the request. Plasma passes only the supplied message. It never parses a URL, spawns a process or contacts a service.

```blood
let spec = plasma.LinkSpec { visited: s.reviewed }
plasma.link(mut v,"notes","View mix notes",spec,p,.OpenNotes)
```

## Interaction

- `LinkSpec` defaults to enabled, unvisited and hug width. Use `width: .Fill` or a fixed width for a wrapping label. The underline spans the content width of that target. The whole target, including wrapped lines, is clickable.
- Use a stable key and a nonblank, localized label. The action leaf is `link_id(root)`, where root is the full scoped link ID. Tab focuses it. Enter, Space, pointer release and reader activation dispatch the same message. Disabled links keep their name, lose focusability and suppress the action.
- Set `visited: true` to change the text color while retaining the underline. The optional last argument localizes the visited description. Empty wording defaults to “Visited”. Reuse the same key for the same destination across updates.
- Manage navigation and focus in the host. [The gallery](../examples/gallery/labels.blood) focuses Return to mix when opening its local notes, then restores focus to View mix notes on return.

## Accessibility

Blood 0.0.25 has no native link role. The ordinary scene exposes a named button with a visited description. The optional Linux bridge recognizes the link's decorative sibling in the private packed copy. It exposes an ATK link with visited state and a single action when enabled. It does not implement URI discovery or an ATK Hypertext document. The [private checks](labels.md) exercise role, state, reader action, disabled navigation and focus return.
