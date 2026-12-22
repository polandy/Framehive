# 3. Tokens

Part of the [design concept](../design-concept.md). Tokens are the properties of the
`Theme` global in `crates/ui-kit/ui/ui-kit.slint`. A view uses tokens only; a literal
colour, length or font in a view is a defect. Existing names (`background`, `surface`,
`raised`, `border`, `text`, `muted`, `accent`, `accent-surface`, `good`, `warning`) stay.

## 3.1 Colour

Neutrals carry no colour cast. Contrast figures are in §7.

| Token | Dark | Light | Use |
|---|---|---|---|
| `background` | `#17181A` | `#F3F3F1` | Content area |
| `chrome` | `#1B1C1F` | `#EAEAE7` | App bar, navigation, details, action and status bar |
| `surface` | `#1E1F22` | `#FFFFFF` | Card, tile, dialog |
| `raised` | `#26282C` | `#ECECE9` | Button, hovered row, popover, toast |
| `raised-hover` | `#2E3035` | `#E2E2DE` | Hovered button |
| `pressed` | `#33363B` | `#D6D6D1` | Pressed button, track of a progress bar |
| `inset` | `#141517` | `#F7F7F5` | Text field, well |
| `border` | `#2C2E33` | `#DADAD5` | Dividers, card and button borders |
| `border-control` | `#767A83` | `#7C7E85` | Border of a field, checkbox, radio, key cap |
| `text` | `#E8E6E3` | `#1B1C1F` | Primary text |
| `muted` | `#9A9DA3` | `#5A5E66` | Secondary text, labels |
| `disabled` | `#6C7079` | `#8E9096` | Text of a disabled control only |
| `accent` | `#5B9DFF` | `#1F63D6` | Primary button, selection border, checked box, progress |
| `accent-hover` | `#7FB2FF` | `#184FB0` | Hovered primary button |
| `on-accent` | `#0B1220` | `#FFFFFF` | Text on `accent` |
| `accent-surface` | `#1F2633` | `#E2ECFD` | Selected row or tile, pressed toggle, info banner |
| `accent-border` | `#3B5378` | `#9DBBF0` | Border of the above |
| `link` | `#7FB2FF` | `#1F63D6` | Link text |
| `good` / `-surface` / `-border` | `#3FB984` / `#132A20` / `#2F7A57` | `#17794E` / `#E3F4EB` / `#8CCBAA` | Verified, safe, Keep |
| `warning` / `-surface` / `-border` | `#E8A33D` / `#2E2413` / `#7A5A1F` | `#8F5A00` / `#FBF0DC` / `#DDB56A` | Needs attention, still safe |
| `danger` / `-surface` / `-border` | `#F0705F` / `#3D1A17` / `#8A3A30` | `#BC3A2A` / `#FBE7E4` / `#E3A198` | Failed, Reject, removing action |
| `rating` | `#E8C547` | `#8A6D00` | Filled star |
| `focus` | `#8FBCFF` | `#1F63D6` | Focus ring |
| `scrim` | `rgba(0,0,0,.6)` | `rgba(20,21,23,.45)` | Behind a dialog |

Same in both themes:

| Token | Value | Use |
|---|---|---|
| `stage`, `stage-chrome` | `#0E0F10`, `#151618` | Image surround and its bars (§2.5) |
| `stage-text`, `stage-muted` | `#E8E6E3`, `#9A9DA3` | Text on the stage |
| `label-red`, `-orange`, `-green`, `-blue` | `#E5604F`, `#E8A33D`, `#3FB984`, `#5B9DFF` | Color labels 6–9, always with their number |
| Overlays on a thumbnail | `rgba(0,0,0,.65)` badge, `rgba(0,0,0,.35)` check box | Readable on any image |

Rules:

- `good` means verified or safe and nothing else. `warning` means the user should look
  but nothing is lost. `danger` means failed, rejected or removing. An error is never
  shown in `warning`.
- `accent` is for selection, focus, progress and the primary action. It is not a status.
- A dimmed item (imported, rejected) has 40 % opacity on its image; its text stays
  `muted` at full opacity so it remains readable.

## 3.2 Spacing, size, radius

| Token | Value | | Token | Value |
|---|---|---|---|---|
| `space-xs` | 4 px | | `size-s` | 24 px (small button, star, in-row action) |
| `space-s` | 8 px (today's `Theme.spacing`) | | `size-m` | 32 px (every control, row) |
| `space-m` | 12 px | | `size-l` | 40 px (the primary action, loupe culling) |
| `space-l` | 16 px | | `radius-s` | 4 px (thumbnail, badge, checkbox, key cap) |
| `space-xl` | 24 px | | `radius-m` | 6 px (button, field, row, tile) |
| `space-xxl` | 32 px | | `radius-l` | 8 px (card, banner, popover, toast, dialog) |
| | | | `radius-pill` | half the height (chip) |

Borders are 1 px. A selected tile and the focus ring are 2 px. Progress bars are 6 px
high, the one main bar of a screen 10 px.

## 3.3 Type

IBM Plex Sans for text, IBM Plex Mono for everything a user compares or copies: counts,
sizes, times, paths, file names, name templates, key caps. Numbers that change in place
use tabular figures. The fonts ship with the application, so every platform and every
screenshot renders the same (ADR 0017 §7).

| Token | Size / weight | Use |
|---|---|---|
| `type-stat` | 22 / 600 | The numbers of a progress screen |
| `type-title` | 15 / 600 | App name, screen title, dialog and banner title |
| `type-heading` | 14 / 600 | Group heading, tab, large button |
| `type-body` | 13 / 400 (500 on buttons) | Default |
| `type-small` | 12 / 400 | Secondary line, chip, status bar, field message |
| `type-label` | 11 / 600, upper case, 0.08 em | Section label of a panel or card |
| `type-mono` | 12 / 400 (11 in badges and tile captions) | See above |

Line height is 1.4. Nothing is smaller than 11 px. Upper case is used for `type-label`
only, and applied by the component, never typed.

## 3.4 Elevation and motion

- Level 0: regions and cards are separated by `border` and by their surface colour.
  No shadow.
- Level 1: popover, menu, toast and tooltip float: `0 12px 32px rgba(0,0,0,.5)` in
  dark, `0 8px 24px rgba(0,0,0,.16)` in light.
- Level 2: a dialog uses the level 1 shadow and the `scrim`.
- Motion: 120 ms for hover and press, 200 ms for a panel or a bar that changes width,
  ease-out. Nothing else animates. With reduced motion (§7) all durations are 0.

## 3.5 Platform variables

Framehive lives inside a desktop, not inside a host application. It takes these from
the platform and never overrides them:

| Variable | Source | Effect |
|---|---|---|
| Colour scheme | System setting, read through Slint | Chooses the dark or light values; dark when unknown. A setting can pin one. |
| Scale factor | Window system | All tokens are logical pixels (requirement X3). |
| Reduced motion | System setting | §3.4, §7 |
| Primary modifier | Platform | `Ctrl` on Linux, `⌘` on macOS, in shortcuts and in the key caps shown |
| Window frame, menus, file dialogs | Platform | Native; Framehive draws no title bar of its own |
| Paths | Platform | Home is shown as `~` |
