# Binary and exclusive choices

Open **Checkbox → Choices** to try the [routing example](../examples/gallery/choices.blood). All changes stay in the gallery. Back and Done restore focus to Choices and discard the routing example's local state. Reset restores the defaults while keeping the example open.

| Control | Try it | Expected result |
| --- | --- | --- |
| [Switch](switch.md) | Press Space on Monitor, then Tab to Record and press Enter. | The large switch turns off. Tab skips the small disabled Sync switch. Record changes the readout from Standby to Recording. |
| [Checkbox](checkbox.md) | Activate All inputs twice, then click Music. | A mixed selection becomes fully checked, then clear, then mixed again. |
| [Radio](radio.md) | Inspect the selected Local output. | This independent, disabled radio keeps its checked state and stays out of the Tab order. |
| [Radio Group](radio.md#group-wiring) | Tab from Use RTL to Stereo, press Right, Tab and Shift+Tab. | Mono becomes the only selected layout. Tab exits to Done. Reverse entry restores Mono. The disabled 5.1 option cannot be selected. |
| Direction | Choose Use RTL. | The switch contents, thumb travel, layout options and horizontal key direction mirror. The surrounding English page keeps its own direction. |

## Verification

Use the [local setup](../README.md#verify) on Blood 0.0.25. The [scene tests](../examples/gallery/choices_tests.blood) cross both densities, two widths and three themes. The [Linux driver](../scripts/native/theme/choices.py) uses isolated Xvfb windows, XTest and the optional AT-SPI adapter. The ordinary Linux host lacks the adapter's reader support.

```bash
flock "$HOME/.cache/blood-heavy.lock" ./run.sh --test
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build accessible
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --choices
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --choices-speech
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build choices
flock "$HOME/.cache/blood-heavy.lock" build/native/choices
flock "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

## Private checks

**Measured on 2026-12-27.** Six private configurations passed at 820 × 486 and 480 × 470 in dark regular, light compact and high contrast regular. The [18 captures](screenshots/README.md#binary-and-exclusive-choices) cover mixed selection, recording in Mono and the mirrored layout. The Linux bridge represented switches and checkboxes as ATK check boxes. All inputs exposed an indeterminate state. Reader actions on Monitor, All inputs and Mono changed their values. The three grouped radios linked to the Channel layout heading. The independent Local radio had no such relation.

**Measured with Orca.** One private dark run captured Speech Dispatcher output commands. Orca reported All inputs as partially checked and announced the change to checked. It spoke the selected radio name and Channel layout on initial entry, arrow selection and reverse entry. This checks synthesis commands. Physical audio and ordinary unbridged desktop speech remain unverified.

For each wide reader window, the driver waited three seconds with Mono focused, then pressed Right eight times. CPU per key divides total process CPU by eight and includes presentation. Native allocation counts include the window and reader integration.

| Theme | Idle frames | Idle wakes | Idle allocations | Frames for eight moves | CPU per move (ms) | Presentation per move (ms) | Native allocations for eight moves |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 9.926 | 8.756 | 3016 |
| Light | 0 | 1 | 0 | 8 | 9.855 | 8.682 | 3018 |
| Contrast | 0 | 1 | 0 | 8 | 9.014 | 8.088 | 3016 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/choices.blood) uses an 820 × 486 fake shell with outline text. After 60 warm-up updates per path, each of three runs measured 1,200 updates. The baseline alternates the original Select all checkbox on the current build. Both routing paths repeat the same six switch, bulk selection and radio messages in opposite layout directions. Times include application dispatch, focus commands and scene updates. They exclude platform input, speech, window presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Checkbox | 82.965 | 0 |
| LTR | 113.874 | 0 |
| RTL | 120.228 | 0 |

**Measured with the plain gallery in private Xvfb.** The baseline is the local milestone 3.1 release immediately before this batch. The new executable grew by 20,480 bytes. Each build ran once, idle for three seconds, with the existing simulation running for 2.5 seconds and then stopped for three seconds.

| Metric | Before | With routing |
| --- | ---: | ---: |
| Release bytes | 1,870,288 | 1,890,768 |
| Initial RSS in KiB | 233,288 | 233,216 |
| Idle CPU as percent of one core | 0.00696 | 0.00748 |
| Running CPU as percent of one core | 2.33899 | 2.35207 |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

One run per build cannot establish a CPU or memory trend. The warmed scene tests also measured zero new Blood heap allocations across 100 forced redraws per layout. These counters cover a narrower scope than process-wide native allocations.

## Compatibility

The combined tree passed `blood check`, both lints and 217 gallery tests. The [independent bridge suite](../scripts/native/atspi/check) passed its Blood, native ATK and live AT-SPI checks. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The consumer snapshot stayed unchanged. Resolution of these APIs from a new Git revision remains unverified.
