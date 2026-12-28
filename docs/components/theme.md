# Theme

Pick a palette at the window boundary. Pass the same palette to surfaces, controls and overlay content.

## In a view

```blood
namespace demo

pub fn palette(light: bool, contrast: bool) -> plasma.Palette {
    if contrast { return plasma.Palette.contrast() }
    if light { return plasma.Palette.light() }
    plasma.Palette {}
}
```

## API and states

For a saved preference, use [Theme](../../plasma/theme.blood). Its defaults are Dark, Lilac and Regular. Modes are Dark, Light, HighContrast and System. Accents are Lilac, Blue, Mint, Amber and Rose. Use `Theme.encode` and `Theme.decode` to save and restore the preference. Pass a `ThemeOverride` to `Theme.scoped` to replace mode, accent or density in one subtree. When System is selected, pass the current scheme and high-contrast flag in SystemAppearance. High contrast wins over the scheme, and an unspecified scheme falls back to dark.

`Palette {}` starts dark. `Palette.light()` and `Palette.contrast()` supply alternatives. `density` selects `.Regular` or `.Compact` and `tokens` holds layout and type decisions. Surface colors are `background`, `surface`, `control`, `hover`, `border` and `outline`. Text and feedback use `text`, `muted`, `focus`, `accent`, `success`, `warning`, `error`, `danger_fill`, `danger_text` and `warning_text`. Switches and sliders also use `track`, `thumb` and `active_thumb`.

## Keyboard

| Key | Result |
| --- | --- |
| Tab | Inspect the focus outline in every palette. |
| Enter / Space | Activate the focused control as usual. |

## Accessibility

Theme selection is application policy. Keep a visible focus ring and check text, active controls and disabled states on their actual surfaces.

**Use** matched foreground and fill colors. **Avoid** assuming a custom accent keeps the contrast of the default.

[Palette definitions](../../plasma/controls.blood) · [Density](../density.md)
