// SPDX-License-Identifier: MPL-2.0
#[cfg(not(los_sparkle))]
mod desktop_update;
#[cfg(los_sparkle)]
#[path = "mac_update.rs"]
mod desktop_update;
use anyhow::{Context, Result};

use languageos::{Action, Canvas, Desk, Display, Session, WritingKey};
use std::time::{Duration, Instant};
use std::{fs, path::PathBuf, sync::Arc};
use winit::event_loop::ControlFlow;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, ModifiersState, NamedKey},
    window::{CursorIcon, Window, WindowId},
};

#[derive(Default)]
struct Host {
    state: Option<State>,
    error: Option<anyhow::Error>,
}
struct State {
    window: Arc<Window>,
    display: Display,
    canvas: Canvas,
    desk: Desk,
    updates: desktop_update::Updater,
    path: Option<PathBuf>,
    mods: ModifiersState,
    clipboard: Option<arboard::Clipboard>,
    page_copy: Option<languageos::PageCopy>,
    scale: f32,
    hover: Option<Instant>,
}

fn logical(window: &Window) -> ([f32; 2], f32) {
    let size = window.inner_size();
    let scale = (window.scale_factor() as f32)
        .min(size.width as f32 / 860.)
        .min(size.height as f32 / 610.)
        .max(0.1);
    (
        [size.width as f32 / scale, size.height as f32 / scale],
        scale,
    )
}
fn restore() -> (Option<PathBuf>, Option<Session>) {
    let Some(dir) = languageos::repository::home() else {
        return (None, None);
    };
    let path = dir.join("desks.json");
    match fs::read(&path) {
        Ok(data) => {
            if let Some(session) = Session::load(&data) {
                return (Some(path), Some(session));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Some(path), None),
        Err(e) => eprintln!("{e}"),
    }
    eprintln!("Cannot restore {}. Leaving it untouched.", path.display());
    (None, None)
}
impl State {
    fn new(el: &ActiveEventLoop) -> Result<Self> {
        let window = Arc::new(
            el.create_window(
                Window::default_attributes()
                    .with_title(concat!("LanguageOS v", env!("CARGO_PKG_VERSION")))
                    .with_inner_size(LogicalSize::new(1280., 820.))
                    .with_min_inner_size(LogicalSize::new(860., 610.)),
            )?,
        );
        let (size, scale) = logical(&window);
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window.clone())?;
        let display = Display::new(&instance, surface)?;
        let (path, prev) = restore();
        let desk = Desk::new(size, prev);
        window.set_ime_allowed(desk.writing());
        Ok(Self {
            window,
            display,
            canvas: Canvas::new()?,
            desk,
            updates: desktop_update::Updater::new(),
            path,
            mods: ModifiersState::default(),
            clipboard: None,
            page_copy: None,
            scale,
            hover: None,
        })
    }
    fn save(&self) -> Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        fs::create_dir_all(path.parent().context("Desk data directory")?)?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, self.desk.session.save()?)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
    fn put_clipboard(&mut self, data: languageos::PageCopy) -> bool {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        if let Some(cb) = self.clipboard.as_mut()
            && cb.set_text(data.plain.clone()).is_ok()
        {
            self.page_copy = Some(data);
            true
        } else {
            false
        }
    }
    fn copy(&mut self, reference: bool) {
        if let Some(data) = self.desk.copy_source(reference) {
            self.put_clipboard(data);
        } else {
            self.desk.message("Select a passage first.".into());
        }
    }
    fn paste(&mut self) {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok()
        }
        if let Some(text) = self.clipboard.as_mut().and_then(|cb| cb.get_text().ok()) {
            if let Some(editor) = &mut self.desk.editor {
                editor.insert(&text)
            } else if self.desk.writing() {
                self.desk.paste_page(&text, self.page_copy.as_ref());
            } else {
                let label: String = text
                    .trim()
                    .lines()
                    .next()
                    .unwrap_or("Clipboard")
                    .chars()
                    .take(40)
                    .collect();
                self.desk.import(label, text)
            }
        } else if self.desk.editor.is_none() {
            self.desk.message("The clipboard has no text.".into())
        }
    }
    fn open(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Read a UTF-8 text")
            .pick_file()
        {
            match fs::read_to_string(&path) {
                Ok(text) => self.desk.import(
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    text,
                ),
                Err(e) => self.desk.message(format!("Could not read text. {e}")),
            }
        }
    }
    fn checkpoint(&mut self) {
        if let Err(e) = self.save() {
            self.desk.message(format!("Desk could not be saved. {e}"));
        }
    }
    fn key(&mut self, event: winit::event::KeyEvent) {
        let command = self.mods.super_key() || self.mods.control_key();
        let key = event.logical_key.as_ref();
        if key == Key::Named(NamedKey::Escape) {
            self.desk.escape();
            return;
        }
        if matches!(self.desk.menu, Some(6 | 11)) {
            match key {
                Key::Named(NamedKey::Backspace) => {
                    self.desk.language_search.pop();
                }
                _ if !command => {
                    if let Some(s) = event.text
                        && !s.chars().any(char::is_control)
                        && self.desk.language_search.len() < 120
                    {
                        self.desk.language_search.push_str(&s);
                    }
                }
                _ => {}
            }
            self.desk.menu_offset = 0.;
            return;
        }
        if self.desk.picker.is_some() {
            self.desk.escape();
        }
        if self.desk.browsing() {
            match key {
                Key::Named(NamedKey::ArrowLeft) if command || self.mods.alt_key() => {
                    self.desk.navigate(-1)
                }
                Key::Named(NamedKey::ArrowRight) if command || self.mods.alt_key() => {
                    self.desk.navigate(1)
                }
                Key::Character("r") if command => self.desk.refresh(),
                Key::Character("l") if command => {
                    self.desk.browse();
                    self.desk.library_home();
                }
                Key::Named(NamedKey::Enter) => self.desk.read_library(self.mods.shift_key()),
                Key::Named(NamedKey::Backspace) => self.desk.filter_library(""),
                Key::Character("o") if command => {
                    self.open();
                }
                _ if !command => {
                    if let Some(s) = event.text
                        && !s.chars().any(char::is_control)
                    {
                        self.desk.filter_library(&s)
                    }
                }
                _ => {}
            }
            return;
        }
        if command && key == Key::Character("v") {
            self.paste();
            return;
        }
        if self.desk.writing() {
            use WritingKey::*;
            let shift = self.mods.shift_key();
            let nav = match key {
                Key::Named(NamedKey::ArrowLeft) if command => Home,
                Key::Named(NamedKey::ArrowRight) if command => End,
                Key::Named(NamedKey::ArrowDown) if command => Finish,
                Key::Named(NamedKey::ArrowUp) if command => Start,
                Key::Named(NamedKey::ArrowLeft) => Left,
                Key::Named(NamedKey::ArrowRight) => Right,
                Key::Named(NamedKey::ArrowUp) => Up,
                Key::Named(NamedKey::ArrowDown) => Down,
                Key::Named(NamedKey::Home) if command => Start,
                Key::Named(NamedKey::End) if command => Finish,
                Key::Named(NamedKey::Home) => Home,
                Key::Named(NamedKey::End) => End,
                Key::Named(NamedKey::Backspace) => Backspace,
                Key::Named(NamedKey::Delete) => Delete,
                Key::Character("a") if command => SelectAll,
                Key::Character("z" | "Z") if command && shift => Redo,
                Key::Character("z") if command => Undo,
                Key::Character("y") if command => Redo,
                Key::Character("c" | "x") if command => {
                    if let Some(data) = self.desk.copy_page()
                        && self.put_clipboard(data)
                        && key == Key::Character("x")
                    {
                        self.desk.write_page("");
                    }
                    return;
                }
                Key::Character("l") if command => return self.desk.browse(),
                Key::Character("o") if command => return self.open(),
                Key::Character("f") if command => return self.desk.find_in_notebook(),
                Key::Named(NamedKey::Enter) => return self.desk.write_page("\n"),
                Key::Named(NamedKey::Tab) => return self.desk.write_page("    "),
                _ => {
                    if !command
                        && let Some(s) = event.text
                        && !s.chars().any(char::is_control)
                    {
                        self.desk.write_page(&s);
                    }
                    return;
                }
            };
            self.desk.page_key(nav, shift);
            return;
        }
        if self.desk.form.is_some() && key == Key::Named(NamedKey::Tab) {
            self.desk.next_field(self.mods.shift_key());
            return;
        }
        if let Some(editor) = &mut self.desk.editor {
            if !editor.preedit.is_empty() {
                return;
            }
            match key {
                Key::Character("a") if command => {
                    editor.selected_all = true;
                    editor.cursor = editor.text.len();
                }
                Key::Character("c") if command && editor.selected_all => {
                    if self.clipboard.is_none() {
                        self.clipboard = arboard::Clipboard::new().ok();
                    }
                    if let Some(cb) = self.clipboard.as_mut() {
                        self.page_copy = None;
                        let _ = cb.set_text(editor.text.clone());
                    }
                }
                Key::Named(NamedKey::Enter) => self.desk.commit(false),
                Key::Named(NamedKey::Backspace) => editor.backspace(),
                Key::Named(NamedKey::Delete) => editor.delete(),
                Key::Named(NamedKey::ArrowLeft) if command => {
                    editor.selected_all = false;
                    editor.cursor = 0
                }
                Key::Named(NamedKey::ArrowRight) if command => {
                    editor.selected_all = false;
                    editor.cursor = editor.text.len()
                }
                Key::Named(NamedKey::ArrowLeft) => editor.left(),
                Key::Named(NamedKey::ArrowRight) => editor.right(),
                Key::Named(NamedKey::Home) => {
                    editor.selected_all = false;
                    editor.cursor = 0
                }
                Key::Named(NamedKey::End) => {
                    editor.selected_all = false;
                    editor.cursor = editor.text.len()
                }
                _ if !command => {
                    if let Some(s) = event.text
                        && !s.chars().any(char::is_control)
                    {
                        editor.insert(&s)
                    }
                }
                _ => {}
            }
        } else {
            match key {
                Key::Named(NamedKey::ArrowRight) => self.desk.step(1),
                Key::Named(NamedKey::ArrowLeft) => self.desk.step(-1),
                Key::Character("c") if command => self.copy(false),
                Key::Character("o") if command => self.open(),
                Key::Character("l") if command => self.desk.browse(),
                Key::Named(NamedKey::PageDown) => self.desk.turn_chapter(1),
                Key::Named(NamedKey::PageUp) => self.desk.turn_chapter(-1),
                Key::Character("n" | "N") if command && self.mods.shift_key() => {
                    self.desk.quote_in_notebook()
                }
                Key::Character("n") if command => self.desk.annotate(),
                Key::Character("z") if command && !self.mods.shift_key() => {
                    self.desk.undo_section()
                }
                _ => {}
            }
        }
    }
    fn event(&mut self, el: &ActiveEventLoop, event: WindowEvent) -> Result<()> {
        if matches!(
            event,
            WindowEvent::MouseInput { .. }
                | WindowEvent::CursorLeft { .. }
                | WindowEvent::MouseWheel { .. }
                | WindowEvent::KeyboardInput { .. }
                | WindowEvent::Focused(false)
        ) {
            self.hover = None;
            self.desk.show_help = false;
        }
        match event {
            WindowEvent::CursorLeft { .. } => {
                self.desk.pointer = [-1.; 2];
            }
            WindowEvent::CloseRequested => {
                el.exit();
                return Ok(());
            }
            WindowEvent::RedrawRequested => {
                let size = self.window.inner_size();
                if size.width == 0 || size.height == 0 {
                    return Ok(());
                }
                let (logical, scale) = logical(&self.window);
                if self.desk.size != logical {
                    self.desk.resize(logical)
                }
                self.scale = scale;
                self.canvas.begin([size.width, size.height], scale);
                self.desk.draw(&mut self.canvas);
                self.window.pre_present_notify();
                if self.display.present(&mut self.canvas)? {
                    return Ok(());
                }
            }
            WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. }
            | WindowEvent::Occluded(false) => {}
            WindowEvent::CursorMoved { position, .. } => {
                let visible = std::mem::take(&mut self.desk.show_help);
                self.hover = Some(Instant::now() + Duration::from_millis(550));
                let changed = self.desk.motion([
                    position.x as f32 / self.scale,
                    position.y as f32 / self.scale,
                ]);
                let cursor = match self.desk.pointer_action() {
                    _ if self.desk.over_writing_surface() => CursorIcon::Copy,
                    _ if self.desk.moving_marker() || self.desk.dragging_table() => {
                        CursorIcon::Grabbing
                    }
                    Some(
                        Action::Search
                        | Action::TopicSearch
                        | Action::SearchCursor(_)
                        | Action::ReferenceWord(..)
                        | Action::SlipText(_)
                        | Action::PageText
                        | Action::SearchNotebook,
                    ) => CursorIcon::Text,
                    Some(Action::Resize | Action::ResizeSlip(_)) => CursorIcon::SeResize,
                    Some(Action::ResizeSlipTop(_)) => CursorIcon::NsResize,
                    Some(Action::MoveSlip(_) | Action::ClipTable(_)) => CursorIcon::Grab,
                    Some(Action::Move) if !self.desk.focus => CursorIcon::Grab,
                    Some(Action::Raise | Action::Move) | None => CursorIcon::Default,
                    _ => CursorIcon::Pointer,
                };
                self.window.set_cursor(cursor);
                if !changed && !visible {
                    return Ok(());
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if state == ElementState::Pressed {
                    match self.desk.click() {
                        Some(Action::CopyReference) => self.copy(true),
                        Some(Action::Copy) => self.copy(false),
                        Some(Action::AddPackage) => {
                            if let Some(folder) = rfd::FileDialog::new()
                                .set_title("Choose a book package")
                                .pick_folder()
                            {
                                self.desk.add_package(folder);
                            }
                        }
                        Some(Action::ImportRows) => {
                            if let Some(file) = rfd::FileDialog::new()
                                .set_title("Choose text or numbered TSV")
                                .pick_file()
                            {
                                self.desk.import_rows(&file);
                            }
                        }
                        Some(Action::Export) => {
                            if let Some(folder) = rfd::FileDialog::new()
                                .set_title("Save a package in this folder")
                                .pick_folder()
                            {
                                self.desk.export_book(&folder);
                            }
                        }
                        Some(Action::CheckUpdates) => {
                            self.updates.check(&mut self.desk, &self.window)
                        }
                        Some(Action::File) => self.open(),
                        Some(Action::Paste) => self.paste(),
                        _ => {}
                    }
                    self.window.set_ime_allowed(
                        matches!(self.desk.menu, Some(6 | 11))
                            || self.desk.editor.is_some()
                            || self.desk.writing(),
                    );
                } else {
                    if self.desk.moving_marker() || self.desk.dragging_table() {
                        self.window.set_cursor(CursorIcon::Default);
                    }
                    self.desk.release();
                    self.window.set_ime_allowed(
                        matches!(self.desk.menu, Some(6 | 11))
                            || self.desk.editor.is_some()
                            || self.desk.writing(),
                    );
                    self.checkpoint();
                }
            }
            WindowEvent::Focused(false) => {
                self.desk.cancel_drag();
                self.mods = ModifiersState::default()
            }
            WindowEvent::MouseWheel { delta, .. } => self.desk.scroll(match delta {
                MouseScrollDelta::LineDelta(_, y) => -y * 34.,
                MouseScrollDelta::PixelDelta(p) => -p.y as f32 / self.scale,
            }),
            WindowEvent::ModifiersChanged(mods) => {
                self.mods = mods.state();
                return Ok(());
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                if matches!(self.desk.menu, Some(6 | 11)) {
                    self.desk.language_search.push_str(&text);
                    self.desk.menu_offset = 0.;
                } else if let Some(e) = &mut self.desk.editor {
                    e.insert(&text)
                } else if self.desk.writing() {
                    self.desk.write_page(&text);
                    self.checkpoint();
                }
            }
            WindowEvent::Ime(Ime::Preedit(text, _)) => {
                if let Some(e) = &mut self.desk.editor {
                    e.preedit = text
                } else {
                    self.desk.compose_page(text);
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if event.logical_key.as_ref() == Key::Character("q") && self.mods.super_key() {
                    el.exit();
                    return Ok(());
                }
                let before = matches!(self.desk.menu, Some(6 | 11))
                    || self.desk.editor.is_some()
                    || self.desk.writing();
                self.key(event);
                if (matches!(self.desk.menu, Some(6 | 11))
                    || self.desk.editor.is_some()
                    || self.desk.writing())
                    != before
                {
                    self.window.set_ime_allowed(
                        matches!(self.desk.menu, Some(6 | 11))
                            || self.desk.editor.is_some()
                            || self.desk.writing(),
                    )
                }
                if self.desk.editor.is_none() {
                    self.checkpoint()
                }
            }
            _ => return Ok(()),
        }
        self.window.request_redraw();
        Ok(())
    }
}
impl ApplicationHandler for Host {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.state.is_none() {
            match State::new(el) {
                Ok(s) => {
                    s.window.request_redraw();
                    self.state = Some(s)
                }
                Err(e) => {
                    self.error = Some(e);
                    el.exit()
                }
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let Some(s) = &mut self.state
            && let Err(e) = s.event(el, event)
        {
            self.error = Some(e);
            el.exit()
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        let Some(s) = &mut self.state else { return };
        let now = Instant::now();
        let mut wake = s.updates.poll(&mut s.desk, &s.window);
        if s.desk.poll_account() {
            s.window.request_redraw();
        }
        if let Some(at) = s.desk.account_wait() {
            wake = Some(wake.map_or(at, |w| w.min(at)));
        }
        if s.desk.downloading() || s.desk.news_loading() {
            if s.desk.download_ready() || s.desk.news_ready() {
                s.window.request_redraw();
            }
            let at = now + Duration::from_millis(40);
            wake = Some(wake.map_or(at, |w| w.min(at)));
        }
        if let Some(at) = s.hover {
            if now < at {
                wake = Some(wake.map_or(at, |w| w.min(at)));
            } else {
                s.hover = None;
                s.desk.show_help = true;
                s.window.request_redraw();
            }
        }
        el.set_control_flow(wake.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(s) = &mut self.state {
            if let Err(e) = s.save() {
                eprintln!("Saving Desk: {e}");
                #[cfg(feature = "portable")]
                return;
            }
            #[cfg(feature = "portable")]
            if self.error.is_none()
                && let Err(e) = s.updates.finish()
            {
                rfd::MessageDialog::new()
                    .set_title("LanguageOS")
                    .set_description(format!("Could not install the update. {e}"))
                    .show();
            }
        }
    }
}
fn main() -> Result<()> {
    let mut host = Host::default();
    EventLoop::new()?.run_app(&mut host)?;
    if let Some(e) = host.error {
        return Err(e);
    }
    Ok(())
}
