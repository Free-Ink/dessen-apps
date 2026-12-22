# Minimal

A home launcher for CrossPoint and FreeInk e-paper readers: the screen the
reader shows when it starts or when you leave a book. It is a short menu in
the middle of the screen, and you can edit it to build a home of your own.

It is a [dessen](https://github.com/Free-Ink/dessen) app. Dessen apps are
small RISC-V programs that run in a sandbox inside the reader's firmware. It
is written in Rust on [XPUI](https://github.com/XPUI-Framework/xpui-framework),
a SwiftUI-style UI framework for e-paper. It is the Rust version of dessen's
C app `apps/minimal.c`, and looks as that one does. Its manifest,
[`apps/minimal_xpui.json`](../../minimal_xpui.json), says `"home": true`, so
the firmware can run it in place of its own home screen. The manifest also
holds what a store lists, and its icon is
[`apps/minimal_xpui.png`](../../minimal_xpui.png).

## What it does

- It lists **Continue Reading**, but only if you have read a book. Then it
  lists **Library**, **Files**, **Dice** and **Settings**.
- Choosing an entry opens it:
  - Continue Reading opens the most recent book;
  - Library, Files and Settings open the firmware's own screens;
  - Dice opens another dessen app.
- Opening something ends the launcher. The firmware runs the launcher again
  when what it opened exits.
- Back does nothing: this is the device's root screen, so there is nowhere
  to go back to.

Up and Down (Previous and Next) move the selection, round from the last
entry to the first, and Confirm opens the selected entry. On a touchscreen,
a tap selects an entry, shows it selected, and then opens it.

## Its screen

```
                 4:00 PM  72%                <- the time and the charge, small

              • Continue Reading             <- selected: a bullet, bold words,
                ══════════════                  a heavy underline
                   Library
                   ───────
                    Files
                    ─────
                    Dice
                    ────
                  Settings
                  ────────
```

There is one screen, `Home`. It has no bar, no title and no hint line, like
the firmware's own home: just the status line, centred 24 px from the top,
and the menu, centred on the whole screen. Each entry is 56 px tall, its
words in the title face, underlined as wide as they are.

## How it is built

The code goes from the data to the screen:

| Module | What it holds | XPUI pieces it uses |
|---|---|---|
| [`src/main.rs`](src/main.rs) | The app's memory (`heap!`, `stack!`) and its start, `App::new(Home::new()).keep_root()`: `keep_root` keeps Back on the root screen. It also names `device`, the way `menu.rs` and `board.rs` reach the reader. | `App`, `xpui_dessen::main!`, `heap!`, `stack!`, `system` |
| [`src/menu.rs`](src/menu.rs) | The model: `Entry` (a label and what it opens), `MENU`, a fixed table with Continue Reading first, `entries`, the menu with or without it, and `first_book`, the most recent book's path from the recents list. Plain data and plain functions. | none |
| [`src/board.rs`](src/board.rs) | The data: whether there is a book to continue, and opening an entry. It reaches the reader only through `device`, so the unit tests run it against a stand-in. | none (`device`'s calls only) |
| [`src/screen.rs`](src/screen.rs) | The `Home` screen: what it shows (the entries, the status line, read once when the launcher starts), its body, and `update`, which opens the chosen entry. | `Screen`, `ZStack`, `StatusText`, `ClockFormat`, `xpui_dessen::status` |
| [`src/views/status_line.rs`](src/views/status_line.rs) | `StatusLine`: the time and the charge in the small face, centred at the top. | `Text`, `Font::ui_small`, `padding_edges`, `frame` |
| [`src/views/menu_list.rs`](src/views/menu_list.rs) | `MenuList`: the entries in a column, centred on the screen. | `VStack`, `frame` |
| [`src/views/entry.rs`](src/views/entry.rs) | `MenuEntry`, one entry as a tap target, and `EntryWords`, its words drawn plain or selected. | `Text`, `Font::title`, `border_edges`, `overlay`, `on_tap`, `when_focused` |
| [`src/views/styles.rs`](src/views/styles.rs) | The sizes and the two looks, `PLAIN` and `SELECTED`: the C original's values. | `FontStyle` |

The screen is composed, not laid out: it never says where anything goes.

- `Home::body` is a `ZStack` of two layers as large as the screen: the
  status line, framed to the top, and the menu, framed to the middle.
- Each entry is its words in a band as wide as the screen and 56 px tall.
  The underline is a `border_edges(Edges::BOTTOM, ...)` on the words, so it
  is as wide as they are. Equal padding on both sides of the words keeps
  them centred, and the bullet is laid over the left padding.
- The selection is XPUI's focus. `on_tap` makes each entry a focus stop, so
  Up, Down, Confirm and taps work with no code in the screen;
  `when_focused` paints the entry in the `SELECTED` look while it holds the
  focus. A tap target carries no mark of its own, so there is no grey fill.
- The menu never changes while the app runs, so it is a plain stack of
  five entries, not a lazy list.

`Home` reads the board once, in `Home::new`: whether there is a book, and
the status line. After that, the screen is a function of its state.
Continue Reading reads the book's path from the recents list only when it
is chosen, so the app keeps no copy of it.

To make your own home, edit `MENU` in `src/menu.rs`.

## Build, run and test

From the repository's root (the [README](../../../README.md) lists what you
need):

```sh
make                                     # build/minimal_xpui.bin, the image a device runs
dsn run --app apps/xpui/minimal --board x4pro   # on CrossPoint's firmware, in eink-qemu
make screens APP=minimal                 # its screen tests
make unit                                # the unit tests, menu.rs's and board.rs's
dsn report --app apps/xpui/minimal --peaks      # bytes, memory and the peaks
```

- **Screen tests.** They live in
  [`tests/xpui/minimal.scenarios`](../../../tests/xpui/minimal.scenarios).
  Nine walks cover the key path, wrapping round, each kind of launch, Back,
  and a tap on a touch board; their checks say what is selected and that
  every entry is centred under the status line. Their goldens are in
  `tests/xpui/golden/minimal_xpui/`.
- **Unit tests.** They live in
  [`tests/xpui/unit/minimal`](../../../tests/xpui/unit/minimal). They cover
  the menu, Continue Reading, and reading the most recent book from a short,
  a long and a broken recents list.

## Memory

Every dessen app must fit in 61,440 B (code, data, heap and stack) to run on
boards without PSRAM, the X3 and the X4 among them.

| | Before (on `kit`) | Now |
|---|---|---|
| Image (`app.bin`) | 23,536 | 26,884 |
| Heap: peak / given (`heap!`) | 1,064 / 1,792 | 3,360 / 4,864 |
| Stack: peak / given (`stack!`) | 1,752 / 2,816 | 1,508 / 2,560 |
| Asked for in all | about 28,200 | 34,544 of 61,440 |

The peaks were measured on the VM with keys and taps, from 480x800 to
1072x1448. The heap and stack are sized from them by the rule in
[`docs/xpui-apps.md`](../../../docs/xpui-apps.md). Most of the code is
XPUI. Most of the heap is the menu's views: each entry holds both its plain
and its selected look (`when_focused`).
