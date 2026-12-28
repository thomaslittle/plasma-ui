# Content layout

Open **Segmented control → Content layout** in the [gallery](../examples/gallery/content.blood). Select the studio mix to hide or reveal its details. Tab moves from the mix to Remove mix and then to Repeat when the details are visible. Removing the last mix sends focus to Restore mix. Restoring it returns focus to the mix. Back returns to the original launcher. These actions affect only gallery state. The waveform is decorative and no audio plays.

## Boundaries and artwork

[`separator`](../plasma/separator.blood) uses the theme border color. The default horizontal line fills the available width and is one logical point thick. For a vertical line, give its row a height or set an explicit length. Omit the label for a decorative rule. A named rule is passive. Blood 0.0.25 represents it as a named image. The [optional Linux bridge](../linux/atspi/bridge.blood) reads Plasma's orientation mark and exports a separator with horizontal or vertical state. Test evidence for both axes lives in [geometry tests](../examples/gallery/geometry_content_tests.blood).

[`aspect_size` and `aspect_ratio`](../plasma/aspect_ratio.blood) fit a width-to-height ratio within **both** dimensions of the supplied offer. Subtract padding, siblings and gaps before passing the offer. Invalid or unrepresentable geometry omits the subtree. Fill children follow the fitted frame. Larger fixed children clip at its edge. Image decoding and scaling remain the caller's choice.

## Grouped content

[`card` and `card_with_actions`](../plasma/card.blood) place a heading before body content and an optional footer. The two slots have separate key scopes. [`group_box`](../plasma/group_box.blood) places related controls under a visible heading within an outlined boundary. Both use the current density and wrap long headings. Blood exposes a group with the title as its value. The Linux adapter names the group when the direct heading agrees. The container never takes keyboard focus. See [panel tests](../examples/gallery/panel_content_tests.blood).

[`description_list`](../plasma/description_list.blood) takes ordered pairs with unique keys. Supply the width that the parent allocates. Each pair uses a row when the term width, density gap and minimum value width fit. Otherwise it stacks term above value. Text wraps on both axes and keeps the same identifiers across the breakpoint. The Linux adapter connects each term to its value with a described-by relation. See [boundary and focus tests](../examples/gallery/content_tests.blood).

## Selecting and removing items

[`Item.render`](../plasma/item.blood) draws a selectable row, optional square image or glyph, wrapping text and an optional separate icon button. Supply the action's accessible name independently of its symbol. A disabled row disables both controls. The application owns selection, removal and focus recovery. [`Empty.render`](../plasma/empty.blood) supplies a heading, guidance and an optional full-width action. A blank action name omits the button. See [item and empty state tests](../examples/gallery/item_content_tests.blood) for disabled actions, contrast, wrapping and input.

```blood
let item = plasma.Item { title: "Studio mix", secondary: "Voice and music",
    glyph: .Some(.Mic), selected, action: "Remove mix", symbol: "×" }
item.render(mut v,"mix",p,.Select,.Remove)
```

## Reproduction

Follow the [local setup](../README.md#verify) for Blood 0.0.25. The [private driver](../scripts/native/theme/content.py) uses Xvfb, isolated preferences and a private accessibility bus.

```bash
flock "$HOME/.cache/blood-heavy.lock" ./run.sh --test
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build accessible
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --content
flock "$HOME/.cache/blood-heavy.lock" scripts/native/theme/check --content-speech
flock "$HOME/.cache/blood-heavy.lock" scripts/native/atspi/check
flock "$HOME/.cache/blood-heavy.lock" scripts/native/build content
flock "$HOME/.cache/blood-heavy.lock" build/native/content
flock "$HOME/.cache/blood-heavy.lock" scripts/test-overlay
```

## Private checks

**Measured on 2026-12-27.** The gallery passed 12 configurations in private Xvfb. Each of dark, light and high contrast ran at regular and compact density at 820 × 486 and 480 × 470. The [24 captures](screenshots/README.md#content-layout) show the queue and empty states. AT-SPI reported the two named groups, horizontal separator, selectable item and both term–value relationships. The narrow window stacked each pair. The wide window aligned each pair in columns. Keyboard traversal skipped the passive boundaries. Pointer, keyboard and AT-SPI actions exercised selection, removal and focus restoration. The vertical rule is decorative in this example. Its named variant has scene coverage only.

**Measured with Orca.** One private dark run recorded Speech Dispatcher commands for Remove mix, Repeat, Remove mix, Restore mix and Studio mix in that order. Orca announced the new group on entry. This checks requested speech only. Physical audio was not monitored.

**Measured on the wide regular reader window.** After settling, each theme sat idle for three seconds with Repeat focused. The driver then pressed Space eight times. CPU per key includes presentation. These samples include native allocations outside Blood.

| Theme | Idle frames | Idle wakes | Idle allocations | Frames for eight toggles | CPU per toggle (ms) | Presentation per toggle (ms) | Native allocations for eight toggles |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 8.756 | 7.956 | 1500 |
| Light | 0 | 1 | 0 | 8 | 8.967 | 8.154 | 1500 |
| Contrast | 0 | 1 | 0 | 8 | 10.378 | 9.462 | 1500 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/content.blood) uses an 820 × 486 fake shell with outline text. After 60 warm-up updates per path, each of three runs measured 1,200 updates. The three paths toggle Repeat, hide and show the details card, or remove and restore the last item. Times include application dispatch, focus commands and scene updates. They exclude platform input, speech, window presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Repeat | 73.582 | 0 |
| Selection | 72.281 | 0 |
| Restore | 67.702 | 0 |

**Measured with the plain gallery in private Xvfb.** The baseline is the local milestone 3.4 release immediately before this batch. The new executable grew by 24,576 bytes. Each build ran once, idle for three seconds, with the existing simulation running for 2.5 seconds and then stopped for three seconds.

| Metric | Before | With Content |
| --- | ---: | ---: |
| Release bytes | 1,972,688 | 1,997,264 |
| Initial RSS in KiB | 233,436 | 233,804 |
| Idle CPU as percent of one core | 0.00844 | 0.00700 |
| Running CPU as percent of one core | 2.57144 | 2.62045 |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

One run per build cannot establish a CPU or memory trend. The warmed scene tests also measured zero new Blood heap allocations across 100 forced redraws with changing Item selection alongside Empty. These counters cover a narrower scope than process-wide native allocations.

## Compatibility

The combined tree passed `blood check`, both lints and 255 gallery tests. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [independent bridge checks](../scripts/native/atspi/check) covered ATK and live AT-SPI behavior. The consumer snapshot stayed unchanged. Resolution of these APIs from a new Git revision remains unverified.
