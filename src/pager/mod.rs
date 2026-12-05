//! A small `less`-like pager on the alternate screen.
//!
//! The document is a list of finished lines (images are Unicode placeholder
//! text, see `kitty.rs`), so scrolling is just redrawing a window of lines.
//! Redraws are wrapped in synchronized output (DEC 2026) to avoid tearing.
//! Images are uploaded only as they come within a screen of the view.
//!
//! Views form a stack: the document, and on top of it optionally a single
//! diagram opened full screen (`o`). `+`/`-` re-render
//! images and diagrams at another zoom; ones wider than the screen are panned with
//! `h`/`l` by redrawing their placeholder rows from a later image column —
//! the image itself is not re-sent.
//!
//! `s` switches a view between the rendered document and its Markdown
//! source; both are laid out with the same heading anchors, so the place is
//! kept as on any relayout.
//!
//! `v` leaves the alternate screen for the user's editor and lays the
//! views out again when it exits.
//!
//! With following on (`-w`, `F`), the file is checked for changes on every
//! wake-up and laid out again when it changes, keeping the place by content.
//!
//! Ghostty reports theme switches (DEC 2031); the pager then asks for the
//! colors again and lays every view out in them.
//!
//! Keys use the kitty keyboard protocol ("disambiguate", `CSI > 1 u`), so
//! Esc and Alt combinations are told apart. Its flags are kept per screen,
//! so they are pushed after entering the alternate screen and popped before
//! leaving it.
//!
//! The mouse is left to Ghostty, so selecting text and Cmd+clicking OSC 8
//! links work as anywhere else. Alternate scroll mode (DEC 1007) makes
//! Ghostty turn the wheel into arrow keys on the alternate screen.

mod copy;
mod draw;
mod editor;
mod input;
mod keys;
mod links;
mod overlay;
mod search;
#[cfg(test)]
mod tests;
mod theme;
mod view;

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::render::Document;
use crate::term::{self, RawMode, Size, Theme};
use crate::terminal::Status;
use crate::{kitty, panics, progress, remote, signals, web};

use keys::read_keys;
use overlay::Overlay;
use view::{Kind, View};

/// Also saves the tab title on the title stack (XTWINOPS 22), for `LEAVE`.
const ENTER: &str = "\x1b[?1049h\x1b[>1u\x1b[?25l\x1b[?7l\x1b[?1007h\x1b[?2031h\x1b[22;2t";
/// Clears the title the pager set (OSC 2), then restores the saved one
/// (XTWINOPS 23). Rex has no title stack: the tab goes back to its own name.
const LEAVE: &str =
    "\x1b]2;\x1b\\\x1b[23;2t\x1b[?2031l\x1b[?1007l\x1b[?7h\x1b[?25h\x1b[<u\x1b[?1049l";
/// Longest tab title, in chars; a tab shows far less.
const MAX_TITLE_CHARS: usize = 100;

/// What to lay out: the document, a Markdown file opened from a link (on
/// disk or downloaded), or one diagram full screen.
pub enum Layout<'a> {
    Document,
    File(&'a Path),
    Remote { url: &'a str, markdown: &'a str },
    Diagram(&'a str),
}

/// How to lay a view out.
#[derive(Debug, Clone, Copy)]
pub struct Params {
    pub size: Size,
    /// Image and diagram zoom; 1.0 fits the screen.
    pub zoom: f32,
    /// Code and tables at their natural width, panned instead of wrapped.
    pub overflow: bool,
    /// The terminal's colors, updated when its theme changes.
    pub theme: Theme,
    /// The Markdown source instead of the rendered document (`s`).
    pub source: bool,
}

impl Params {
    /// How a document is first laid out: rendered, wrapped, at zoom 1.
    pub fn new(size: Size, theme: Theme) -> Self {
        Self {
            size,
            zoom: 1.0,
            overflow: false,
            theme,
            source: false,
        }
    }
}

/// What the pager shows and how it starts.
pub struct Options<'a> {
    pub title: &'a str,
    /// The file shown, for following its changes; `None` for stdin.
    pub file: Option<&'a Path>,
    /// Follow changes from the start (`-w`).
    pub follow: bool,
    /// The colors probed at start.
    pub theme: Theme,
    /// Modification time of `file` before it was read for `doc`.
    pub modified: Option<SystemTime>,
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    Continue,
    Quit,
    /// Re-render the current view (zoom changed).
    Relayout,
    /// Re-render every view (wrapping of wide blocks changed).
    Reflow,
    /// Put this text on the clipboard.
    Copy(String),
    /// Open full screen this diagram of the current view (an index into
    /// its `diagrams`).
    Open(usize),
    /// Switch the full-screen diagram to the next (`true`) or previous one
    /// in the document.
    Switch(bool),
    /// Go back from a full-screen diagram or an opened file.
    Close,
    /// Go back to the view at this depth, dropping the ones above (`B`).
    Return(usize),
    /// Open a link target: `#anchor`, a Markdown file, or anything else
    /// through the system.
    Follow(String),
    /// Open the file in the user's editor (`v`).
    Edit,
}

/// Runs the pager until the user quits. `render` lays out the document, a
/// linked file or a single diagram. `pending` holds keys already read from
/// the tty (during the capability probe), handled first.
pub fn run(
    options: &Options<'_>,
    doc: Document,
    pending: &[u8],
    mut render: impl FnMut(Layout<'_>, Params) -> Document,
) -> io::Result<()> {
    let mut tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
    let raw = RawMode::keys(tty.as_raw_fd())?;
    let mut pager = Pager::new(options.title, term::size(), doc);
    pager.file = options.file.map(Path::to_path_buf);
    pager.follow = options.follow && pager.file.is_some();
    pager.theme = options.theme;
    pager.views[0].modified = options.modified;
    pager.enter()?;

    let mut keys = keys::parse_keys(pending);
    // The start of a key sequence the last read cut in two.
    let mut carry = Vec::new();
    // Frames are drawn only after input or a resize, not on every wake-up.
    let mut dirty = true;
    loop {
        // Keys typed while the colors were asked for again, handled next.
        let mut later = Vec::new();
        for key in keys {
            dirty = true;
            if key == keys::Key::ThemeChanged {
                later.extend(pager.retheme(&mut tty, &mut render)?);
            } else {
                match pager.apply(key, &mut render)? {
                    Action::Quit => return Ok(()),
                    Action::Edit => pager.edit(&raw, &mut render)?,
                    _ => {}
                }
            }
        }
        if !later.is_empty() {
            keys = later;
            continue;
        }
        let updated = pager.reload_changed(&mut render)?;
        if dirty || updated.is_some() {
            pager.redraw()?;
            dirty = false;
        }
        // After the redraw, whose image uploads would report idle over it.
        if let Some(name) = updated {
            progress::report(Status::Done(&format!("{name} changed")));
        }
        keys = match read_keys(&mut tty, &mut carry)? {
            Some(keys) => keys,
            None => {
                let size = term::size();
                if (size.cols, size.rows) != (pager.size.cols, pager.size.rows) {
                    pager.size = size;
                    for depth in 0..pager.views.len() {
                        pager.relayout(depth, &mut render)?;
                    }
                    pager.refresh_hits();
                    dirty = true;
                }
                Vec::new()
            }
        };
    }
}

struct Pager<'a> {
    title: &'a str,
    size: Size,
    /// Never empty: the document, then files opened from links and a
    /// full-screen diagram on top of it.
    views: Vec<View>,
    query: Option<String>,
    /// Search input being typed, when the `/` prompt is open.
    prompt: Option<String>,
    message: Option<String>,
    overlay: Option<Overlay>,
    /// `m` or `'` typed, waiting for the mark's letter.
    pending: Option<char>,
    /// Lay code and tables out unwrapped, for panning (`w`).
    overflow: bool,
    /// Reload views whose file changed (`-w`, `F`).
    follow: bool,
    /// The document's file; `None` when it came from stdin.
    file: Option<PathBuf>,
    /// The terminal's colors, which views are laid out in.
    theme: Theme,
    /// Set once the alternate screen is entered; restored on drop.
    active: bool,
    /// The tab title last set (OSC 2); `None` after entering the screen.
    tab_title: Option<String>,
    /// A failed download was reported to the terminal; the next key clears it.
    failed: bool,
}

impl<'a> Pager<'a> {
    fn new(title: &'a str, size: Size, doc: Document) -> Self {
        Self {
            title,
            size,
            views: vec![View::new(doc, Kind::Document)],
            query: None,
            prompt: None,
            message: None,
            overlay: None,
            pending: None,
            overflow: false,
            follow: false,
            file: None,
            theme: Theme::default(),
            active: false,
            tab_title: None,
            failed: false,
        }
    }

    fn view(&self) -> &View {
        &self.views[self.views.len() - 1]
    }

    fn view_mut(&mut self) -> &mut View {
        let last = self.views.len() - 1;
        &mut self.views[last]
    }

    fn view_rows(&self) -> usize {
        self.size.rows.saturating_sub(1).max(1)
    }

    fn enter(&mut self) -> io::Result<()> {
        self.active = true;
        alternate_screen(true);
        let mut out = ENTER.to_owned();
        out.push_str(&self.views[0].doc.preamble);
        write_out(&out)
    }

    /// Draws the screen, first uploading the images on it and on a screen
    /// above and below, so scrolling to them finds them ready.
    fn redraw(&mut self) -> io::Result<()> {
        let rows = self.view_rows();
        let view = self.view_mut();
        let near = view.top.saturating_sub(rows)..view.top.saturating_add(2 * rows);
        let mut frame = view.doc.take_uploads(near);
        let title = tab_title(&self.tab_name(self.views.len() - 1));
        if self.tab_title.as_ref() != Some(&title) {
            frame.push_str(&format!("\x1b]2;{title}\x1b\\"));
            self.tab_title = Some(title);
        }
        self.draw(&mut frame);
        write_out(&frame)
    }

    fn push(&mut self, view: View) -> io::Result<()> {
        write_out(&view.doc.preamble)?;
        self.views.push(view);
        Ok(())
    }

    fn pop(&mut self) -> io::Result<()> {
        if self.views.len() > 1
            && let Some(view) = self.views.pop()
        {
            write_out(&free_images(&view.doc))?;
        }
        Ok(())
    }

    /// Handles one key; returns `Action::Quit` when the pager should exit.
    fn apply(
        &mut self,
        key: keys::Key,
        render: &mut impl FnMut(Layout<'_>, Params) -> Document,
    ) -> io::Result<Action> {
        // The pager went on after the failure; once the user is back at the
        // keys, the terminal shouldn't keep it marked as stopped.
        if std::mem::take(&mut self.failed) {
            progress::report(Status::Idle);
        }
        let action = self.handle(key);
        match &action {
            Action::Continue | Action::Quit | Action::Edit => {}
            Action::Relayout => self.relayout(self.views.len() - 1, render)?,
            Action::Reflow => {
                for depth in 0..self.views.len() {
                    self.relayout(depth, render)?;
                }
            }
            Action::Copy(text) => write_out(&copy::osc52(text))?,
            Action::Open(index) => self.open_diagram(*index, render)?,
            Action::Switch(forward) => self.switch_diagram(*forward, render)?,
            Action::Close => self.pop()?,
            Action::Return(depth) => {
                while self.views.len() > depth + 1 {
                    self.pop()?;
                }
            }
            Action::Follow(url) => self.follow(url, render)?,
        }
        self.refresh_hits();
        Ok(action)
    }

    /// Opens diagram `index` of the current view full screen, scrolling
    /// the view to it first, so going back lands on the diagram last shown.
    fn open_diagram(
        &mut self,
        index: usize,
        render: &mut impl FnMut(Layout<'_>, Params) -> Document,
    ) -> io::Result<()> {
        let rows = self.view_rows();
        let view = self.view_mut();
        let Some((id, source)) = view.doc.diagrams.get(index).cloned() else {
            return Ok(());
        };
        let line = view
            .doc
            .lines
            .iter()
            .position(|l| l.image.is_some_and(|i| i.id == id));
        if let Some(line) = line.filter(|&l| l < view.top || l >= view.top + rows) {
            view.top = line.min(view.total().saturating_sub(rows));
        }
        let doc = render(Layout::Diagram(&source), self.params(1.0));
        let mut diagram = View::new(doc, Kind::Diagram(source));
        diagram.diagram = Some(index);
        self.push(diagram)
    }

    /// Replaces the full-screen diagram with its neighbour in the view
    /// below. Diagrams are rendered from their source when shown, so this
    /// needs nothing rasterized in the document.
    fn switch_diagram(
        &mut self,
        forward: bool,
        render: &mut impl FnMut(Layout<'_>, Params) -> Document,
    ) -> io::Result<()> {
        let depth = self.views.len();
        let (Some(current), Some(parent)) = (self.view().diagram, depth.checked_sub(2)) else {
            return Ok(());
        };
        let count = self.views[parent].doc.diagrams.len();
        let next = if forward {
            Some(current + 1).filter(|&n| n < count)
        } else {
            current.checked_sub(1)
        };
        let Some(next) = next else {
            let end = if forward { "last" } else { "first" };
            self.message = Some(format!("This is the {end} diagram"));
            return Ok(());
        };
        self.pop()?;
        self.open_diagram(next, render)
    }

    fn params(&self, zoom: f32) -> Params {
        Params {
            zoom,
            overflow: self.overflow,
            ..Params::new(self.size, self.theme)
        }
    }

    /// The file the view at `depth` shows, if any.
    fn path(&self, depth: usize) -> Option<&Path> {
        match &self.views[depth].kind {
            Kind::Document => self.file.as_deref(),
            Kind::File(path) => Some(path),
            Kind::Remote { .. } | Kind::Diagram(_) => None,
        }
    }

    /// Lays out again the views whose file changed, when following.
    /// Returns the name of the topmost one that did.
    fn reload_changed(
        &mut self,
        render: &mut impl FnMut(Layout<'_>, Params) -> Document,
    ) -> io::Result<Option<String>> {
        if !self.follow {
            return Ok(None);
        }
        let mut changed = None;
        for depth in 0..self.views.len() {
            let time = self.path(depth).and_then(modified);
            if time.is_some() && time != self.views[depth].modified {
                self.relayout(depth, render)?;
                changed = Some(self.title_of(depth));
            }
        }
        if changed.is_some() {
            self.refresh_hits();
        }
        Ok(changed)
    }

    /// Scrolls `line` to the top, remembering where the jump started (`''`).
    fn jump(&mut self, line: usize) {
        let rows = self.view_rows();
        let view = self.view_mut();
        view.marks.insert('\'', view.top);
        view.top = line.min(view.total().saturating_sub(rows));
    }

    fn follow(
        &mut self,
        url: &str,
        render: &mut impl FnMut(Layout<'_>, Params) -> Document,
    ) -> io::Result<()> {
        if let Some(anchor) = url.strip_prefix('#') {
            self.jump_to(anchor);
            return Ok(());
        }
        let (target, fragment) = match url.split_once('#') {
            Some((target, fragment)) => (target, Some(fragment)),
            None => (url, None),
        };
        let kind = if remote::is_remote(target) && links::is_markdown_url(target) {
            // Downloaded once: a relayout (a resize, a zoom) reuses the text.
            let url = web::raw_url(target);
            match web::fetch(&url) {
                Ok(markdown) => Kind::Remote { url, markdown },
                Err(e) => {
                    let message = format!("Can't download {e}");
                    progress::report(Status::Failed(&message));
                    self.failed = true;
                    self.message = Some(message);
                    return Ok(());
                }
            }
        } else if links::is_file_url(target) {
            let Some(path) = links::file_path(target) else {
                self.message = Some(format!("Not opened: {target} (not an absolute path)"));
                return Ok(());
            };
            if !links::is_markdown(&path) {
                self.message = Some(links::open_file(&path));
                return Ok(());
            }
            if !path.is_file() {
                self.message = Some(format!("No such file: {}", path.display()));
                return Ok(());
            }
            Kind::File(path)
        } else {
            self.message = Some(links::open_url(url));
            return Ok(());
        };
        let time = match &kind {
            Kind::File(path) => modified(path),
            _ => None,
        };
        let doc = render(kind.layout(), self.params(1.0));
        let mut view = View::new(doc, kind);
        view.modified = time;
        self.push(view)?;
        if let Some(anchor) = fragment {
            self.jump_to(anchor);
        }
        Ok(())
    }

    /// Scrolls the heading with this anchor to the top.
    fn jump_to(&mut self, anchor: &str) {
        match self.view().anchor_line(anchor) {
            Some(line) => self.jump(line),
            None => self.message = Some(format!("No heading #{anchor}")),
        }
    }

    /// Re-renders the view at `depth`, keeping the place by content.
    fn relayout(
        &mut self,
        depth: usize,
        render: &mut impl FnMut(Layout<'_>, Params) -> Document,
    ) -> io::Result<()> {
        let rows = self.view_rows();
        let params = Params {
            source: self.views[depth].source,
            ..self.params(self.views[depth].zoom)
        };
        // Before the file is read, so a save during the layout is seen.
        let time = self.path(depth).and_then(modified);
        let old = &self.views[depth];
        let doc = render(old.kind.layout(), params);
        let mut out = free_images(&old.doc);
        out.push_str(&doc.preamble);
        write_out(&out)?;

        let mut view = View::new(doc, old.kind.clone());
        view.zoom = old.zoom;
        view.source = old.source;
        view.diagram = old.diagram;
        view.top = view
            .follow_line(old, old.top)
            .min(view.total().saturating_sub(rows));
        view.pan = old.pan.min(view.doc.max_pan());
        view.marks = old
            .marks
            .iter()
            .map(|(&c, &line)| (c, view.follow_line(old, line)))
            .collect();
        view.current_hit = old.current_hit.map(|line| view.follow_line(old, line));
        view.modified = time;
        self.views[depth] = view;
        Ok(())
    }
}

impl Drop for Pager<'_> {
    /// Restores the terminal and frees uploaded images, even on errors.
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        let mut out = String::new();
        for view in &self.views {
            out.push_str(&free_images(&view.doc));
        }
        out.push_str(LEAVE);
        let _ = write_out(&out);
        alternate_screen(false);
    }
}

/// Tells the panic hook and the signal handler whether the pager's screen
/// is up; call it before `ENTER` and after `LEAVE` are written.
fn alternate_screen(up: bool) {
    panics::set_alternate_screen(up);
    signals::set_screen(up.then_some(LEAVE));
}

fn write_out(s: &str) -> io::Result<()> {
    let mut out = io::stdout().lock();
    out.write_all(s.as_bytes())?;
    out.flush()
}

fn free_images(doc: &Document) -> String {
    let mut out = String::new();
    for &id in &doc.image_ids {
        kitty::write_delete(&mut out, id);
    }
    out
}

/// `name` fit for OSC 2: a file name may hold control characters, which
/// would end the sequence early.
fn tab_title(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_control())
        .take(MAX_TITLE_CHARS)
        .collect()
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}
