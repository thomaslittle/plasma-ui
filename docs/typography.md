# Typography

[`typography(mut v,key,text,kind,p,width)`](../plasma/typography.blood) draws a passive text block. Use a stable key and supply localized text. Empty keys or empty strings produce no node. The default width fills the available line. A fixed width gives a bounded column, and `.Hug` suits a short label. Height follows the measured lines.

| TextKind | Palette scale | Face | Color | Scene role |
| --- | --- | --- | --- | --- |
| Display | display | Semibold | Text | Heading |
| Heading | heading | Semibold | Text | Heading |
| Body | body | Regular | Text | Label |
| Caption | caption | Medium | Muted | Label |
| Code | body | Mono | Text | Label |

```blood
plasma.typography(mut v,"title","Monitor setup",.Heading,p)
plasma.typography(mut v,"text","Choose an input for each track.",.Body,p)
plasma.typography(mut v,"value","gain = -6",.Code,p,.Fixed(140.0))
```

Display and Heading use Blood's heading mark. Blood does not distinguish heading levels or expose a code role. The code style selects the built-in monospace face. Syntax highlighting, editable code and rich text have separate requirements.

Use the [Labels example](labels.md) to compare wrapping and the five styles. These controls use the ordinary host text path. The [text and font metrics hold](PROGRESS.md#on-hold) remains open for shaping, selection and input method support.
