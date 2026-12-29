# Changelog

What changed in each release of martty, newest first. The binaries are on the
[releases page](https://github.com/turchenkoalex/martty/releases).

## Unreleased

## [0.1.16] - 2026-12-29

### New

- **More LaTeX is typeset.** Macros a formula defines with `\newcommand` or `\def`, `align*` and the other starred environments, `\braket`, `\argmax`, commutative diagrams (`CD`) and more used to show as code.
- **`json` and `yaml` Mermaid diagrams** draw the data as a tree.

### Changed

- **Mindmaps grow sideways.** Branches spread left and right of the root, as in Mermaid 13, so a mindmap takes fewer rows.

### Fixed

- **`\binom` has no fraction bar**, and the arrow of `\vec` sits over its letter.

## [0.1.15] - 2026-12-09

### Fixed

- **A tiny SVG can't eat all your memory.** An SVG that declares its own XML entities could cite one thousands of times, so a 78 KB file took over 11 GB to read; such an SVG, or one nested inside another, now shows its alt text.
- **Killing martty leaves the terminal usable.** On `kill`, a closed tab or Ctrl-C while it prints, martty leaves the pager's screen, turns keyboard echo and the activity indicator back to normal, and exits. Ctrl-C in an editor opened with `v` no longer ends the pager behind it.

## [0.1.14] - 2026-11-29

### Fixed

- **A link can't run commands through a crafted file name.** A `file://` link has to name an absolute path; one like `file://+!cmd.md` was read in the current directory, and `v` handed it to vim, which ran it as a command, or `Enter` handed `file://-a./x` to `open` as an option. A file name starting with `-` or `+` reaches the editor as `./name`.
- **`--remote` keeps requests out of your network behind a proxy too.** Images are fetched straight from their host and never through `HTTPS_PROXY` or `ALL_PROXY`, which resolved the name itself, past the check for private addresses; a proxy on a local address failed every image.
- **A cached image is shown only for its own URL.** Each cache file records its URL, so a document can't put its picture under another URL's name; images cached by an earlier version are downloaded again.
- **A downloaded document can't show or open your files.** Its `file:` images show their alt text and its `file:` links lead nowhere.

## [0.1.13] - 2026-11-28

### New

- **Kotlin, Swift, Dockerfile and more languages are highlighted.** Code blocks use bat's grammars, so `kotlin` (`kt`, `kts`) and the other languages bat knows are colored; TypeScript, TSX and JSX get their own grammar instead of JavaScript's.

### Fixed

- **Every Mermaid diagram type is drawn.** Sankey, mindmap, architecture, block, packet, kanban, radar, treemap, C4 and the other types Mermaid knows used to show `invalid mermaid: Unsupported diagram type`; `layout: elk` in a diagram's config works too.

## [0.1.12] - 2026-11-28

### Changed

- **`←` and `→` turn pages.** They page up and down like `b` and `Space`; wide code, tables and images are panned with `h` and `l`. In a full-screen diagram they still go to the previous or next diagram.

## [0.1.11] - 2026-11-28

### New

- **The tab shows the document's H1.** The tab title is now the first H1 and then the file name, as in `Getting started · README.md`, so several `README.md` open at once tell apart. A document without an H1, or whose H1 is just its file name, keeps the plain name.

### Fixed

- **A link selected with `Tab` is highlighted whole during a search.** When the link held a word found by `/`, only that word stayed reversed; now the whole link is.
- **Search keeps to the text.** `/` no longer matches quote bars and list indents, which could garble a wide code block inside a quote or a list while it was panned.
- **Search highlights survive a resize.** After the window changes size, the matches and the `3/17` counter stay on screen, instead of coming back only at the next key.

## [0.1.10] - 2026-11-28

### New

- **The Markdown source in the pager.** `s` shows the document as the Markdown it was written in, highlighted and with line numbers, and `s` again goes back to the rendered view at the same place. Search, `[`/`]`, the table of contents, copying and `-w` work there too.
- **Back several links at once.** After following links through several files, `B` lists them all, the document first, and `Enter` goes straight back to the one you pick, where you left it.
- **The tab is named after the document.** The pager sets the tab title to the file it shows, a file opened from a link included, and clears it on exit.
- **Activity in Rex.** While martty downloads a document or lays out a slow one, Rex shows a spinner on its tab with what it is doing, and an error martty exits with stays marked on the tab. In Ghostty the progress bar now shows during downloads too. Both show how much of a download is done, when the server says its size.
- **Progress while images download and diagrams are drawn.** With `--remote`, the indicator says how many images are downloading and how many are done, a document with many diagrams counts them as they are drawn, and the pager counts the images it draws as you scroll to them, instead of a bare spinner.
- **Rex marks the tab when a followed file changes.** With `-w` or `F`, a change to the file marks martty's tab as done in Rex, as a finished build does, so you know to look.
- **A failed download in the pager marks the tab in Rex.** When `Enter` on a link to a Markdown file on the web can't download it, Rex marks the tab with the error, as well as the status line saying so, until the next key.

## [0.1.9] - 2026-11-28

### New

- **Documents from the web.** Pass a URL instead of a file, and martty downloads the Markdown and shows it: `martty https://raw.githubusercontent.com/…/README.md`. A GitHub file page (`github.com/…/blob/…`) works too, and relative links in the document point back to the site. Its images load with `--remote`, as before.
- **Links to Markdown files on the web open in the pager.** `Enter` on an `http(s)` link to a `.md` file, including a GitHub file page, downloads it and shows it in a new view; `⌫` goes back. Other web links still open in the browser.

## [0.1.8] - 2026-11-28

### Changed

- **Headings are drawn in the text color, in bold.** They were the blue of your theme.
- **List bullets and numbers are the red of your theme.** They were cyan.

## [0.1.7] - 2026-11-22

### Changed

- **Headings are all one color.** Every level is drawn in the blue of your theme; H1 was magenta and H3–H6 had colors of their own. Levels still differ by size and underline.

## [0.1.6] - 2026-11-22

### New

- **Rex is supported.** It is built on libghostty, so images, diagrams, headings, theme switches and copying work as in Ghostty, and big headings are drawn in the font chosen in Rex's settings.

### Fixed

- **Search finds H1–H3 headings.** They are drawn as images, so `/` skipped them; now it moves to a heading that matches and counts it, without reversing its picture.

## [0.1.5] - 2026-11-22

### New

- **Images of a paragraph sit side by side**, as many as fit the width, the way a browser lays out inline images. A README's row of badges is a row again, not a column, and badges line up without stray gaps.
- **A broken Mermaid block says why in its panel:** `invalid mermaid: …` takes the label row where the language goes, instead of a red line above the block.

### Safer with untrusted documents

- **Escape sequences in a document no longer reach the terminal.** Control characters show as symbols (`␛`), so a Markdown file can't set your clipboard, retitle the window or fake a link, whether it holds raw bytes or `&#27;` entities.
- **Links open only what shows something:** `http`, `https` and `mailto` URLs and local files. Other schemes, programs, scripts and app bundles are not opened.
- **Images can't hang martty or eat memory:** local images are read only from regular files up to 64 MB (never `/dev/zero` or a pipe), and pictures over 64 megapixels are not decoded.
- **A diagram, formula or image that crashes its renderer falls back to text** instead of taking the viewer down.
- `--remote` refuses a few more ways of reaching the local network over IPv6.

### Fixed

- With `--remote`, a README with more than four remote images (badges) lost half of them.
- Switching the system theme twice in a row could make the pager jump around.
- Scrolling with the wheel during a slow layout could leave stray keys behind.
- Following a file (`-w`) could miss an edit saved while the document was being laid out.
- `0` resets the zoom exactly, so images aren't redrawn needlessly.
- Files that aren't UTF-8 open with replacement characters instead of an error.
- Links to files with `%` or `#` in their names open the right file.

## [0.1.4] - 2026-11-22

### New

- **Edit with `v`, as in `less`.** The pager hands the file to `$VISUAL` or `$EDITOR` (`vi` when neither is set) and lays it out again when the editor exits, so your edits show at once. Vim, Neovim, Nano, Micro, Helix, Emacs, Zed, Sublime Text, VS Code and Cursor open at the section on screen. The editor runs through `sh`, as git does, so the variable may hold arguments such as `zed --wait`.

### Changed

- **Keys:** the diagram on screen opens full screen with `o` (it was `v`).

## [0.1.3] - 2026-11-22

### Changed

- **Diagrams are readable at any height.** In the document a diagram fits the width only and keeps the terminal's text size; a tall one takes as many rows as it needs and scrolls with the document, instead of shrinking to two thirds of the screen.
- **Diagram labels wrap like Mermaid's.** They used to break after a dozen characters, often mid-word; long identifiers now stay whole.
- **Keys:**
  - `v` opens the diagram on screen full screen (it was `z`); `v`, `Space`, `Esc` or `q` close it.
  - `z` pages down, as in `less`.
  - The table of contents opens with `t` only (`o` no longer does).

## [0.1.2] - 2026-11-22

### New

- **`martty --help`** lists the options, the `MARTTY_` environment variables and the pager keys by topic, in color in a terminal and plain in a pipe.
- Run with no file and nothing on stdin, martty prints that help instead of an error.
- The pager's `?` screen shows the same keys as `--help`.
- **Homebrew:** `brew install turchenkoalex/tap/martty` (macOS on Apple silicon, Linux on x86_64 and arm64). The formula updates with every release.

## [0.1.1] - 2026-11-22

### New

- **Linux binaries** for x86_64 and arm64. They are static (musl), so they run on any distribution.
- `martty --version` (`-V`).
- **Faster on long documents.** Images, diagrams and headings are drawn only as they come within a screen of the view, on all cores. What was drawn is kept for the session, so zooming, resizing or saving a followed file redraws only what changed. On the demo, the first screen is ready in 22 ms instead of 96 ms.

### Fixed

- An image set as HTML (`<img>`) now has a blank line above it, and its alt text no longer appears under it.
- An image in a paragraph with text goes below the text, a blank line apart, without repeating its alt text.
- Alt text shown in place of an image is dimmed, without the 🖼 icon; an image with no alt text shows its file name.

### Changed

- No more build for Intel Macs; on one, build from source with `cargo install --git https://github.com/turchenkoalex/martty`.

## [0.1.0] - 2026-11-22

The first release of martty, a Markdown viewer built for [Ghostty](https://ghostty.org).

- **Images inline:** PNG, JPEG, GIF, WebP and SVG through kitty graphics; animated GIF and WebP play. `https://` images load with `--remote`.
- **Mermaid diagrams** rendered locally, without a browser, in your theme's colors. `z` opens one full screen, `+`/`-` zoom, `h`/`l` pan.
- **Big headings:** H1–H3 drawn large in the bold face of your Ghostty `font-family`, or in the bundled JetBrains Mono.
- **Math:** LaTeX formulas, inline and display, typeset with TeX's rules in STIX Two Math.
- **Theme-aware:** highlighted code, diagrams and headings take their colors from the terminal palette and follow Ghostty when it switches between light and dark.
- **The rest of Markdown:** tables that wrap inside their cells, GitHub alerts, task lists, footnotes, definition lists, front matter, emoji shortcodes, a subset of HTML, OSC 8 links.
- **A `less`-style pager:** search with highlighted matches, a table of contents, marks, following links (relative `.md` files open in the pager), copying as plain text over OSC 52, following a file as you edit it (`-w`), live re-layout on resize.
- **Fast on long documents:** images, diagrams and headings are drawn only as they come into view, on all cores, and kept for the session.

[0.1.16]: https://github.com/turchenkoalex/martty/compare/v0.1.15...v0.1.16
[0.1.15]: https://github.com/turchenkoalex/martty/compare/v0.1.14...v0.1.15
[0.1.14]: https://github.com/turchenkoalex/martty/compare/v0.1.13...v0.1.14
[0.1.13]: https://github.com/turchenkoalex/martty/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/turchenkoalex/martty/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/turchenkoalex/martty/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/turchenkoalex/martty/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/turchenkoalex/martty/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/turchenkoalex/martty/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/turchenkoalex/martty/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/turchenkoalex/martty/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/turchenkoalex/martty/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/turchenkoalex/martty/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/turchenkoalex/martty/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/turchenkoalex/martty/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/turchenkoalex/martty/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/turchenkoalex/martty/releases/tag/v0.1.0
