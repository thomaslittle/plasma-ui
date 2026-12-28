# Labeled inputs

Open **Text field → Inputs** in the [gallery](../examples/gallery/inputs.blood). Erase Track name to see the help change to an error and type a new name to clear it. Tab from File name to Clear file name and press Enter. The action disappears and typing continues in the editor. Read only and Disable affect both single-line editors. Session notes remains independent.

## Field and label

Keep a `ui.TextField` in application state and apply accepted changes with `apply_change`. Choose a nonempty label and a stable editor key. Call `Field.id(root)` with the ID of the field container to obtain the focus target. The same ID survives help, validation, density and enabled-state changes. A nonempty error sets invalid state. Required is a visible and semantic indication. The application enforces the rule.

```blood
let field = plasma.Field {
    label: "Track name",editor_key: "track-name",required: true,
    spec: plasma.InputSpec { disabled: d.disabled },
    note: if d.name.value.trim_view().len() == 0 { .Error("Enter a track name.") }
          else { .Help("Shown in the mixer.") }
}
field.render(mut v,"source",d.name,p,{ move change => .Inputs(.Name(move change)) })
```

Localize `required_text` and the error prefix in `Labels`. Use `plasma.label` to associate standalone text with a control ID. Keep one `LabelGesture` per window. Route primary press, motion and release through `route` after modal filtering. Forward `.Pass`, consume `.Take` and dispatch the focus message from `.Send`. Reset on blur, resize and teardown. The gesture cancels after movement beyond four pixels or when the label or target changes. This avoids an extra Tab stop on Blood 0.0.25.

The [optional Linux bridge](../linux/atspi/bridge.blood) reads label and editor marks from the current declaration. It resolves live IDs to reciprocal label relations, a description relation and required, invalid and multiline states. A changing note leaves the editor name stable. The older `field` helper still joins its note to the name for hosts without those relations.

## Input and group

`input` uses its own key as the editor ID. Set `InputSpec.size` to `.Small`, `.Normal` or `.Large`. The spec also controls width, disabled state, validation and the description ID. Use `ui.TextField.read_only` to retain focus while preventing edits. Check current permissions again when handling a queued change.

`input_with_clear` takes a localized action name and message. Use `input_editor_id(root)` and `input_clear_id(root)` to address its children. In the handler, `spec.clear(mut field,mut cmds,root)` checks the latest state, makes an undoable edit and returns focus to the editor.

`InputGroup.render` shares one outline across an optional decorative glyph, prefix, editor, suffix and named action. Keep adornments short. In the example, only the text between `mix/` and `.wav` belongs to the file name. Use `input_group_action_id(root)` for the button. A read-only group can still offer Copy. Hide a destructive clear action when `can_clear` returns false.

## Textarea

Retain the result of `Textarea.new(id,move text,window)` for a distinct document ID and the scene's window number. Handle `.None` if creation or mounting fails. Pass the retained state to `textarea`. Read the committed UTF-8 text through `value()`. Blood 0.0.25 keeps the document buffer private, so Plasma mirrors accepted edit deltas using their actual byte ranges.

`TextareaRows` clamps the preferred row count between the minimum and maximum. In auto-grow mode, that preference is the floor. The measured content can grow up to the height cap and shrink again. The demo starts at two rows and offers Smaller and Larger between one and four. The conversion from rows to pixels depends on the host font.

After modal filtering and before normal routing, pass decoded key, text and commit events to `Textarea.input` with the displayed field ID. Consume handled events. The adapter checks focus, visibility, pane ownership and the live document revision. It supports committed text, line breaks, grapheme deletion, Left and Right, line Home and End, Shift selection and Select All. The [gallery filter](../examples/gallery/inputs.blood) shows the event order.

Pointer drag selection, automatic caret scrolling beyond the height cap, IME preedit, clipboard operations and undo in this multiline adapter remain outside this check. The [text and font metrics hold](PROGRESS.md#on-hold) remains open.

## Reproduce

With Blood 0.0.25, run each build or check under the shared heavy-job lock. Use `scripts/native/build accessible` then `scripts/native/theme/check --inputs` for the private Xvfb matrix. Run `scripts/native/theme/check --inputs-speech` separately for Orca. Use `scripts/native/atspi/check` for bridge checks. Build the headless probe with `scripts/native/build inputs` and run `build/native/inputs` three times.

## Private checks

**Measured on 2026-12-27.** The [48 captures](screenshots/README.md#labeled-inputs) cover the initial, invalid, disabled and multiline states. All 12 combinations of dark, light and high contrast, regular and compact density, and 820 × 486 and 480 × 470 passed the [private driver](../scripts/native/theme/inputs.py). It checked the label relations on all three editors, required and invalid state, the help and error targets, read-only and disabled behavior, keyboard clear and focus return, multiline growth, insertion, deletion, resizing, Select All and focus on exit.

**Measured with Orca in a dark regular window.** Tab reached File name. Shift+Tab announced Track name, required and the help text. Clearing the selection with Backspace announced “Enter a track name” and invalid entry. Typing a replacement announced “Entry valid.” These were synthesizer commands. Physical playback was not checked.

**Measured in one wide regular reader window per theme.** After three idle seconds, eight Space presses toggled Read only. Process CPU includes presentation. Native allocation counts include host libraries.

| Theme | Idle frames | Idle wakes | Idle allocations | Active frames | CPU ms per toggle | Present ms per toggle | Active allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dark | 0 | 1 | 0 | 8 | 8.811 | 7.871 | 4936 |
| Light | 0 | 1 | 0 | 8 | 11.750 | 10.067 | 4925 |
| Contrast | 0 | 1 | 0 | 8 | 10.295 | 9.003 | 4936 |

## Cost

**Measured on Linux with Blood 0.0.25.** The [headless release probe](../scripts/native/inputs.blood) uses an 820 × 486 fake shell with outline text. After 60 warm-up updates per path, each of three runs measured 1,200 updates. The three paths toggle Read only, toggle Disable or alternate Larger and Smaller. Times cover message dispatch, focus changes and the scene step. They exclude live announcements, platform input, speech, window presentation and GPU time.

| Path | Median µs per update | Blood heap allocations in 3,600 updates |
| --- | ---: | ---: |
| Readonly | 54.789 | 0 |
| Disable | 56.271 | 0 |
| Resize | 58.629 | 0 |

**Measured with the plain gallery in private Xvfb.** The baseline is the local milestone 3.6 release immediately before this batch. The new executable grew by 49,152 bytes. Each build ran once, idle for three seconds, with the existing simulation running for 2.5 seconds and then stopped for three seconds.

| Metric | Before | With inputs |
| --- | ---: | ---: |
| Release bytes | 2,013,648 | 2,062,800 |
| Initial RSS in KiB | 233,644 | 233,508 |
| Idle CPU as percent of one core | 0.00588 | 0.00483 |
| Running CPU as percent of one core | 2.07910 | 2.06376 |
| Presentations, idle / running / stopped | 0 / 6 / 0 | 0 / 6 / 0 |

One run per build cannot establish a CPU or memory trend. The warmed counts cover Blood scene updates. These paths exclude typing, editing a document, host announcements and native presentation, which can allocate separately.

## Compatibility

The combined tree passed `blood check`, both lints and 276 gallery tests. The [working-tree consumer check](../scripts/test-overlay) passed all 67 Input Overlay tests and the private offline demo. The [independent bridge checks](../scripts/native/atspi/check) covered ATK and live AT-SPI behavior. The consumer snapshot stayed unchanged. Resolution of these APIs from a new Git revision remains unverified.
