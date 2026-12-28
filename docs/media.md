# Icons and images

Open **Activity chart → Media**. The gallery creates the artwork locally, with no file picker or network request. Back restores focus to Media. Reset restores the page defaults.

| Component | Try it | Expected result |
| --- | --- | --- |
| [Icon](icon.md) | Click the arrow or use Space or Enter. | Reverse signal mirrors the arrow. The microphone, headphones and music note keep their orientation. |
| [Accessible Icon](icon.md) | Tab from Show all to the arrow. | One button owns the name Reverse signal. The arrow and music note are decorative. The microphone and headphones are separately named images. |
| [Visually Hidden](visually-hidden.md) | Inspect the cover in the reader tree. | A one-point label explains that changes stay in the preview. It takes no flow space or Tab stop. |
| [Image](image.md) | Choose Contain, then Load, Fail and Retry. | The full sleeve fits in the same frame. Simulated loading and failure replace the picture and update its description. Retry restores the uploaded pixels. |
| [Avatar](avatar.md) | Choose Show all and Show fewer. | The group combines a square image, initials, a count tile and a missing-initials fallback. |

The [routing code](../examples/gallery/media.blood) owns the preview state. The [artwork host](../examples/gallery/artwork.blood) prepares two textures on first entry, looks them up on re-entry and drains the window cache during teardown. A real application owns upload errors, retry scheduling and pixel budgets.

## Reproduction

Use the [Linux setup](../README.md#verify) with Blood 0.0.25. The [scene tests](../examples/gallery/media_tests.blood) cross three themes, two densities and two widths. The [native driver](../scripts/native/theme/media.py) uses XTest, the optional Linux reader and isolated Xvfb.

```bash
flock "$HOME/.cache/blood-heavy.lock" ./run.sh --test
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build accessible
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --media
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --media-speech
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build media
flock "$HOME/.cache/blood-heavy.lock" build/native/media
flock "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

## Private checks

**Measured on 2026-12-27.** Six private configurations passed at 820 × 486 and 480 × 470 in dark regular, light compact and high contrast regular. The [24 captures](screenshots/README.md#icons-and-images) show cover and contain modes, loading, failure and Retry, group overflow and expanded contributors. The test detected both the multicolor sleeve and the center color of the artist tile in actual Xvfb pixels. The image frame remained stable while the description changed. AT-SPI exposed names for the graphics and a separate one-point reader label. An accessibility action reversed the arrow back to its original pixels.

**Measured with Orca.** One private dark run captured Speech Dispatcher commands. Tab and reverse Tab traversed the buttons and skipped passive graphics. Reverse signal was announced once on focus. These observations cover focus speech only. Continuous reader browsing, physical audio and ordinary unbridged Linux speech remain unverified.

For each wide reader window, the driver waited three seconds with Reverse signal focused, then pressed Space eight times. CPU per key divides total process CPU by eight and includes presentation. Native allocation counts include the window and reader integration.

| Theme | Idle frames | Idle wakes | Idle allocations | Frames for eight flips | CPU per flip (ms) | Presentation per flip (ms) | Native allocations for eight flips |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 8.509 | 7.920 | 1017 |
| Light | 0 | 1 | 0 | 8 | 9.793 | 9.193 | 1017 |
| Contrast | 0 | 1 | 0 | 8 | 9.461 | 8.893 | 1017 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/media.blood) uses an 820 × 486 fake shell with outline text. After 60 warm-up updates per path, each of three runs measured 1,200 updates. The three paths reverse an arrow, expand and collapse the group, or alternate image fitting and placeholder states. The headless scene uses stand-in handles. Texture upload and cache misses are outside the timing. Times include application dispatch, focus commands and scene updates. They exclude platform input, speech, window presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Icons | 54.076 | 0 |
| Avatars | 55.762 | 0 |
| Images | 53.966 | 0 |

**Measured with the plain gallery in private Xvfb.** The baseline is the local milestone 3.2 release immediately before this batch. The new executable grew by 53,248 bytes. Each build ran once, idle for three seconds, with the existing simulation running for 2.5 seconds and then stopped for three seconds.

| Metric | Before | With Media |
| --- | ---: | ---: |
| Release bytes | 1,890,768 | 1,944,016 |
| Initial RSS in KiB | 233,428 | 233,736 |
| Idle CPU as percent of one core | 0.00482 | 0.00443 |
| Running CPU as percent of one core | 2.33582 | 2.29933 |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

One run per build cannot establish a CPU or memory trend. The warmed scene tests also measured zero new Blood heap allocations across 100 forced redraws with changing avatar counts. These counters cover a narrower scope than process-wide native allocations.

## Compatibility

The combined tree passed `blood check`, both lints and 229 gallery tests. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The consumer snapshot stayed unchanged. Resolution of these APIs from a new Git revision remains unverified.
