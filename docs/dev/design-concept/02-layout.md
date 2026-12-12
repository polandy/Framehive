# 2. Layout

Part of the [design concept](../design-concept.md).

## 2.1 Width classes

Framehive is a desktop application for Linux and macOS (requirement N22). There is no
phone target. Narrow windows are real, though: a tiled window on a 1920 px screen is
960, 640 or 480 px wide. The layout follows the **logical width of the window**, never
the screen or the device.

| Class | Window width | Layout |
|---|---|---|
| Compact | 480–799 px | One column. Navigation and details open on demand. |
| Medium | 800–1199 px | Navigation and content. Details open on demand. |
| Wide | 1200 px and more | Navigation, content and details side by side. |

- The minimum window size is 480 × 480 px. Below 480 px nothing is designed or tested.
- Review screenshots are taken at 1440 × 900 (wide) and 480 × 800 (compact), and at
  1000 × 800 when the change touches the medium class.
- A screen never scrolls sideways. Text wraps or is cut with "…" and the full text in
  the tooltip and the accessible name; numbers and file names are never cut in the
  middle of the number.
- Content does not grow without bound: a text column is at most 72 characters wide, a
  form at most 720 px. A thumbnail grid uses the full width.

## 2.2 Regions

Every screen is built from the same regions, in the same places.

| Region | Size | Holds | Compact |
|---|---|---|---|
| App bar | 52 px high, top | App name, modules, search, job indicator, settings | Search and secondary buttons move into a menu; the job indicator stays |
| Navigation | 264 px, left (220 px in medium) | Sources, storage locations, trees | A button in the toolbar opens it as an overlay |
| Toolbar | 52 px min, above the content, wraps | Filters and view options for the content below | Wraps; rare options move into a menu |
| Content | Rest | Grid, list, form, image | Full width |
| Details | 320 px, right | Properties of the selection, the plan of an import | A button opens it as an overlay from the right |
| Action bar | 64 px min, bottom | Summary at the left, the primary action at the right | Sticks to the bottom; the primary action takes the full row |
| Status bar | 34 px, bottom | Shortcut legend, counts; never an action | Shows the four most used keys |

- A sub-screen (import progress, loupe, profiles, name template) replaces modules and
  search in the app bar with a back button that names where it leads ("‹ Import") and
  the screen title. `Esc` goes back.
- The **job indicator** is in the app bar of every screen while a job runs or a source
  waits to be released (requirements J4, J7). It never moves.
- One screen has **one primary button**. It is at the right end of the action bar, or
  of the app bar when the screen has no action bar.
- Overlays (navigation, details, popover, dialog) never push the content; they cover
  it. `Esc` closes the top one.

## 2.3 Grid and spacing

- The base unit is 4 px. Every distance is a spacing token (§3.2).
- Region padding is `space-l` (16 px), `space-m` (12 px) in compact.
- Gaps: `space-s` (8 px) between controls in a row and between tiles, `space-m`
  between a label and its group, `space-l` between cards, `space-xl` (24 px) between
  sections.
- A card has `space-l` padding and `space-s` between its lines.
- Thumbnail grids fill the width with equal columns; the column is at least 132 px
  (104 px in compact) and at most the thumbnail size the user set. Tiles keep a 3:2
  image box whatever the image's shape, so rows stay aligned and nothing shifts when
  thumbnails arrive.
- Forms place the label above the field. In wide, a settings page may use a 200 px
  label column with the fields beside it.

## 2.4 Density

One density. Controls are 32 px high, rows 32 px, toolbars 52 px. The loupe is the one
screen that uses the large control size (40 px) for its culling controls, because they
are hit repeatedly while looking at the image. There is no "comfortable" or "touch" mode.

## 2.5 The image stage

The loupe and any full-image view use the stage colours (§3.1) in both themes: a
neutral, dark surround keeps the eye's judgement of brightness and colour stable. The
panels around the stage follow the theme.
