# Localization

## Inventory

**Measured by source inspection on Blood 0.0.24.** The original Plasma picker hardcoded “Filter devices” in both search entry points. Blood uses that argument for the placeholder and the accessible name. The trigger prompt, empty results, visible range and option positions also used English. LinX needs “Search apps” for its application picker. Its opaque IDs, per-row routing status and multi-selection remain separate [collection work](PROGRESS.md#linx-handoff).

The other built-in strings were the error prefix, picker navigation, unavailable states, Cancel, Close, segmented positions, unchecked descriptions and activity sample counts and peaks. The application already supplies control titles, option names, values, units, help text, validation detail and confirmation actions. Keep the reserved value `mixed` intact. The [Linux bridge](../linux/atspi/tree.h) translates this Blood switch marker to the native indeterminate state.

Blood's `std/time.blood` validates calendar dates and formats numeric civil templates. Its weekday and month names are English. The SDK's `View.describe_locale` tags a node with language metadata. Neither facility supplies translated control text, integer plural selection or regional numeric grouping. [Reading direction](direction.md) remains an independent host choice.

The saved baseline was the preceding local Direction release, built with Blood 0.0.24. Its library digest was `d0cd6ee163dbafc1adf017026fa7fa3b39663dee7282ba64ab0dab31777612fc`.

## Label ownership

The [catalog](../plasma/localization.blood) is an ordinary value borrowed by controls. The existing free functions use English. A host can call the corresponding method on a translated catalog or override individual fields. The control's key and messages stay the same. English is the default for omitted fields in a new `Labels` literal. To retain a regional translation, get the locale's catalog first and change only the needed fields. A tag outside the supported profiles returns `.None`, so the application chooses a fallback.

**Measured.** The [first two localization tests](../examples/gallery/localization_tests.blood) passed with the existing 87 tests. A focused editor retained its query and original source IDs while the name changed from “Search apps” through German and Polish. The string-based picker also changed, while an adjacent unmodified picker retained its English name. The scene tests read UTF-8 name bytes directly for Polish errors, navigation and unavailable states. The native mixed marker remained intact.

## Format boundaries

**Measured.** The scene suite passed 92 tests after adding plural, date and fixed-point tests. The [format checks](../examples/gallery/localization_tests.blood) cover the signed and unsigned extremes, fractional leading and trailing zeros, the Polish grouping threshold and teen exceptions, unavailable forms, invalid days, leap centuries and the supported year endpoints. See the [public API](api.md#localization) for the exact domain.

A separate disposable Blood release emitted 205 rows per profile. The local Node 22.23.4 installation with ICU 78.3 and CLDR 48.0 agreed on all 2,457 comparisons. Each profile checked 205 unsigned numbers, 205 signed values with two decimal places, 205 dates and 204 integer plural categories. The largest unsigned count used BigInt for formatting and was excluded from the JavaScript plural comparison to avoid a lossy conversion. No ICU or Node dependency ships with Plasma.

The inputs for each profile were counts 0 through 199 followed by 9,999, 10,000, 1,000,100, 1,000,000,000,000,123 and the largest u64. For each zero-based row i the scaled amount was (i − 107) × 100,023 and the civil day was 15,000 + 37 × i days from the Unix epoch. The comparison used `Intl.PluralRules`, grouped `Intl.NumberFormat` with the requested precision and `Intl.DateTimeFormat` with a numeric year, two-digit month and day and UTC.

## Gallery and native checks

Open **Device picker → Languages → Studio Monitor**. The [example](../examples/gallery/localization.blood) uses a fixed application inventory. Type `stu` and press Ctrl+L twice. The editor keeps its query as the names and summary change. Use Down and Enter to pick a match or Escape to close without changing the selection. The language buttons also support Left and Right. Toggle RTL to change layout independently. The gallery shell keeps its English navigation so the example remains discoverable.

**Measured on private Xvfb.** The [native check](../scripts/native/theme/localization.py) used keyboard and pointer input with a separate AT-SPI client, home directory, registry and D-Bus session. At 96 dpi and 1× the virtual display was 1280 × 1024. The [14 captures](screenshots/README.md#localization) include the previous and current device page in each theme, the localized editor at 820 × 486 and both directions at 480 × 470. Dark uses Regular and light uses Compact.

The reader found “Search apps”, “Apps suchen” and “Szukaj aplikacji” on the same focused entry, checked the two filtered results and followed focus to Podcast Studio. Reopening after selection kept that row visible. Polish covered zero, one, two and eight matches. Escape restored the trigger. The narrow German result stayed inside the viewport. Closing Languages restored the device picker. In each theme a separate three-second interval with the translated editor open showed one poll timeout, zero presentations, zero failures and zero intercepted heap requests.

The opt-in [Linux bridge](semantics.md#linux-package-verification) exposed the names and focus. Stock Blood Linux still reports `CAP_A11Y=0`. Speech synthesis, automatic reader voice switching, mixed-script fallback and a physical desktop remain unverified.

## Picker update costs

**Measured with Blood 0.0.24 release builds.** The [device probe](../scripts/native/picker.blood) alternated a single `c` and Backspace against 128 names. The [localized example](../scripts/native/localization.blood) edited `s` in an eight-app list or cycled the profile with the picker open. A fake shell and outline text ran at 480 × 470. Timings include message dispatch, search or language change, layout and scene accessibility. They exclude the native bridge, real font shaping, display and GPU time.

Each case warmed up with 100 updates, then timed 1,000. The table shows the median of ten block means per cell, in microseconds per update. The device comparison used five rounds in before, after, after, before order. The language example ran twice after each round. The [raw runs](localization-updates.csv) also include a second paired device comparison that kept the previous gallery source and changed only Plasma. Its two builds are labeled control and library.

| Device editor | Previous release | Current release | Control, original gallery | New library, original gallery |
| --- | ---: | ---: | ---: | ---: |
| Regular | 53.556 | 55.595 | 53.476 | 53.543 |
| Compact | 54.338 | 56.370 | 53.829 | 54.304 |

| Application editor | English | German | Polish | Language switch |
| --- | ---: | ---: | ---: | ---: |
| Regular LTR | 64.077 | 64.207 | 64.190 | 63.140 |
| Compact RTL | 69.453 | 69.071 | 68.962 | 68.530 |

**Measured.** All 160,000 timed updates across the two comparisons and new example recorded zero Blood heap allocations and zero bytes. Each block ended with an idle scene. This result covers warmed short edits. Arbitrary long strings, inventory replacement and editor initialization can allocate.

**Inferred.** The new gallery adds about 2.04 µs per Regular edit and 2.03 µs per Compact edit. Holding gallery code fixed reduced the median difference to 0.07 and 0.47 µs respectively, with overlapping run ranges. The new page adds a Languages toggle, its accessible state and a branch between the examples. The results are consistent with most of the extra cost coming from the example page. They do not establish an exact cost for the individual toggle or for an independent application.

## Release measurements

**Measured on Linux under the shared Blood lock.** The [native probe](../scripts/native/theme/check.py) ran the saved Direction release and the current release in three pairs. The first successful present is on Appearance, sampled at one-millisecond intervals from process launch. The probe then opened Device picker, warmed a filtered and unfiltered list and measured five seconds of idle with the field focused. Each run then typed and removed `c` ten times, checking the pixels of the first result after every edit. [Raw data](localization-performance.csv) contain all six intervals. The following values are medians.

| Measurement | Before | After |
| --- | ---: | ---: |
| Launch to first present | 507.396 ms | 502.361 ms |
| Resident memory | 232,004 KiB | 232,036 KiB |
| Idle CPU, one core | 0.01012% | 0.01068% |
| Presentations per idle second | 0 | 0 |
| Blocking poll returns in five seconds | 2 | 2 |
| Idle heap requests | 0 | 0 |
| Gallery process CPU per native edit | 9,925.63 µs | 10,012.98 µs |
| Plain release | 1,620,432 bytes | 1,669,584 bytes |
| Release with opt-in bridge | 1,632,784 bytes | 1,681,936 bytes |

Each block of 20 native edits presented 20 frames with zero failures and made 2,426 intercepted allocation requests totaling 501,120 bytes in both builds. The [native counters](../scripts/native/idle/count.c) intercept successful nonempty malloc, calloc and realloc requests in the process. This includes native rendering and presentation. The Blood heap counters in the headless experiment cover a smaller scope. Neither method measures input-to-photon latency.

**Measured tradeoff.** Both gallery releases grew by 48 KiB. The original plain gallery rebuilt with only the library changed was 1,645,008 bytes, up 24 KiB. The complete example accounts for a further 24 KiB in these binaries. Size changes are specific to these links. **Inferred.** With only three pairs and overlapping observed times, the differences in startup, CPU per native edit and RSS do not establish a consistent speed or memory change.

## Repeat locally

Use the [Linux prerequisites](../README.md#linux-prerequisites) and [bridge setup](semantics.md#repeat-locally). The [optional format comparison](../scripts/native/check-localization) also requires a local full-ICU Node installation.

```sh
source scripts/blood-env
lock="$HOME/.cache/blood-heavy.lock"
flock --close "$lock" ./run.sh --test
flock --close "$lock" scripts/native/check-localization
for name in plain accessible picker localization; do
    flock --close "$lock" scripts/native/build "$name"
done
flock --close "$lock" build/native/picker
flock --close "$lock" build/native/localization
flock --close "$lock" scripts/native/theme/check --localization
flock --close "$lock" scripts/native/atspi/check
flock --close "$lock" scripts/test-overlay
```

For a new comparison, save the previous executables first. Pass the previous accessible binary as a trailing argument to `--localization` for baseline captures. Run `scripts/native/theme/check --localization-cost` with the previous plain binary under the same lock for the paired measurements. Use the same device probe source for both headless releases.

## Verification

**Measured.** Blood 0.0.24 passed the workspace check, all five lints with zero findings and all 94 gallery tests including the contrast suite. The plain and accessible releases built. The two private gallery runs and independent AT-SPI regression suite passed. The [scene tests](../examples/gallery/localization_tests.blood) include fallback from an empty prompt, live keyboard changes, independent app and device selections, reset and localized activity summaries.

The temporary Input Overlay copy passed 67 tests, built and completed its private offline demo with the working-tree library. The separate frozen package test passed against the older committed core at `4e9fd11a471a`. Localization is local to this working tree. The core digest from `(cd plasma && sha256sum *.blood | sha256sum)` is `4cdb9a268ac1ebdf09d427bc7ce981e5bac57a147cc164e5fdc3d366e61a12a0`. Neither Input Overlay nor LinX was edited or repinned.

## Displaying storage sizes

The result of `Locale.byte_size` uses a plain space and contains no bidirectional isolation marks. In a right-to-left paragraph, `12.35 MB` can appear as `MB 12.35`. Give the value its own `.LeftToRight` container with `plasma.direction_style`, as in the [gallery](../examples/gallery/localization.blood).

## Adding a locale

For a translation that uses existing number, date and plural rules, start with the closest `Locale.labels()` and override the strings you need. Keep the catalog in the host. Translate the filter name and errors as well as visible button labels.

For a distinct regional profile, update [localization.blood](../plasma/localization.blood) and its [tests](../examples/gallery/localization_tests.blood) together.

1. Add a Locale variant, canonical language tag and accepted aliases. Test the tag round trip and an unsupported tag.
2. Supply the complete Labels catalog. Check plural categories at zero, one, teens and larger counts using words from the new language.
3. Set grouping, decimal separator and numeric date order. Check negative numbers, grouping boundaries and leap days. Byte sizes reuse the number separator and keep the same SI symbols.
4. Add the language to the [gallery picker](../examples/gallery/localization.blood) and its cycling logic. Change languages while a query is selected. Verify its text, focus and result IDs survive. Test reading direction independently of locale.
