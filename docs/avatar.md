# Avatar

Use a stable key for the person and supply localized initials. The host owns
decoding, cropping, uploading and the lifetime of each image.

```blood
let ada = plasma.Avatar { name: "Ada Lovelace", initials: "AL" }
ada.render(mut v,"author",32.0,p)

let team = [
    plasma.Avatar { name: "Grace Hopper", initials: "GH", image: portrait },
    plasma.Avatar { name: "Alan Turing", initials: "AT" },
    plasma.Avatar { name: "Mary Jackson", initials: "MJ" }
]
plasma.avatar_group(mut v,"reviewers",team,2,28.0,p)
```

Here `portrait` is a live `ui.ImageId`. Blood 0.0.25 stretches the texture
over the full square in `View.image_styled`. Crop to a square before upload
to preserve proportions. Omit `image` or pass `ui.ImageId.none()` while loading
or after an error. Plasma cannot detect a stale nonzero handle.

## Fallback and accessibility

Each avatar has one noninteractive image leaf. Its accessible name is the
supplied name with surrounding ASCII whitespace removed. If empty, it uses
valid initials, then “Unknown person”. The key and role stay the same when
the image changes. Avatars add no Tab stops or messages.

The fallback draws initials using the palette accent on the control surface.
Supply one or two visible grapheme clusters within 32 UTF-8 bytes. Empty,
oversized or zero-width strings and strings containing ASCII whitespace or
control characters display `?`. Plasma does not infer initials from a name.

## Groups and sizing

`size` is the side length in logical points. Empty keys, nonpositive or
nonfinite sizes and sizes above `ui.MAX_LAYOUT_F32` emit nothing. Empty
groups also emit nothing.

The row displays up to `limit` people in input order. Reserve room for one
extra square when some are hidden. The example shows two people and `+1`,
announced as “1 more person”. A zero limit shows only the count. Counts
above 99 display `99+` and retain the exact number in the accessible name.
The built-in placeholder and count names are English.

Only the visible prefix is visited. Each member uses
`group.index(i).child("avatar")` and the count uses `group.child("overflow")`.
The indexed scopes avoid formatting a key per person. Choose the limit for
the available width and allow the theme's stack spacing between squares.

See the [Media gallery](media.md) for the square texture, accessible names and overflow controls.
