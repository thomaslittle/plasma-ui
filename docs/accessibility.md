# Accessibility in a Plasma app

Start with one task a person needs to finish. For a preferences window, try changing a setting, correcting an invalid field and closing the window. Check the same task with the keyboard, a screen reader and the pointer.

## Give each control a stable identity

Keep the same view key across redraws. If a list can change order, use the item's identity instead of its position. Use a short visible label that describes the action or setting. Keep changing values out of that label when the control has a separate value.

| Intent | Control | What to check |
| --- | --- | --- |
| Run a command | `button` or `button_with` | A disabled command stays visible and Tab skips it. Track one activation per press. |
| Turn a setting on or off | `setting` or `switch_row` | The name stays fixed when checked changes. The track and caption should not add extra stops. |
| Select some or all items | `checkbox` or `checkbox_with` | Test the empty, mixed and checked states. Blood exposes a switch role. Mixed uses a clear checked bit and the value `mixed`. |
| Correct a value | `field` | Pass the current note on each draw. The ordinary scene appends the note to the accessible name. The value contains only the editable text. |
| Adjust a quantity | `slider` | Supply a formatted value with units. Check Home, End and arrows. Blood 0.0.25 exposes a button with range information in the generic desktop tree. |
| Choose one item | `segments` | Check the selected button. The group does not provide native radio semantics. |

See the [scene checks](semantics.md#scene-contracts), [field API](api.md#accessible-fields-and-checks) and [slider tests](slider.md).

## Decide where focus goes

1. Follow the task order with Tab. Reverse it with Shift+Tab. Keep the focus indicator visible in both densities, including when the focused item scrolls.
2. Inside a group, decide whether moving focus changes the selection. In **Keyboard navigation**, press Ctrl+K and Right. Focus moves to Move while Select stays active. Right again skips disabled Erase. Enter selects Draw. Try [right-to-left navigation](keyboard.md#exercise-the-example) too.
3. Store the opener when showing a modal. Keep Tab inside the active scope. For an [alert dialog](alert-dialog.md#contract), start on Cancel and name the consequence of accepting. Escape cancels. Clicking outside leaves it open.
4. Close the top scope first. If its opener disappeared, choose an enabled neighbor or a useful fallback. In [Focus management](management.md#try-it), manage Inbox, press Shift+Tab and open Remove view. Escape twice should reach Remove view and then Inbox. Repeat and confirm to exercise the removed-opener path.

The [focus trap](focus.md#behavior) handles containment. The [focus manager](api.md#focus-management) handles transitions between scopes. The app still chooses the next target when it removes a focused field.

## Announce a result once

After a change succeeds, update the visible status and pass the same short message to `root.notify`. It decides whether to announce. The host must forward each non-`.Silent` result to `window.a11y_announce_bytes` or, with the optional Linux bridge, `bridge.announce`. Keep announcements outside draw and input probes. Use a polite notice for routine progress. Reserve interruptions for errors that require attention. The Linux bridge separates a field note from its name with `described-by`. Use a `.Validation` announcement to speak the error. Listen for repetition on hosts that read both the note and the announcement.

See [live announcements](api.md#live-announcements) and the [Orca speech observations](semantics.md#window-lifecycle-and-orca-speech). Counting accessibility events alone cannot establish what a person hears.

## Check the desktop integration

On Linux, follow the [bridge setup](api.md#optional-linux-screen-reader-bridge) and start `./run.sh --accessible`. The ordinary gallery does not start the AT-SPI bridge. In the accessible gallery, listen for the window name, control names, selection and changes. Try activation from the assistive client as well as from the keyboard.

| Check | Evidence | Boundary |
| --- | --- | --- |
| Names, states and focus after redraw | [Scene tests](../examples/gallery/semantics_tests.blood) | A scene test cannot check spoken output. |
| A client can inspect and activate a control | [External client](semantics.md#external-client) and [activation](semantics.md#assistive-activation) | The application must enable the bridge. |
| A screen reader speaks the result | [Orca on X11](semantics.md#window-lifecycle-and-orca-speech) | The Wayland evidence uses a separate client. Repeat the task on the target desktop. |

Repeat with a light, dark and high-contrast palette. Check that selection and errors remain recognizable without color. Try [reduced motion](api.md#motion) and confirm that focus and the final state still arrive. Record the platform, desktop session, reader version, theme, density, input sequence and observed result with any failure.
