# Separator

Use a thin line between related sections when spacing alone leaves their boundaries unclear.

## In a view

```blood
namespace demo

pub enum Msg { Save }

pub fn draw(mut v: ui.View<Msg>, p: plasma.Palette) {
    plasma.rule(mut v, "before-actions", p)
}
```

## API and states

`rule` takes a stable key and palette. It draws a horizontal rectangle one logical point high in `p.border`. The parent supplies the width. There are no vertical, selected or disabled variants.

## Keyboard

| Key | Result |
| --- | --- |
| Tab / Shift+Tab | Skip this display element. |
| Enter / Space | No action is attached. |

## Accessibility

The rule is decorative and supplies no spoken boundary. Give each section a visible name if the division conveys meaning.

**Use** a rule sparingly between groups. **Avoid** using it to label a change of subject.

[Control helpers](../../plasma/controls.blood)
