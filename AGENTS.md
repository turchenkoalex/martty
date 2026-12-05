# martty — Agent Guide

## What is this

A Markdown viewer for the terminal, built for [Ghostty](https://ghostty.org) and Rex,
which is built on libghostty. It
renders Markdown to ANSI text, draws images, Mermaid diagrams and H1–H3 headings with
kitty graphics, and shows long output in a `less`-like pager. `README.md` describes the
user-facing behavior; keep it in sync when that behavior changes.

**Ghostty and Rex are the only targets.** Use what Ghostty supports (kitty graphics with
Unicode placeholders, OSC 8, synchronized output, theme color queries); Rex shares its
terminal core, so the same escape sequences work there. What differs between the two lives
in `terminal/`, behind the `Terminal` trait chosen once from `TERM_PROGRAM`: the font for
image headings (Ghostty's config, Rex's macOS defaults) and how martty reports that it is
busy (OSC 9;4 in Ghostty, OSC 7501 in Rex). Put anything else that differs there too, not
in `if rex` branches elsewhere. Don't add workarounds for other terminals. When a capability is missing,
fall back to plain styled text.

## Commands

```bash
cargo run -- demo.md                  # view the demo, which exercises every feature
cargo build --release                 # LTO + stripped binary
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
```

CI (`.github/workflows/ci.yml`) runs the last three on every push to `main` and every pull
request: fmt and clippy on Linux, tests on macOS and Linux. Run them before committing.

Rendering can only be checked by eye in a real Ghostty window. When a change affects
output, say what to look at in `demo.md` instead of claiming it looks right.

## Architecture

```
src/
├── main.rs        # args, reading input, choosing between stdout and the pager
├── help.rs        # `--help` and the pager keys it shares with the `?` screen
├── render/        # pulldown-cmark events → lines of styled text
│   ├── mod.rs     # Config, `render`, event dispatch
│   ├── document.rs # rendered Document, lines, image rows for panning
│   ├── layout.rs  # containers (quotes, list items), line prefixes, block spacing
│   ├── inline.rs  # inline styles, code spans, list and task markers
│   ├── blocks.rs  # headings, code blocks, rules, front matter
│   ├── table.rs   # tables: column widths, wrapping inside cells
│   ├── formulas.rs # inline and display math placed as images
│   ├── links.rs   # link targets (relative → file://), heading anchors
│   ├── highlight.rs # syntect scopes → palette colors
│   ├── images.rs  # images, diagrams and image headings placed via kitty
│   ├── upload.rs  # uploads deferred until their lines are near the screen, run in parallel
│   ├── scan.rs    # passes over all events before layout: prefetching, list lengths
│   ├── span.rs    # styled text spans and their SGR/OSC 8 output
│   ├── slice.rs   # cutting a column range out of an ANSI line, for panning
│   └── wrap.rs    # word wrapping by display width
├── style.rs       # SGR colors and attributes
├── term.rs        # capability probe (one round-trip), raw mode, window size
├── kitty.rs       # kitty graphics transmission and Unicode placeholders
├── cache.rs       # session cache of encoded uploads, keyed by what their pixels depend on
├── diacritics.rs  # generated row/column diacritics table, don't edit by hand
├── picture/       # image formats: sniffing, JPEG/GIF/WebP decoding, SVG, downscaling, bundled fonts
├── remote.rs      # https images, opt-in per run, fenced in; disk cache
├── web.rs         # a Markdown document given as a URL; GitHub file pages read raw
├── mermaid.rs     # merman → SVG → resvg → kitty
├── math.rs        # LaTeX → latex-rust SVG → resvg → kitty
├── heading.rs     # H1–H3 rasterized with fontdue in the terminal's font or bundled JetBrains Mono
├── progress.rs    # one activity indicator for nested busy stretches: layouts, downloads, drawing
├── terminal/      # what differs between Ghostty and Rex: the font, activity reports
├── panics.rs      # panics in parsers of untrusted input caught; messages kept off the pager screen
├── signals.rs     # INT, TERM and HUP: the terminal restored before exiting
└── pager/         # alternate-screen pager
    ├── mod.rs     # `run` loop, view stack, relayout, following files, terminal enter/leave
    ├── view.rs    # one view: document, scroll, pan, zoom, marks; position across relayouts
    ├── search.rs  # matches, their highlight and the counter
    ├── overlay.rs # key help and the table of contents
    ├── copy.rs    # OSC 52 and plain-text copies of code, the screen, the document
    ├── keys.rs    # reading the tty and keys (legacy and kitty keyboard protocol)
    ├── theme.rs   # theme switch reported by Ghostty (DEC 2031): colors again, relayout
    ├── links.rs   # links found by OSC 8, Tab selection highlight, opening
    ├── input.rs   # key bindings, scrolling, marks, zoom, pan
    └── draw.rs    # frame and status line
```

- Images are transmitted once and then placed as Unicode placeholder characters, so every
  rendered line is plain text. The pager scrolls, clips and pans by redrawing lines and
  never re-sends pixels. Keep this invariant: anything drawn as an image must still be a
  sequence of text lines.
- Layout only sizes an image placed on its own rows (`Renderer::place`): drawing,
  compressing and base64 go into a job in `Document::uploads`, which the pager runs when the
  lines come within a screen of the view (`Document::take_uploads`) and printing runs all
  at once. Jobs run on other threads, so what they capture must be `Send`; wrap the work in
  `cache::transmit` with a key of everything the pixels depend on. Only inline formulas go
  straight into `Document::preamble`.
- A document is untrusted. Text reaches the terminal only through `Span::new`, which shows
  control characters as symbols (`␛`), and URLs only through `links::resolve`, which
  percent-encodes them; keep it that way. Calls into merman, usvg/resvg, latex-rust,
  syntect and the decoders go through `panics::catch`, so a panic there falls back to text.
- Terminal capabilities come from the single probe in `term.rs`. Add new queries to that
  round-trip, before the DA1 sentinel, instead of a separate one. `MARTTY_IMAGES` and
  `MARTTY_TEXT_SIZING` override detection.
- Colors follow the user's theme: derive them from the probed palette and
  foreground/background, never hardcode a light or dark scheme.
- An inline image (a `$…$` formula) is one row of placeholder cells inside a text span, so
  it wraps with the words around it; it must never be wider than the line.
- H1–H3 are images only until Ghostty supports OSC 66; then they go back to text.

## Dependencies

Every new crate must give something we can't write in an evening. Keep a crate's default
features off and enable only what is used. martty has no cargo features of its own: every
build does everything, and binary size is not a goal. What a terminal can't show falls back
to text at run time, not at build time.

## Code style

- Rust 2024 edition. Follow the `rust-best-practices` skill in `.agents/skills/`.
- **No `unwrap`/`expect`** in non-test code (clippy warns on both). Return a `Result` or
  handle the failure; a missing capability or a broken image falls back to text, it never
  panics.
- **`unsafe` stays in `term.rs` and `pager/keys.rs`** for the `libc` terminal calls (`poll`,
  `ioctl`, `tcgetattr`/`tcsetattr`). Keep each block to the single call and don't spread it
  to other modules.
- **Restore the terminal on every exit path**: raw mode, alternate screen, alternate scroll mode.
  Rely on `Drop` guards, not on cleanup at the end of a function. A fatal signal skips `Drop`;
  `signals.rs` undoes what it was told is set up, so record new terminal state there too.
- **Width is measured in cells** with `unicode-width`, never in bytes or `char`s.
- Comments say what the code cannot: why, terminal quirks, protocol details, units (cells
  vs pixels). Don't add comments that restate a name or narrate the next line. When
  changing code, delete such comments in the part you touch and fix stale ones; don't
  sweep untouched files just for that. Name the escape sequence a raw byte string sends
  (`DEC 2026`, `OSC 8`), since the bytes themselves are unreadable.

## Keeping files small

- **Files** — `tests/source_file_size.rs` caps each `src/` file at 500 code lines (blank
  lines, `//` comments, the trailing `#[cfg(test)]` module and `tests.rs` files don't
  count). Larger files are listed in `OVERSIZED_FILES` with their size; the test fails if
  they grow, and also if they shrink without the entry being lowered.
- **Functions** — clippy `too_many_lines` (over 100 lines) is enabled in `Cargo.toml`.

When a module grows, turn it into a directory module and split it by concern, as
`render/` is. When changing an oversized file, first move out the part being changed, then
lower its cap. Raising a cap is a deliberate exception; say why in the commit message.

## Changelog and releases

`CHANGELOG.md` is the one description of each release. Note a user-facing change under
`## Unreleased` in the commit that makes it: what the reader notices, not how the code
changed. A release renames that heading to `## [X.Y.Z] - YYYY-MM-DD`, starts a new empty
`## Unreleased` above it and adds the compare link at the bottom, in the same commit as the
version bump.

`.github/changelog.py` turns the file into the GitHub release notes (`notes X.Y.Z`, used by
`release.yml`, which fails on a tag without its section) and the site's changelog page
(`page`, run by `pages.yml` on `site/changelog.html`). The same `page` run on
`site/index.html` puts the latest released version in place of each `<!-- version -->`. To
preview the page:
`python3 .github/changelog.py page site/changelog.html /tmp/changelog.html`.

## Testing

Unit tests sit inline in `#[cfg(test)] mod tests` blocks. Test rendering on its text
output without color codes. There is no terminal in tests: `render` takes a `Config`
built from the probed capabilities, so tests construct one instead of probing.

Snapshot tests render every `tests/fixtures/*.md` as plain text at 60 columns and compare
it with `tests/snapshots/*.snap` (`insta`). When a change alters output on purpose, update
them with `INSTA_UPDATE=always cargo test` (or `cargo insta review`) and read the diff of
the `.snap` files before committing. Cover a new block or inline feature with a fixture.
