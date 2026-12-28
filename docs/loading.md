# Feedback and loading

Open **Activity chart → Loading** in the [gallery](../examples/gallery/loading.blood). The example steps through a simulated sample import. It opens no files. Choose **Start import** to scan with an unknown total, **Import files** to see three of eight samples, then **Finish**. Use **Simulate error** during either active stage to try Retry or Dismiss. The error is an inline message. Keyboard navigation stays available throughout.

## Alerts and focus

[`InlineAlert`](../plasma/inline_alert.blood) wraps a title and optional body in a tinted panel. Info, Success, Warning and Error share the theme's notice colors. A blank title suppresses the panel. Supply separate short labels for the optional action and dismiss buttons. These share the row equally. A disabled panel keeps the labels visible and removes both buttons from keyboard traversal. The action precedes dismissal in reading and Tab order.

Rendering never moves focus. The caller owns visibility and handles both messages. Keep focus in place when showing background information. When a focused target disappears, choose a surviving target. The gallery sends focus to Retry after the simulation controls disappear, then back to Import files on retry or Start import on dismissal. [Alert tests](../examples/gallery/inline_alert_tests.blood) cover both directions through the panel, insertion without stealing focus, disabled activation and wrapping.

Choose announcement policy independently of color. The default is silent. Use polite updates for progress milestones and completion. Reserve assertive output for an error that needs attention. Call `feedback()` outside draw and feed the result into one [announcer](../plasma/announcements.blood) per live region. Empty text re-arms a region. Clear it on removal. Avoid announcing animation frames. Use [Alert Dialog](alert-dialog.md) when a decision must block the rest of the window.

## Ranges and busy state

[`progress`](../plasma/progress.blood) takes an accessible name and localized value text. Set `ProgressSpec.current` to a measurement in the closed interval from zero to a finite positive maximum, or leave it absent for an unknown total. Invalid measurements and blank descriptions suppress the bar. The caller supplies the track length in logical points. The fill mirrors in a right-to-left scope. The [scene tests](../examples/gallery/progress_tests.blood) cover both directions, endpoints, invalid inputs and changing modes.

```blood
let spec = plasma.ProgressSpec { current: .Some(3.0),maximum: 8.0,length: width }
plasma.progress(mut v,"samples","Sample import","3 of 8",spec,p)
```

Blood 0.0.25 exposes a passive named image with formatted text. The [Linux bridge](../linux/atspi/bridge.blood) recognizes the dedicated child ID and exposes an ATK progress bar. A known total exports a read-only Value range, including changes that leave formatted text identical. An unknown total exports busy and indeterminate state without a Value interface. A [level meter](slider.md#level-indicators) keeps its existing semantics. A named [spinner](../plasma/spinner.blood) exposes an image in Blood and a busy animation in the bridge. Omit its label if another element already conveys that information.

## Motion and placeholders

The caller supplies a phase from zero to one. A single [LoadingClock](../plasma/loading_clock.blood) can drive every shape in a visible region. Call `advance(running,now_ns)` with a monotonic timestamp. Invalidate only when it returns true. Join its `wakeup()` to the host schedule. One cycle takes 30 steps of 40 ms. A late wake samples the current step, skipping missed work. Stop the clock when loading ends, or when motion is reduced. A hidden window suppresses visual wakeups through [WindowSchedule](../plasma/schedule.blood).

Pass the same reduced-motion setting to each renderer. The unknown progress segment stops in the middle, the spinner rests, the [skeleton](../plasma/skeleton.blood) stops pulsing and the [shimmer](../plasma/shimmer.blood) draws only the base. The gallery provides a local Reduce motion toggle. Applications supply their own preference. The placeholder shapes are decorative and never handle input. [Shape tests](../examples/gallery/loading_shape_tests.blood) check the clipped shimmer, fixed layout and absence of duplicate reader stops. [Gallery tests](../examples/gallery/loading_tests.blood) exercise cancellation, stale completion, repeated errors and focus recovery.

## Reproduction

Follow the [Blood setup](../README.md#verify). The [native checks](../scripts/native/theme/loading.py) use isolated preferences, Xvfb and a private accessibility bus.

```bash
flock "$HOME/.cache/blood-heavy.lock" ./run.sh --test
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build accessible
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --loading
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --loading-speech
flock "$HOME/.cache/blood-heavy.lock" scripts/native/atspi/check
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build loading
flock "$HOME/.cache/blood-heavy.lock" build/native/loading
flock "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

## Private checks

**Measured on 2026-12-27.** The [48 captures](screenshots/README.md#feedback-and-loading) cover scanning, known progress, error and completion in 12 private configurations. Each of dark, light and high contrast ran at regular and compact density at 820 × 486 and 480 × 470. The driver exercised pointer and keyboard activation, dismissal, keyboard focus after removal, and Retry via AT-SPI. The spinner was busy and passive. The progress bar exposed no Value while scanning. It reported minimum zero, maximum eight, and matching numeric and formatted values at three and eight. It rejected focus in each state.

**Measured with Orca.** A dark regular window produced two scan announcements, one before failure and one on retry. The error title and guidance arrived together once. Three of eight, completion and Done were announced. Orca also reported 100 percent at completion. The test reads commands sent to the speech synthesizer, including multiline output. Physical playback was not checked.

**Measured on one wide regular reader window per theme.** The process rendered an animated scan for 1.2 seconds. The test enabled Reduce motion, let input settle and observed three seconds in the same busy state. The CPU column includes presentation and counts one core as 100 percent. Allocations include native libraries.

| Theme | Animated frames | CPU (%) | Native allocations | Reduced frames | Reduced wakes | Reduced allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 30 | 20.31 | 3517 | 0 | 1 | 0 |
| Light | 30 | 20.45 | 3518 | 0 | 1 | 0 |
| Contrast | 30 | 20.30 | 3517 | 0 | 1 | 0 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/loading.blood) uses an 820 × 486 fake shell with outline text. After 60 warm-up updates per path, each of three runs measured 1,200 updates. The three paths animate scanning, alternate error and retry, or cycle through Start import, Import files, Finish and Done. Times cover the scene step and either clock sampling or message dispatch and focus changes. They exclude live announcements, platform input, speech, window presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Scan | 64.740 | 0 |
| Retry | 65.041 | 0 |
| Complete | 65.229 | 0 |

**Measured with the plain gallery in private Xvfb.** The baseline is the local milestone 3.5 release immediately before this batch. The new executable grew by 16,384 bytes. Each build ran once, idle for three seconds, with the existing simulation running for 2.5 seconds and then stopped for three seconds.

| Metric | Before | With Loading |
| --- | ---: | ---: |
| Release bytes | 1,997,264 | 2,013,648 |
| Initial RSS in KiB | 233,520 | 233,448 |
| Idle CPU as percent of one core | 0.00571 | 0.00698 |
| Running CPU as percent of one core | 2.14218 | 2.49902 |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

One run per build cannot establish a CPU or memory trend. The warmed counts cover Blood scene updates. Formatting a live alert for the host can allocate separately, as can native presentation.

## Compatibility

The combined tree passed `blood check`, both lints and 267 gallery tests. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [independent bridge checks](../scripts/native/atspi/check) covered ATK and live AT-SPI behavior. The consumer snapshot stayed unchanged. Resolution of these APIs from a new Git revision remains unverified.
