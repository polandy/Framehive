# 5. Interaction

Part of the [design concept](../design-concept.md).

## 5.1 Pointer and targets

- Framehive is used with a pointer and a keyboard. It has no touch mode.
- A control is 32 px high. The smallest target is 24 × 24 px, with at least 8 px to the
  next target. In a list or a line of text the whole row or label is the target.
- A press acts on release inside the target. Double-click opens (a tile opens the
  loupe); it never does something a single key cannot.
- Selection in a grid: click selects one, `Ctrl`/`⌘`-click toggles, `Shift`-click
  extends, dragging on empty space draws a rubber band (requirement V5). On screens
  that select for an action (import), the check box of a tile toggles it without
  changing the rest.
- **No action exists only on hover.** Hover may highlight and may show a tooltip. A
  control that appears on hover must also appear on keyboard focus and when the item is
  selected.
- Drag and drop is always a second way; the same result is reachable by a button or
  key.

## 5.2 Keyboard

Every action is reachable by keyboard (architecture §6, requirement N14).

| Key | Does |
|---|---|
| `Tab`, `Shift+Tab` | Next and previous control. Order: app bar, navigation, toolbar, content, details, action bar; inside a region left to right, top to bottom. |
| Arrow keys | Move inside a composite: grid, list, tree, segmented control, tabs, rating. A composite is one `Tab` stop. |
| `Enter` | Activates the focused control; in a grid opens the loupe. In a form it activates the primary button only when no multi-line field has focus. |
| `Space` | Toggles the focused control; on a tile toggles the selection (import) or opens the loupe (library), as the status bar says. |
| `Esc` | Closes the top layer, else leaves the sub-screen, else clears the selection. Never destroys input without asking. |
| `Ctrl`/`⌘`+`K` | Focuses the search of the screen |
| `Ctrl`/`⌘`+`A` | Selects all in the focused grid or list |
| `Ctrl`/`⌘`+`Z`, `Shift`+ that | Undo, redo |
| `P`, `X`, `1`–`5`, `0`, `6`–`9`, `T` | Keep, reject, rating, clear rating, color label, tag (requirement B6) |
| `G`, `C`, `Z` | Grid, compare, 100 % in the loupe |

- Single-letter keys act only while no text field has focus.
- A shortcut is shown where its action is: as a key cap in the button, or in the
  status bar. A shortcut that is shown nowhere does not exist.
- A new shortcut is added to this table in the same change. No screen redefines a key
  of this table.

## 5.3 Focus

- The focus ring (§4.1) is always visible on the focused control when the keyboard is
  used. It is never hidden behind a sticky bar or clipped by a scroll area; the view
  scrolls the focused item into sight.
- Opening a layer moves focus into it: a dialog to its safe button, a popover to its
  first row, an overlay panel to its first control. Closing returns focus to the
  control that opened it.
- A dialog keeps focus inside until it closes.
- When the focused item disappears (a file is filtered out, a job ends), focus moves
  to the next item, else the previous, else the region. It never jumps to the top of
  the window.
- After an action the focus stays where it was. With auto-advance on, a rating key
  moves to the next asset (requirement B6).

## 5.4 Undo and confirm

| The action | Examples | Rule |
|---|---|---|
| Changes metadata or selection | Rating, pick state, color label, tag, select, job code | Instant. Pressing it again clears it. `Ctrl`/`⌘`+`Z` undoes it. No confirmation. |
| Changes many items at once | Reject 18 assets, clear the selection of 400 files | Instant, with a toast "18 assets rejected" and **Undo**. |
| Starts or stops work that can resume | Import, pause, cancel an import | Instant, no confirmation. The screen says what was done and that it resumes ("Stopped. The import resumes on the next start."). |
| Removes files or cannot be undone from inside Framehive | Remove RAWs (to the trash), move mode after verification, deleting a profile, a migration | A dialog (requirements G1, M3, B30). |
| Leaves unsaved input | Closing an edited profile or name template | A dialog with "Save", "Discard", "Keep editing" (focused). |

A confirmation dialog:

- asks about the object in its title: "Remove 214 RAW files?";
- states the consequence with numbers: how many files, how many bytes, where they go
  ("12.8 GB move to the trash. The JPEGs of these assets stay.");
- has two buttons that are verbs: the safe one ("Keep files") is focused and is what
  `Esc` does; the other repeats the action and its count ("Remove 214 RAWs") in solid
  `danger`;
- is never used to announce a result, and never has "OK", "Yes" or "No" as labels.

Framehive never asks the user to type a word to confirm, and never offers "Don't ask
again" for an action that removes files.

## 5.5 Feedback and time

| The work takes | Show |
|---|---|
| Under 100 ms | The result. No indicator. |
| 100 ms to 1 s | The pressed state; the result replaces it. |
| 1 s to about 10 s | A spinner in the control that started it, with a label that names the work. |
| Longer, or it has parts | A job: a progress bar with files done of files planned, throughput and time remaining (requirement N12), in the job indicator on every screen. |

- The window never blocks. The user can leave a running job, cull, and plan the next
  source (requirement J2).
- Numbers that update in place keep their width (tabular figures) and update at most
  twice a second. A value that is not known yet shows "–", never 0.
- A job that ends says so where the user is: the job indicator changes, a desktop
  notification is sent when the window is not focused (requirement N13), and the
  release banner of the source appears on every screen (requirement J7).
- An error appears next to its cause and stays until it is resolved or dismissed. It
  names what failed, the reason and the next step, and offers that step as a button
  (§6.4). An error never appears only as a colour, a toast or a log line.

## 5.6 No layout shift

- Content that arrives later (thumbnails, counts, metadata) has its final size
  reserved from the first frame.
- A message never pushes a control away: field messages use their reserved line, the
  action bar has a fixed summary line, banners appear above the content and only move
  the scrolling content.
- A control keeps its position when its state changes. "Pause" becomes "Resume" in the
  same place with the same width; a disabled button stays where it was.
- Sorting or filtering keeps the focused item in sight.
