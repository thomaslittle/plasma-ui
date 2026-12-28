# Toast

Render one notification in the current column. Use a stable key for the
lifetime of the notification and supply localized text, including the
dismiss button.

```blood
let toast = plasma.Toast {
    title: "Profile saved", detail: "Changes are live.", tone: .Success,
    action: "Undo", dismiss: "Dismiss"
}
toast.render(mut v,"saved",p,.Undo,.Dismiss)
```

The application defines both messages. The first button sends the action
message and the second sends dismissal. The application decides when to
remove the toast and where to restore focus if a focused button disappears.
Rendering leaves focus alone.

- The title is a heading. Include the outcome in the words so the tone
  color is supplemental. Empty detail omits the text node.
- An empty action omits the button. Pass both messages even in this case.
  Setting `disabled` disables only the action. Dismissal stays available
  and defaults to “Dismiss” for an omitted or empty label.
- Tab visits the enabled action and then dismissal. Enter and Space use
  native button activation. Pass the **toast root ID** to
  `plasma.toast_action_id(id)` and `plasma.toast_dismiss_id(id)`.
  For the example the root is `column_id.child("saved")`.

## Sizing

Allow at least 260 logical points of content width. The panel fills up to
420 points. Title and detail wrap above a row of equal-width buttons.
Keep translated button names short enough for one line. A lone dismissal
uses the entire row. Height follows the copy, so longer messages can exceed
the 144-point gallery budget for short strings.

## Announcements and lifetime

After committing a change, pass `toast.priority()` and the localized
message to the host's [announcement handling](semantics.md). Error maps to
`.Validation` (assertive). Info, Success and Warning map to `.Status`
(polite). Clear the announcement state on removal so the same text can
be announced again. The host owns any queue, timeout and placement.
Rendering neither polls the host nor emits announcements.

## Gallery verification

Open **Status → Notifications**. Save mix uses a five-second timeout. Remove and Sync stay visible until a user selects Undo, Retry or Dismiss. Repeated requests refresh the matching item in its original position. The [gallery](../examples/gallery/notifications.blood) draws the current head in a nonmodal portal. It pauses the [queue](toast-queue.md) while the pointer is over the panel, either button is focused or the window has lost focus. Escape dismisses only from a toast button. A button action returns focus to the matching trigger. Timed expiry leaves unrelated focus in place.

**Measured on 2026-12-27, Linux, Blood 0.0.25.** [Queue tests](../examples/gallery/toast_queue_tests.blood) exercise capacity, saturation, clock reversal, paused promotion and rejection of stale events. [Control tests](../examples/gallery/toast_tests.blood) cover the disabled and missing action, localized buttons and heading semantics. [Gallery tests](../examples/gallery/notifications_tests.blood) check promotion, teardown, focus return and live priority across two widths, three themes and two densities.

The [private Xvfb exercise](../scripts/native/theme/toasts.py) uses AT-SPI to locate controls and XTest for keyboard and pointer input. It passed at 820 × 486 and 480 × 470 in dark regular, light compact and high contrast regular. The [18 captures](screenshots/README.md#notifications) show a queue with two waiting items, an Undo action and a focused Retry. In the dark wide run, hover followed by focus kept a five-second notification visible for more than five seconds. Moving focus away let it expire.

### Linux screen reader

On the first run Orca spoke the button receiving focus but skipped the promoted error. The [accessible gallery](../examples/accessible/main.blood) now waits 150 ms after committing a new notification before sending it to the host. This deadline applies only to the notification demo. It uses the window poll, clears on removal and replaces superseded messages with the current one.

**Measured on the private accessibility bus and at the speech synthesis command boundary.** Save mix issued one polite notification. Repeating Save mix and queuing Sync produced no additional notification. Dismiss returned focus to Save mix and the promoted “Sync failed” message was announced once at assertive priority. Retry restored Sync focus and “Sync complete” was announced once at polite priority. The test checks synthesis commands. Physical audio and reader behavior on other platforms remain unverified.

The combined gallery passed 198 tests on Blood 0.0.25. Input Overlay passed 67 tests and its private demo with the local library. These controls have no committed Git dependency verification yet. The consumer's pinned snapshot was unchanged.

## Cost

**Measured in release mode.** The [headless probe](../scripts/native/toasts.blood) runs the same 820 × 486 gallery with a fake shell and outline text. Each path warms up for 60 updates and measures 1,200 updates per run. Across three runs each, Status cycling took a median 59.828 µs per update. The six-step save, remove, sync, dismiss, undo and dismiss sequence took 60.119 µs per update. Both paths reported zero Blood heap allocations. These times include scene updates and live-region decisions. They exclude the GPU, window system and speech synthesis.

**Measured in the plain gallery** against the preceding local milestone 2.4 release on Blood 0.0.25. One private run per build used three seconds idle, 2.5 seconds of the existing simulation, then three seconds stopped.

| Metric | Before | With notifications |
| --- | ---: | ---: |
| Executable bytes | 1,837,520 | 1,849,808 |
| Initial RSS in KiB | 233,552 | 233,568 |
| Idle CPU, percent of one core | 0.00680 | 0.00696 |
| Running CPU, percent of one core | 2.57510 | 2.53536 |
| Frames, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

The executable grew by 12 KiB. The individual CPU and memory samples are too limited to establish a trend.

**Measured with the Linux reader adapter enabled.** One three-second idle sample per wide theme with Retry focused recorded zero presentations and zero failures. The process woke once or twice per sample. Process-wide allocation requests were 61 in dark, two in light and zero in high contrast. Their source was not isolated. The Blood heap counter in the headless probe measures a narrower scope.

## Reproducing the checks

Run from the repository root with Blood 0.0.25 and the Linux prerequisites in the [setup guide](../README.md#verify). The two theme checks start private Xvfb sessions.

```bash
flock "$HOME/.cache/blood-heavy.lock" ./run.sh --test
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build accessible
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --toasts
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --toasts-speech
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build toasts
flock "$HOME/.cache/blood-heavy.lock" build/native/toasts
flock "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```
