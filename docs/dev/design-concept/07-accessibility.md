# 7. Accessibility

Part of the [design concept](../design-concept.md). It makes requirement §7 ("keyboard
operation, screen-reader labels, sufficient contrast") and architecture §6 checkable.
The target is WCAG 2.2 level AA where it applies to a desktop application.

## 7.1 Contrast

| Pair | Minimum | Dark | Light |
|---|---|---|---|
| `text` on `background`, `surface`, `raised` | 4.5 : 1 | 11.9 or more | 14.3 or more |
| `muted` on `background`, `chrome`, `surface`, `raised`, `accent-surface` | 4.5 : 1 | 5.4 or more | 5.4 or more |
| `on-accent` on `accent` | 4.5 : 1 | 6.9 | 5.5 |
| `accent`, `link` as text on `surface` and `accent-surface` | 4.5 : 1 | 5.6 or more | 4.6 or more |
| `good`, `warning`, `danger` as text on `surface` and on their own surface | 4.5 : 1 | 5.3 or more | 4.7 or more |
| `rating` on `surface` | 3 : 1 | 9.8 | 4.9 |
| `border-control` on `surface`, `background`, `inset` | 3 : 1 | 3.8 or more | 3.6 or more |
| `focus` ring on `surface`, `background` | 3 : 1 | 8.5 or more | 5.0 or more |
| `disabled` on `surface` | none required | 3.3 | 3.2 |

- A new or changed colour is measured for every surface it is used on, and the table
  is updated in the same change.
- `border` (dividers, card and button borders) is decoration and has no minimum: a
  button is recognised by its label and fill, a card by its surface. A control that is
  recognised only by its outline (text field, checkbox, radio) uses `border-control`.
- Text on a thumbnail sits in a badge with its own dark background, never directly on
  the image.

## 7.2 Not by colour alone

Every meaning carried by a colour has a second carrier.

| Meaning | Colour | And |
|---|---|---|
| Selected | `accent` border | The check, and the selected state for assistive technology |
| Keep, Reject | `good`, `danger` | "✓", "✕" and the word |
| Verified, warning, failed | `good`, `warning`, `danger` | The word in the badge or log line; the glyph of the banner |
| Color label | The four label colours | The number 6–9 in the disc and in the accessible name |
| Connected, busy, offline | Dot colour | The dot's shape (filled or hollow) and the word |
| Field error | `danger` border | The message under the field |
| Imported, rejected | Dimmed image | The "imported" badge, the "✕" |

## 7.3 Motion

- With the system's reduced-motion setting on, all transitions are instant, the
  spinner becomes a static dotted ring with its text, the moving bar of unknown
  length becomes a still bar at 45 % opacity with its text, and scrolling to an item
  jumps.
- Nothing flashes. Nothing moves on its own for longer than 5 s except a progress
  indicator.
- Progress is never shown by motion alone; the number is always there.

## 7.4 Screen readers and names

- Every interactive element has an accessible role and an accessible name (Slint
  `accessible-role`, `accessible-label`), set by the `ui-kit` component from its label.
  An icon-only button gets its name explicitly. The name is also the stable selector
  for UI tests (requirement §9).
- State is exposed, not only drawn: checked, selected, pressed, expanded, disabled,
  the value of a slider, a rating ("3 stars") and a progress bar ("38 percent").
- The name of a tile says what the sighted user sees: file name, capture time and
  its marks ("DSCF4403.RAF, 07:21, RAW and JPEG, selected").
- A glyph that decorates a label ("✓", "✕", "▾", a status dot) is hidden from
  assistive technology; the word next to it is read. Text that draws a control
  ("[x]") is never used.
- Changes the user did not cause at the focus are announced: a banner that appears, a
  job that ends, an error, the selection count after "Select all". Progress is
  announced at 25, 50, 75 and 100 %, not on every update.
- Region landmarks follow §2.2: app bar, navigation, content, details, action bar,
  each with a name ("Sources", "Import plan").
- The reading order is the focus order (§5.2).

## 7.5 Text and scale

- All sizes are logical pixels and follow the scale factor of the system
  (requirement X3). Nothing is drawn as a bitmap that would blur.
- At a text scale of 200 % no text is clipped: labels wrap or the control grows; the
  compact layout is the fallback when the window becomes too narrow for the wide one.
- Text is never part of an image. Icons are vector shapes in the current text colour.
- A tooltip is reachable by keyboard focus and stays while the pointer is over it.

## 7.6 Testing

- The binding tests of a `*-ui` crate check the accessible name and role of the
  controls they drive (ADR 0055 §4).
- A UI pull request is checked with the keyboard alone: every action of the changed
  screen, from `Tab` into it to `Esc` out of it.
