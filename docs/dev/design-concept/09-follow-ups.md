# 9. Follow-ups

Part of the [design concept](../design-concept.md). This is where today's UI, mockups
and documents deviate from the concept. Nothing here is fixed by the change that
introduced the concept; each line is a follow-up. Remove a line in the change that
fixes it.

The import screen was rendered with Slint's software renderer at 480, 720, 820 and
1440 px width on 2026-12-12 to find these.

## 9.1 `ui-kit` (`crates/ui-kit/ui/ui-kit.slint`)

1. `Theme` has dark values only; no light theme and no follow-the-system (§3.1, §3.5).
2. `Theme.background` is `#111214`, the page colour around the mockup artboards, not
   the app background `#17181A` (§3.1).
3. `Theme` lacks `chrome`, `raised-hover`, `pressed`, `inset`, `border-control`,
   `disabled`, `on-accent`, `danger`, `focus`, the status surfaces, and every spacing,
   size, radius and type token except `spacing` (§3).
4. `Button` has no focus ring, no keyboard activation, no accessible role or name, no
   disabled or loading state and no primary, quiet or danger variant (§4.1, §4.2, §7.4).
5. `Button` has no horizontal padding: "Sort: capture time" and "Select all" touch the
   border (§4.2).
6. No shared checkbox, text field, segmented control, chip, card heading, badge,
   progress bar, banner, toast, dialog or pane state exists yet (§4).
7. The fonts are whatever the system provides; IBM Plex is not shipped (§3.3).
8. `crates/ui-kit/README.md` lists `Card` only, not `Button`.

## 9.2 Import overview (`modules/import/import-ui/ui/import-main.slint`)

9. The job code field is a `std-widgets` `LineEdit`: it renders light on the dark
   theme and stretches to about 170 px height in every group (§3, §4.2).
10. A file row draws its check as the text `[x]` / `[ ]`, is not reachable by keyboard
    and has no accessible state (§4.2, §7.4).
11. The columns of a file row stretch evenly, so the check, the name and the time are
    far apart at 1440 px (§2.3).
12. Literals in the view: `28px`, `4px`, `160px`, opacity `0.42` (§3; dimming is 40 %).
13. "Import" is a default button, not the primary one, and looks enabled with nothing
    selected (§2.2, §4.1).
14. An error is shown in `warning` colour and replaces the selection count in the same
    line (§3.1, §5.6).
15. The timeline gap and "New" / "All" are rows of separate buttons, not segmented
    controls (§4.2).
16. "Sort: capture time" changes its label with its state instead of opening a menu
    (§4.2, §6.2).
17. Copy: "Job Code" → "Job code"; "None" → "Select none"; "1 files"
    (`modules/import/import-ui/src/screen.rs`, no plural form) (§6.2, §6.5).
18. No empty, loading or error state for the file list (§4.1).
19. No sources navigation, no plan details, no thumbnails; the group heading repeats
    the source in every group (§2.2; tracked in `TODO.md`).

## 9.3 Import progress (`modules/import/import-ui/ui/import-progress.slint`)

20. "Pause" and "Cancel" stay enabled at 100 %, and nothing says the import is
    complete (§4.1, §5.5).
21. The four numbers are body text in one line, not stats; label and value are joined
    into one string ("Progress 100%"), which cannot be translated (§3.3, §6.2).
22. The layout spreads its lines over the window height, so the gaps change with the
    window (§2.3).
23. "Backup" → "Backup destination"; the release text "… not saved everywhere" does
    not follow the release pattern (§6.4, §6.5).
24. Literals in the view: `24px`, `6px`, `3px` (§3).
25. Warnings and the release verdict are coloured text lines, not banners; a warning
    log line differs by colour alone (§4.4, §7.2).
26. No back button to the overview and no job indicator (§2.2).

## 9.4 Window and application

27. `import-window.slint`: `min-width: 720px`; below that the content is clipped and
    nothing reflows. There is no compact or medium layout (§2.1).
28. No string uses `@tr` (`modules/import/import-ui/ui/*.slint`, `screen.rs`) (§6.2).
29. `xtask` has no screenshot command, so review screenshots are made by hand
    (ADR 0017 §7 plans one).

## 9.5 Mockups (`mockups/project/*.dc.html`)

30. Dark only; no light variant, no compact or medium width (§2.1, §3.1).
31. No focus style, and no disabled, loading, empty or error state is drawn (§4.1).
32. Buttons are 36 px in `Progress` and `Loupe`, 32 px elsewhere; cards differ in
    padding and radius between `Main` and `Progress` (§3.2).
33. Radii of 2, 3, 5, 10 and 14 px and gaps of 6, 10, 14, 18, 20 and 22 px are outside
    the scales; text of 10 px is below the minimum (§3.2, §3.3).
34. Star colour, Keep and Reject colours and the dimming opacity differ between
    `Library` and `Loupe` (§3.1).
35. `Library` says "Unrated", `Loupe` says "open" for the pending pick state (§6.5).
36. Dates appear as "Sat, Oct 12", "Oct 12 · Sat", "12.10.2026" and ISO (§6.3).
37. "Job Code", "Naming & Folders", "Backup & Safety" are in title case (§6.2).
38. Shortcuts are key caps in `Loupe` and plain text in `Main` and `Library` (§4.2).
39. The back button is "Back", "Overview" or "Grid" (§2.2).
40. "…" is written with and without a space before it; "✕" and "×" both remove (§6.2).
41. German words remain: profile slugs, `~/Pictures/Handy`, internal state values.
42. `Main` shows a profile button and settings in the app bar, `Library` does not; the
    job indicator is a link in one and a popover in the other (§2.2).
43. `Library` and `Template` both call a different component "chip" (§4.2).
44. Every file loads `./support.js`, which is not in the repository.

## 9.6 Documents

45. `docs/dev/pull-requests.md` §5 asks for 2–3 screenshots cropped to the change;
    §2.1 here asks for the wide and the compact class. Align the two.
46. ADR 0055 §4 rejects pixel comparison, while ADR 0017 §7 and architecture §9 still
    plan hashed screenshot tests.
47. Requirement V6 allows a timeline gap from 5 min; IMPORT-025 starts at 15 min.
48. `.claude/commands/review.md` does not mention the design concept; the `pr-review`
    skill does.
49. `CLAUDE.md` ("Read first") and `crates/ui-kit/README.md` do not point to the concept.
