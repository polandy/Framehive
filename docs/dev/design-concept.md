# Design concept

This is the single binding source for UI work in Framehive. Every change to a `.slint`
file, to `ui-kit`, to a `*-ui` crate, to `apps/gui`, to a mockup or to on-screen copy
follows it. Where the mockups in `mockups/project/`, the `ui-kit` or an older document
disagree with it, this concept wins and the other one is fixed.

It consolidates what exists: the six approved mockups (v0.3), the `Theme` of `ui-kit`,
the import screen (IMPORT-025), ADR 0002, 0017, 0019 and 0055, architecture §6 and §10
and the requirements. The look stays; what differed from screen to screen is decided
here once.

- **Interactive reference:** [`design-concept/index.html`](design-concept/index.html)
  shows every token, every shared component in all its states and three key screens,
  in the dark and the light theme, at compact and wide width. Open it in a browser. When
  the text and the reference differ, the text binds and the reference is corrected.
- **Changing the concept:** a pull request changes the section, the reference and, when
  values change, `ui-kit` together. A new pattern is added here before a second screen
  uses it.

## Sections

Read the entry and only the section a change touches.

| § | Section | Decides |
|---|---|---|
| 1 | Principles (below) | What wins when two goals collide |
| 2 | [Layout](design-concept/02-layout.md) | Width classes, regions, grid, density |
| 3 | [Tokens](design-concept/03-tokens.md) | Colour, spacing, type, radius, elevation, motion, platform variables |
| 4 | [Components](design-concept/04-components.md) | Each shared component and its states |
| 5 | [Interaction](design-concept/05-interaction.md) | Pointer, keyboard, focus, undo and confirm, feedback |
| 6 | [Copy and tone](design-concept/06-copy.md) | Language rules, glossary words, numbers and dates |
| 7 | [Accessibility](design-concept/07-accessibility.md) | Contrast, motion, screen readers |
| 8 | Review checklist (below) | How to check a change in minutes |
| 9 | [Follow-ups](design-concept/09-follow-ups.md) | Where today's UI and mockups deviate |

## 1. Principles

When two rules collide, the earlier principle wins.

1. **The files are safe, and the screen proves it.** The user decides whether to format
   a card from what Framehive shows.
   - Do: state the verified count, the destination and what blocks a release in words
     ("26 files do not have 2 verified copies yet").
   - Don't: show green, a check mark or "done" for anything that is not verified.
2. **The photo is the content; the interface steps back.** Chrome is neutral grey
   without a colour cast, and the accent colour marks only selection, focus and the one
   primary action.
   - Do: give the grid and the loupe the space; keep the image surround dark in both
     themes.
   - Don't: add decoration, gradients, tinted surfaces or a second accent colour.
3. **Keyboard first, pointer equal.** A session of 2,000 files is culled with keys
   (requirement N14).
   - Do: give every action a key or a place in the focus order, and show the key next
     to the action.
   - Don't: build an action that exists only on hover, on right-click or by drag.
4. **Nothing waits, nothing jumps.** Work runs in jobs; the window stays usable
   (requirement J1).
   - Do: reserve the space of content that arrives later; show progress with a number.
   - Don't: block the window with a spinner, or move a control after the user aimed
     at it.
5. **One word, one look, one place.** The same thing has the same name, component and
   position on every screen.
   - Do: take the word from the glossary and the component from `ui-kit`.
   - Don't: draw a look-alike in a view or introduce a synonym ("folder" for
     "destination").
6. **Reversible by default, explicit when not.** Rating and selecting are instant and
   undoable; removing files asks once and says exactly what happens.
   - Do: offer Undo for a bulk change; name count and size in a confirmation.
   - Don't: ask "Are you sure?" for something Undo can restore.

## 8. Review checklist

Apply it to the diff and the pull request's screenshots. One "no" blocks "ready", unless
the pull request changes this concept in the same change.

**Tokens (§3)**
- [ ] No colour, size, radius, spacing or font literal in a view; all come from `Theme`.
- [ ] New or changed colours have a dark and a light value and meet §7 contrast.

**Reuse (§4)**
- [ ] Every control is a `ui-kit` component; nothing in the view imitates one.
- [ ] A new shared component is in `ui-kit`, in §4 with all its states, and in the
      reference.

**Layout (§2)**
- [ ] Screenshots show the wide and the compact class; nothing is clipped or overlaps
      at 480 px, and no action is lost in compact.
- [ ] Regions keep their place: app bar, navigation left, details right, action bar
      bottom with the primary action at the right.

**States (§4)**
- [ ] Each changed component handles default, hover, focus, active, disabled and, where
      it applies, loading, empty and error.
- [ ] Each pane that loads data has an empty, a loading and an error state.

**Interaction (§5)**
- [ ] Every action is reachable by keyboard; focus is visible and its order follows the
      reading order.
- [ ] No action only on hover; pointer targets are at least 24 px with 32 px controls.
- [ ] Nothing moves when a state changes; messages use reserved space.
- [ ] Work over 1 s shows progress; a removing or irreversible action confirms per §5.4;
      a bulk change offers Undo.

**Copy (§6)**
- [ ] Sentence case, glossary words, no new synonym; numbers, units, dates as in §6.3.
- [ ] An error says what happened and what to do next; every string is translatable
      (`@tr`).

**Accessibility (§7)**
- [ ] Every interactive element has an accessible role and name.
- [ ] No meaning by colour alone; motion respects the reduced-motion setting.

**Record**
- [ ] The verdict names the sections checked, and the screenshots follow
      `pull-requests.md` §5 (light and dark when colours change).
