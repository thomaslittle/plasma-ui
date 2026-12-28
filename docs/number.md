# Number Input and Form

Open **Text field → Inputs → Channel form**. Tab from the channel name through Decimal comma to Gain. Up and Down adjust by half a decibel. Enter commits the draft and Escape restores the last committed number. Save channel validates both fields and takes an in-memory snapshot. Restore returns to that snapshot, including the name, and focuses the first field. Done closes the example and discards the snapshot. No audio device or file is touched.

## Exact decimal drafts

```blood
let spec = plasma.NumberSpec {
    minimum: -60,maximum: 0,step: 5,places: 1,comma: false
}
let .Some(gain) = move plasma.NumberInput.new(spec,-15) else { return }
```

Here the unit is one tenth of a decibel. Keep the returned editor in application state. `value()` gives committed ticks and `text()` borrows the actual draft. The [number control](../plasma/number_input.blood) uses integer arithmetic through parsing, stepping and formatting. Bounds are inclusive, from −8,000,000 to 8,000,000 ticks, with one to 65,535 ticks per step and zero to six fractional digits. Invalid specifications and out-of-range initial values fail construction.

| Draft | Example at one decimal place | Effect |
| --- | --- | --- |
| Valid | `-1.5`, `-.5`, `-2` | Enter normalizes the display. Steps use the draft and clamp to the nearest limit if the last step is shorter. |
| Incomplete | Empty, `-`, `-2.` | Editing continues. Commit and both step buttons are blocked. |
| Invalid | `-1.25`, `1e2`, a foreign separator | Correct the draft or press Escape. |
| Outside | `9` in the example | Submission returns focus to the invalid field. |

The supported localization is a decimal point or comma with ASCII digits and an optional leading sign. Group separators and exponent notation are excluded. `decimal_comma` converts the separator inside incomplete and out-of-range drafts too. A malformed draft must be fixed before switching.

Use `render` with a localized name and two named step messages. `input_editor_id(root)` gives the focus target. Pass field changes through `change` and button messages through `action`. Call `key` for the focused editor before ordinary key processing. Modified keys and active composition pass through. The application returns focus to the editor after each step so a button reaching its limit can become disabled safely. `disable` prevents editing and stepping.

## Validation and submission

Build fresh `FormErrors` in visual order on each attempt. Call `check` for every rule with its focusable target ID. Keep one [Form](../plasma/form.blood) per live owner, and keep that owner ID unique while any reply might still arrive.

```blood
let errors = plasma.FormErrors.new()
errors.check(channel_name(),c.name.value.trim_view().len() > 0)
errors.check(gain_id(),c.gain.draft() is .Valid(_))
let .Some(ticket) = c.form.submit(body_id(5),errors,mut cmds) else { return }
```

Invalid submissions focus the first failing target. A valid submission yields one ticket and blocks duplicate submits and `edit` calls until completion or reset. Call `finish` with the matching ticket, success flag and optional error focus target. Apply an asynchronous result only if `finish` accepts it. `reset` invalidates the ticket and requests focus. The application owns the actual values, persistence, effects and cancellation. The [gallery](../examples/gallery/channel.blood) saves synchronously. [Tests](../examples/gallery/number_tests.blood) simulate a failed operation, reset, a late reply and a reply for another owner.

## Linux reader contract

The optional [AT-SPI bridge](../linux/atspi/entry.h) exports an editable spin button with both Text and Value. Text exposes the draft. Value reports a valid draft immediately, falling back to the committed value while the draft is invalid. The control retains the range, step, separator and invalid state. A private declaration mark packs the three tick counts with precision, flags and step, without changing the SDK ABI. Retirement clears readable text and removes access to the range. Value is read-only over AT-SPI. Use keyboard input or the step buttons to change it.

## Reproduce

Run builds, suites and probes separately under the shared Blood lock. Use `scripts/native/build accessible`, then `scripts/native/theme/check --number`, `scripts/native/theme/check --number-speech` and `scripts/native/atspi/check`. For the headless timings run `scripts/native/build number` and execute `build/native/number` three times.

## Private checks

**Measured on 2026-12-27.** The [48 private screenshots](screenshots/README.md#channel-form) cover initial focus, the lower limit, an invalid submission and a valid decimal-comma save. All 12 combinations of dark, light and high contrast, regular and compact density, and 820 × 486 and 480 × 470 passed. The [driver](../scripts/native/theme/number.py) checks the spin role, editable state, draft, value, bounds, formatted output, step actions by key and pointer, disabled buttons at limits, first error focus, cancellation, locale changes, Save, Restore and focus on Done.

**Measured with Orca in one dark regular window.** The first run spoke −1.0 twice during an Up and Down pair. The installed reader caches text on spin buttons without editable state. The bridge now marks enabled writable spin buttons editable and publishes text before value notifications. On the rerun, focus announced Gain, spin button and −1.5. Up announced −1.0 and Down announced −1.5, matching the AT-SPI values. Entering 9 produced the range warning and invalid state. Escape announced recovery. These are synthesis commands. Physical playback was not monitored.

**Measured in one wide regular reader window per theme.** The [probe](../scripts/native/theme/number.py) compared three idle seconds with eight alternating Up and Down keys. Process CPU includes presentation. Native allocation counts include the host and its libraries.

| Theme | Idle frames | Idle wakes | Idle allocations | Active frames | CPU ms per step | Present ms per step | Active allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 12.615 | 11.379 | 1794 |
| Light | 0 | 1 | 0 | 8 | 10.001 | 9.131 | 1882 |
| Contrast | 0 | 1 | 0 | 8 | 10.369 | 9.501 | 1797 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/number.blood) uses an 820 × 486 fake shell with outline text. After 60 warm-up updates per path, each of three runs measured 1,200 updates. The three paths alternate Increase and Decrease, switch decimal separators or move focus between editors. Times cover message dispatch, focus changes and the scene step. They exclude live announcements, platform input, speech, window presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Step | 49.875 | 0 |
| Locale | 50.132 | 0 |
| Focus | 49.513 | 0 |

**Measured with the plain gallery in private Xvfb.** The baseline is the local milestone 4.1 release immediately before this batch. The new executable grew by 20,480 bytes. Each build was sampled once, idle for three seconds, with the existing simulation running for 2.5 seconds and then stopped for three seconds.

| Metric | Before | With channel form |
| --- | ---: | ---: |
| Release bytes | 2,062,800 | 2,083,280 |
| Initial RSS in KiB | 233,552 | 233,680 |
| Idle CPU as percent of one core | 0.00556 | 0.00700 |
| Running CPU as percent of one core | 2.18567 | 2.34509 |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

One run per build cannot establish a CPU or memory trend. The warmed counts cover Blood scene updates. These paths exclude typing, editing a document, host announcements and native presentation, which can allocate separately.

## Compatibility

The combined tree passed `blood check`, both lints and 280 gallery tests. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [independent bridge checks](../scripts/native/atspi/check) covered ATK and live AT-SPI behavior. The consumer snapshot stayed unchanged. Resolution of these APIs from a new Git revision remains unverified.
