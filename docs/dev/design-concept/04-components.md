# 4. Components

Part of the [design concept](../design-concept.md). These are the shared components.
They live in `ui-kit`; a view composes them and never draws its own version. Each is
shown with all its states in the [reference](index.html#components).

## 4.1 States every interactive component has

| State | Look | Rule |
|---|---|---|
| Default | As listed below | |
| Hover | One step lighter surface (`raised` → `raised-hover`) | Pointer only; never reveals an action |
| Focus | 2 px `focus` ring, 2 px outside the component | Keyboard focus only; never removed, never the only change of colour |
| Active | `pressed` surface while held; a toggle that is on has `accent-surface` and `accent-border` | |
| Disabled | `disabled` text, dashed `border`, no fill | Stays in place and in the layout; says why in its tooltip or in the line next to it |
| Loading | Spinner replaces the icon, label names the work ("Ejecting…"), width unchanged | The control ignores input; the rest of the window does not |

A component that shows data also has **empty** (what is missing and how to get it, with
the action), **loading** (a skeleton of the final size, then the content) and **error**
(what failed, what to do, "Try again"). See 4.3, pane state.

## 4.2 Controls

| Component | Use | Specifics |
|---|---|---|
| **Button** | An action | `size-m`, `radius-m`, label in sentence case with a verb. Variants: default; **primary** (`accent`, one per screen); **quiet** (no border, for the third-rank action); **danger** (`danger` text; solid `danger` only as the confirming button of a dialog). Sizes S, M, L. An icon-only button is square and has an accessible name and a tooltip. |
| **Toggle button** | An option that is on or off | A button with the active state while on. The label does not change with the state. |
| **Segmented control** | One of two to six options, all visible | 30 px inside a `border`, the chosen segment has `accent-surface` and a 2 px `accent` line. More than six options, or options that do not fit the width: a select. |
| **Chip** | A filter that is on or off | 28 px, `radius-pill`, `type-small`. On: `accent-surface`. A chip that opens a menu ends in "▾". |
| **Checkbox, radio** | A setting; one of several settings | 16 px box with `border-control`, label right of it, the whole line is the target. Checkbox has a mixed state. |
| **Text field** | Free text | `size-m`, `inset` fill, `border-control`. Label above, one message line below that is always reserved: hint in `muted`, error in `danger` with a `danger` border. Mono for paths, templates and job codes is allowed. The placeholder is an example, never the label. |
| **Search field** | Filter or search of the content below | A text field with its shortcut as a key cap at the right. |
| **Select** | One of many | Looks like a text field with "▾"; opens a menu. |
| **Slider** | A continuous value without exact input | `accent` track; the value is shown as text next to it. |
| **Tabs** | Peer views of one object | 36 px, `type-heading`, 2 px `accent` underline on the chosen tab. Not for navigation between modules. |
| **Pick toggle** | Pick state | Two toggle buttons, "✓ Keep" (`good-surface` when on) and "✕ Reject" (`danger-surface` when on), with their keys. Pressing the one that is on returns to pending. |
| **Rating** | 0–5 stars | Five `size-s` stars, filled in `rating`. Pressing the current rating clears it. `size-l` on the loupe. |
| **Color label** | Labels 6–9 | Four 22 px discs showing their number; the chosen one has a `text` ring. |
| **Key cap** | Shows a shortcut | Mono 11 px in a `border-control` box. The one way to show a key, next to the action it triggers. |

## 4.3 Containers and content

| Component | Use | Specifics |
|---|---|---|
| **Card** | A group of related facts | `surface`, `border`, `radius-l`, `space-l` padding, optional `type-label` heading. Cards do not nest. |
| **List row** | An item of a navigation list or a tree | `size-m`, `radius-m`, 12 px indent per level, optional status dot left and a mono count right. Selected: `accent-surface` and `accent-border`. Unavailable (offline): `disabled` text and a hollow dot, still focusable so the reason can be read. |
| **Thumbnail tile** | A file, an asset or a stack | 3:2 image box with `radius-s`, caption line in mono (name left, time or rating right). Check box top left on screens that select for an action. Format badge bottom right. Selected: 2 px `accent` border and `accent-surface` and the check. Imported: image dimmed, "imported" badge, not selected by "Select all". Rejected: image dimmed with "✕". Loading: skeleton of the same size. Unreadable: `danger-surface` box with "cannot read". |
| **Badge** | A short fact on an item | 18 px, mono 11 px, `radius-s`; neutral, good, warning, danger. Never clickable. |
| **Status dot** | The state of a source or location | 8 px: `good` connected, `warning` busy, hollow ring offline. Always next to the word. |
| **Progress bar** | Work with a known length | 6 px (10 px for the main bar of a screen), `accent`; done `good`, paused `muted`, failed `danger`. A number stands next to every bar. Unknown length: the moving bar, with the text of what is being done. |
| **Spinner** | Work under about 2 s, or inside a button | 14 px ring. Never alone in an empty pane. |
| **Pane state** | Empty, loading or error of a region | Centred in the region: title (`type-heading`), one sentence, one button. |
| **Status bar** | Legend of the screen's keys | Key caps with their action. Holds no action. |

## 4.4 Messages and layers

| Component | Use | Specifics |
|---|---|---|
| **Banner** | A condition that lasts (a job runs, a destination is missing, a source can be formatted) | Full width above the content it concerns; info, good, warning, danger; glyph, title, one sentence, up to two buttons. Stays until the condition ends; cannot be dismissed while it is true. |
| **Inline message** | A problem with one field or one action | The reserved line under the field, or the summary line of the action bar. |
| **Toast** | The result of an action the user just took, with Undo | Bottom centre, 8 s, stays while hovered or focused; one line and at most one button. Never for an error and never the only place a fact is shown. |
| **Tooltip** | The name of an icon button, the full text of something cut, the reason a control is disabled | Shows on hover after 500 ms and on keyboard focus. Never holds an action or information found nowhere else. |
| **Popover, menu** | Options or a short list anchored to a button | `raised`, `radius-l`, level 1; rows as list rows. Opens on press, closes on `Esc`, on choice and on a press outside; focus returns to the button. |
| **Dialog** | A confirmation (§5.4) or a short form that must finish first | 440 px at most, `surface`, level 2. Title is the question with the object, text says the consequence, buttons are verbs with the safe one focused. `Esc` is the safe answer. One dialog at a time; never a dialog from a dialog. |

## 4.5 Choosing between them

- A fact the user needs while it is true: banner. The answer to what they just did:
  toast. What is wrong with this field: inline message. A question that must be
  answered before files are removed: dialog.
- Two to six exclusive options: segmented control. On or off: toggle button or
  checkbox (checkbox in forms, toggle button in toolbars). Filters: chips.
- Navigation between modules is the row of module buttons in the app bar; inside a
  module it is the navigation region; tabs are for views of one object.
