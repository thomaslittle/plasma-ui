# Kbd

Use `plasma.kbd` for a passive shortcut hint beside a command. Register commands separately using the host’s input mapping. On the Linux gallery host, physical Control maps to the primary accelerator (`cmd`). Use `ctrl` to display the physical key name. Kbd adds no binding, action or tab stop.

```blood
let mute = plasma.Shortcut { key: .Char { ch: 'm' }, mods: ui.Mods { ctrl: true, shift: true } }
plasma.kbd(mut v,"mute-hint",mute,.Linux,p)
```

```blood
pub enum KeyPlatform { Linux, Mac, Windows }
pub enum KeyNotation { Names, Symbols }

pub fn kbd<Msg>(mut v: ui.View<Msg>, key: str, shortcut: Shortcut, platform: KeyPlatform, p: Palette,
    notation: KeyNotation = .Names)
```

The platform selects the notation. The caller chooses the modifiers. For
example, a Mac command uses `cmd: true` and a Linux control chord uses
`ctrl: true`. Modifiers appear in Control, Alt/Option, system, Shift order.

| Platform | Modifiers and key | Visible | Accessible name |
| --- | --- | --- | --- |
| Linux or Windows | ctrl, shift, m | Ctrl+Shift+M | Control + Shift + M |
| Mac | cmd, shift, m | Cmd+Shift+M | Command + Shift + M |
| Windows | cmd, shift, m | Win+Shift+M | Windows + Shift + M |
| Linux | cmd, shift, m | Super+Shift+M | Super + Shift + M |
| Mac | ctrl, opt, Enter | Ctrl+Opt+Return | Control + Option + Return |

Use the default `.Names` for portable modifiers and arrows. Pass `.Symbols` for arrow glyphs and Mac notation such as ⌘⇧M when the drawing font supports those symbols. Both modes expose the same readable label.

The keycap is a themed stack with density-dependent padding. The visible
`chord` child is decorative. The `label` child fills the face and exposes the
only text label (role `.Label`). Disabled hints keep their wording, use disabled
ink and set `ui.DISABLED` on the label.

Bare keys, Tab, editing and navigation keys, F1 through F12 and printable
Unicode scalars can be displayed. ASCII letters appear in uppercase. Use
`.Space` for the space bar. A blank view key, unsupported function number,
control, whitespace, zero-width character, surrogate, out-of-range scalar or
reserved U+F700–U+F8FF key code omits the hint. A registered `.Hotkey` ID
does not identify its physical chord, so supply the original keys instead.

Blood 0.0.25 stores the latest text span at the end of `Decl.bytes`. Kbd
appends both forms directly to reusable declaration storage and sets each
span length immediately. Recheck this assumption on SDK upgrades. Glyph
coverage depends on the host font. The [gallery tests](../examples/gallery/kbd_tests.blood)
cover the declared bytes, semantic names, disabled state, invalid keys and
warmed redraw allocations.
