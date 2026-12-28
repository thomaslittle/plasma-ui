# Card

Group related information and an action on one surface. The host decides how much padding to give the content.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    let style = plasma.card_style(mut v, p)
    let title = plasma.type_style(mut v, p.tokens.type_scale.heading,
        ui.FACE_SEMIBOLD, p.text)
    v.col("draft", ui.Box { style, pad: ui.Insets.all(12.0), gap: p.metrics().gap }) { mut v =>
        v.text("name", "Meeting notes", title)
        plasma.button(mut v, "save", "Save draft", .Primary, p, .Save)
    }
}
```

## API and states

`card_style` takes the current view and palette and returns a style ID with surface fill, panel corners and card elevation. Apply it to the container. Titles, actions and any selected state belong to the content.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Visit the button inside the card. |
| Enter / Space | Activate Save draft. |

## Accessibility

The card style adds no role or label. Keep reading order aligned with the title and action. Give repeated actions distinct names when several cards share a view.

**Use** one target for Save. **Avoid** making both the card and its button perform the same action.

[Form helpers](../../plasma/forms.blood)
