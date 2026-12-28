# Tag

Use [tag](../plasma/tag.blood) for a selectable label and `removable_tag` when the user can also remove it. Both use a compact outline that hugs the content. The removable variant adds a separate × button inside the outline.

```blood
let state = plasma.TagSpec { selected: s.audio, disabled: s.locked }
plasma.removable_tag(mut v,"audio","Audio","Remove Audio",state,p,Msg.ToggleAudio,Msg.RemoveAudio)
plasma.tag(mut v,"video","Video",plasma.TagSpec { selected: s.video },p,Msg.ToggleVideo)
```

Both fields default to false. Keep the key stable per item and update `selected` in your message handler. Removal sends only the removal message. The application decides whether to remove the item and where to move focus afterward. For example, focus the next surviving tag, then the previous one if there is no next tag, or the filter field if none remain.

## Focus and names

Pass the keyed row ID to `plasma.tag_id(root)` for selection or `plasma.tag_remove_id(root)` for removal. Selection keeps the same ID across variants. Tab visits selection then removal. Shift+Tab reverses that order. Space and Enter activate only the focused button. Disabling a tag blocks both actions and preserves its reported selection.

Use a stable visible label and a localized removal name that identifies the item. A blank label omits the entire tag. A blank removal name omits the close button. The visible × is decorative.

Selection uses the existing [toggle](toggle.md). Blood exposes a checked or unchecked button. The optional Linux bridge recognizes the toggle marker and maps selection to the pressed state. Removal remains an ordinary named button.

[Scene tests](../examples/gallery/tag_tests.blood) cover names, independent activation, focus order, both densities, disabled actions and warmed redraw allocations. They do not exercise native speech or the application's focus handoff after deletion.
