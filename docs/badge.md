# Badge

Use a status badge for a short, single-line message and a count badge for a
quantity with a meaningful subject. Place each beside the related control.
Neither badge accepts focus, sends a message or announces changes automatically.

```blood
plasma.badge(mut v,"sync","Synced",.Success,p)
plasma.count_badge(mut v,"inbox","Unread messages",unread,99,p)
```

The status chip shows the entire supplied label. Info, Success, Warning and
Error use the corresponding palette color for the outline and tinted fill.
Include the meaning in the text. The count chip uses the accent fill for a
positive count and a neutral fill for zero. Both use the current density's gap
and body type size. A container paints the background on Linux.

| Count | Limit | Visible | Accessible name |
| --- | --- | --- | --- |
| 0 | 99 | 0 | Unread messages: 0 |
| 99 | 99 | 99 | Unread messages: 99 |
| 100 | 99 | 99+ | Unread messages: 100 |
| 1 | 0 | 0+ | Unread messages: 1 |
| 18446744073709551615 | 99 | 99+ | Unread messages: 18446744073709551615 |

The limit is inclusive. Use `std.u64.MAX` to show all digits. Reserve enough
space for the status or the limit and a plus sign. The chip sizes to content
and has no automatic ellipsis. Blank keys and labels, ASCII control characters
and DEL suppress the entire badge. Other input is preserved.

## Blood 0.0.25

Both variants expose one named `Label` (spoken role `text`) at
`root.child("label")`. The enclosing group is unnamed. The status label is
visible. For counts, the visible row is decorative and a transparent fixed
one-point square at the stack origin holds the full reader name. This keeps
the subject and exact count out of text measurement. Reader bounds for that
name cover only the square. Blood has no dedicated status role.

The count formatter writes ASCII decimal digits into stack storage and extends
the most recent text span in Blood's reusable declaration buffer. This relies
on `put_id_styled` in `pkg/ui/view.blood` placing text last in that buffer,
including empty text. Recheck that assumption when upgrading Blood.
