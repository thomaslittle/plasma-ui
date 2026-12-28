# Studio Mix actions

Open **Button → Actions** in the [gallery](../examples/gallery/actions.blood). The example uses local state and sends no audio commands. The adjacent Surfaces button opens the existing hover and panel demos.

| Control | Exercise | Expected result |
| --- | --- | --- |
| [Button](button.md) | Press Save mix, Tab to the plus and press Space. Select Simulate load. | The plus has the accessible name Add channel. The Save mix button shows Saving, keeps its name and rejects activation. Finish restores it. |
| [Button Group](button-group.md) | Tab from Simulate load into Transport. Use Right and then Enter. | Focus skips Record and reaches Stop. Only activation changes the playback readout. |
| [Toggle Group](toggle-group.md) | Tab through the mode selector to Voice. Press Right and Space. | Music joins Voice in Multiple mode. Optional permits clearing the last choice. Required keeps one choice. |
| Both groups | Choose Vertical. Shift+Tab into Monitor, then use Up or Down. | Each group remembers its own enabled stop. The same keys identify the buttons after the axis changes. |

The host owns selection and activation. When changing from Multiple to Optional it keeps the first selected channel. Entering Required with nothing selected picks Voice. Disabling an action also removes its native activation route. The host rejects stale Save messages while busy.

## Running the checks

Use the Linux [setup guide](../README.md#verify). The gallery tests cover both densities and all three themes. The [private driver](../scripts/native/theme/actions.py) exercises the optional Linux accessibility adapter with XTest. All native windows use isolated Xvfb sessions.

```bash
flock "$HOME/.cache/blood-heavy.lock" ./run.sh --test
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build accessible
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --actions
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --actions-speech
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build actions
flock "$HOME/.cache/blood-heavy.lock" build/native/actions
flock "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

[Button scene tests](../examples/gallery/button_variant_tests.blood) cover pointer cancellation, loading, density and focus. The [joined button](../examples/gallery/button_group_tests.blood) and [toggle](../examples/gallery/toggle_group_tests.blood) fixtures exercise both directions and axes. The [combined tests](../examples/gallery/actions_tests.blood) cover entry and exit through the shared mode selector, changes in selection policy, layout bounds and warmed redraws.

## Private checks

**Measured on 2026-12-27 with Blood 0.0.25.** Both private window widths passed in dark regular, light compact and high contrast regular. The [18 screenshots](screenshots/README.md#actions-and-toggles) capture loading, multiple selection and vertical layout. Loading kept Save mix as the accessible name, exposed Saving as its description and removed activation. The disabled Record item was skipped. The Linux bridge exposed the three monitor choices as toggle buttons with pressed states.

The private driver sampled three seconds idle with Music focused, then toggled Music eight times using Space. CPU is the process CPU time for those eight keys divided by eight. The presentation time is part of that value. Allocation requests cover the whole native process, including graphics and reader services.

| Theme | Idle frames | Idle wakeups | Idle allocations | Frames for eight keys | CPU per key (ms) | Presentation per key (ms) | Allocations for eight keys |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 9.572 | 8.631 | 1228 |
| Light | 0 | 1 | 0 | 8 | 9.350 | 8.403 | 1236 |
| Contrast | 0 | 1 | 2 | 8 | 10.086 | 9.074 | 1228 |

**Measured with Orca in private Xvfb.** Tab reached the plus and emitted “Add channel” and “button.” The next stops were Simulate load and Play. Right moved to Stop without announcing the disabled Record item. Tab reached Multiple and then Voice, which was announced as pressed. Right reached Music, announced as unpressed. Space produced a single pressed state report. The driver checks speech synthesis commands and AT-SPI state. Physical audio and other readers were not verified.

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/actions.blood) uses an 820 × 486 fake shell with outline text. After 60 warm-up updates per path, each of three runs measured 1,200 updates. The basic path alternates Add item and Clear. Both grouped paths alternate loading, playback and monitor changes with the same six-message sequence. Times include application dispatch, focus commands and scene updates. They exclude platform input, speech, window presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Buttons | 45.521 | 0 |
| Horizontal | 58.981 | 0 |
| Vertical | 57.593 | 0 |

**Measured with the plain gallery in private Xvfb.** The baseline is the local notification release immediately before this batch. The new executable grew by 20,480 bytes. Each build ran once, idle for three seconds, with the existing simulation running for 2.5 seconds and then stopped for three seconds.

| Metric | Before | With action groups |
| --- | ---: | ---: |
| Release bytes | 1,849,808 | 1,870,288 |
| Initial RSS in KiB | 233,548 | 233,224 |
| Idle CPU as percent of one core | 0.00596 | 0.00596 |
| Running CPU as percent of one core | 2.43344 | 2.30327 |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

One run per build cannot establish a CPU or memory trend. The warmed scene tests also measured zero new Blood heap allocations across 100 forced redraws per layout. These counters cover a narrower scope than process-wide native allocations.

## Compatibility

The combined tree passed `blood check`, both lints and 207 gallery tests. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The consumer snapshot stayed unchanged. Resolution of these APIs from a new Git revision remains unverified.
