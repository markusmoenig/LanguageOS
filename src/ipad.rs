// SPDX-License-Identifier: MPL-2.0
//! Main-thread C interface to the iPad host. The view owns its layer until los_destroy.
use crate::{Action, Canvas, Desk, Display, PageCopy, Session, WritingKey, repository};
use anyhow::{Context, Result};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    fs,
    path::PathBuf,
};

unsafe extern "C" {
    fn ipad_open_url(url: *const c_char);
    fn ipad_font(name: *const c_char, out: *mut c_char, capacity: usize) -> bool;
    fn ipad_copy(text: *const c_char);
}

pub(crate) fn open_url(url: &str) -> bool {
    let Ok(s) = CString::new(url) else {
        return false;
    };
    unsafe { ipad_open_url(s.as_ptr()) }
    true
}
pub(crate) fn font_path(name: &str) -> Option<PathBuf> {
    let mut path = [0; 4096];
    let name = CString::new(name).ok()?;
    unsafe { ipad_font(name.as_ptr(), path.as_mut_ptr(), path.len()) }
        .then(|| PathBuf::from(text(path.as_ptr())))
}
fn text(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

struct Pad {
    display: Display,
    canvas: Canvas,
    desk: Desk,
    path: Option<PathBuf>,
    clipboard: Option<PageCopy>,
    library_input: bool,
    dirty: bool,
}

impl Pad {
    fn create(layer: *mut c_void, size: [f32; 2]) -> Result<Self> {
        let root = repository::home().context("No Application Support folder")?;
        fs::create_dir_all(&root)?;
        let file = root.join("desks.json");
        let (path, session) = match fs::read(&file) {
            Ok(data) => {
                let session = Session::load(&data);
                (session.as_ref().map(|_| file), session)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Some(file), None),
            Err(e) => return Err(e.into()),
        };
        let instance = wgpu::Instance::default();
        // The controller drops the surface before UIKit releases its CAMetalLayer.
        let surface = unsafe {
            instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer))?
        };
        let display = Display::new(&instance, surface)?;
        let canvas = Canvas::new()?;
        let mut desk = Desk::new(size, session);
        if path.is_none() {
            desk.message("Could not open the saved Desk. Changes will not be saved.".into());
        }
        Ok(Self {
            display,
            canvas,
            desk,
            path,
            clipboard: None,
            library_input: false,
            dirty: true,
        })
    }
    fn save(&mut self) {
        let Some(path) = &self.path else { return };
        let tmp = path.with_extension("tmp");
        let save = || -> Result<()> {
            fs::write(&tmp, self.desk.session.save()?)?;
            fs::rename(&tmp, path)?;
            Ok(())
        };
        if let Err(e) = save() {
            self.desk.message(format!("Could not save the Desk. {e}"));
            self.dirty = true;
        }
    }
    fn copy(&mut self, reference: bool) {
        if let Some(data) = self.desk.copy_source(reference)
            && let Ok(t) = CString::new(data.plain.as_str())
        {
            unsafe { ipad_copy(t.as_ptr()) };
            self.clipboard = Some(data);
        } else {
            self.desk.message("Select a passage first.".into());
        }
    }
    fn press(&mut self) -> i32 {
        self.library_input = false;
        match self.desk.click() {
            Some(Action::LibraryKeyboard) => self.library_input = true,
            Some(Action::CopyReference) => self.copy(true),
            Some(Action::Copy) => self.copy(false),
            Some(Action::Paste) => return 1,
            Some(Action::File) => return 2,
            Some(Action::ImportRows) => return 3,
            Some(Action::AddPackage) => return 4,
            Some(Action::Export) => return 5,
            Some(Action::CheckUpdates) => self
                .desk
                .message("This iPad test build updates through Xcode.".into()),
            _ => {}
        }
        0
    }
}

// Each handle is owned by a single view and is only used on UIKit's main thread.
#[unsafe(no_mangle)]
extern "C" fn los_create(layer: *mut c_void, w: f32, h: f32) -> *mut Pad {
    match Pad::create(layer, [w, h]) {
        Ok(p) => Box::into_raw(Box::new(p)),
        Err(err) => {
            eprintln!("LanguageOS: {err:#}");
            std::ptr::null_mut()
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn los_destroy(p: *mut Pad) {
    if !p.is_null() {
        drop(unsafe { Box::from_raw(p) })
    }
}
#[unsafe(no_mangle)]
extern "C" fn los_save(p: &mut Pad) {
    p.desk.cancel_drag();
    p.save();
}
#[unsafe(no_mangle)]
extern "C" fn los_frame(p: &mut Pad, width: u32, height: u32, scale: f32) -> bool {
    let size = [width as f32 / scale, height as f32 / scale];
    if size != p.desk.size || p.canvas.size != [width, height] {
        p.desk.resize(size);
        p.dirty = true;
    }
    let completed = p.desk.download_ready() || p.desk.news_ready() || p.desk.poll_account();
    if p.dirty || completed {
        p.canvas.begin([width, height], scale);
        p.desk.draw(&mut p.canvas);
        if completed {
            p.save();
        }
        match p.display.present(&mut p.canvas) {
            Ok(ok) => p.dirty = !ok,
            Err(e) => {
                eprintln!("{e}");
                return false;
            }
        }
    }
    true
}
#[unsafe(no_mangle)]
extern "C" fn los_pointer(p: &mut Pad, phase: i32, x: f32, y: f32, dy: f32) -> i32 {
    p.dirty = true;
    if phase != 4 {
        p.desk.motion([x, y]);
    }
    match phase {
        0 => {
            return i32::from(matches!(
                p.desk.pointer_action(),
                Some(
                    Action::Move
                        | Action::Resize
                        | Action::MoveSlip(_)
                        | Action::ResizeSlip(_)
                        | Action::ResizeSlipTop(_)
                        | Action::ClipTable(_)
                )
            ));
        }
        1 => return p.press(),
        2 => {
            p.desk.release();
            p.save();
        }
        3 => return i32::from(p.desk.scroll_by(dy)),
        4 => p.desk.cancel_drag(),
        _ => {}
    }
    0
}
#[unsafe(no_mangle)]
extern "C" fn los_keyboard(p: &Pad) -> bool {
    p.library_input && p.desk.browsing()
        || p.desk.editor.is_some()
        || p.desk.writing()
        || matches!(p.desk.menu, Some(6 | 11))
}
#[unsafe(no_mangle)]
extern "C" fn los_input(p: &mut Pad, kind: i32, value: *const c_char) {
    p.dirty = true;
    let input = los_keyboard(p);
    let t = text(value);
    let d = &mut p.desk;
    match kind {
        1 => {
            p.library_input = false;
            d.escape();
        }
        2 => {
            if let Some(e) = &mut d.editor {
                e.preedit = t;
            } else if d.writing() {
                d.compose_page(t);
            }
        }
        3 if d.writing() => d.paste_page(&t, p.clipboard.as_ref()),
        3 if !input => p.desk.import(
            t.lines()
                .next()
                .unwrap_or("Clipboard")
                .chars()
                .take(40)
                .collect(),
            t,
        ),
        4 => p.copy(false),
        _ if matches!(d.menu, Some(6 | 11)) => {
            if t.is_empty() {
                d.language_search.pop();
            } else if t == "\n" {
                d.escape();
            } else {
                d.language_search.extend(t.chars().take(120));
            }
            d.menu_offset = 0.;
        }
        _ if d.editor.is_some() => {
            if t == "\n" {
                d.commit(false);
            } else if let Some(e) = &mut d.editor {
                e.preedit.clear();
                if t.is_empty() {
                    e.backspace()
                } else {
                    e.insert(&t)
                }
            }
        }
        _ if d.writing() => {
            if t.is_empty() {
                d.page_key(WritingKey::Backspace, false)
            } else {
                d.write_page(&t)
            }
        }
        _ if p.library_input && d.browsing() => {
            if t == "\n" {
                p.library_input = false;
            } else {
                d.filter_library(&t)
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
extern "C" fn los_file(p: &mut Pad, kind: i32, value: *const c_char) {
    let path = PathBuf::from(text(value));
    p.dirty = true;
    match kind {
        2 => match fs::read_to_string(&path) {
            Ok(text) => p.desk.import(
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                text,
            ),
            Err(e) => p.desk.message(format!("Could not read the file. {e}")),
        },
        3 => p.desk.import_rows(&path),
        4 => p.desk.add_package(path),
        5 => p.desk.export_book(&path),
        _ => {}
    }
    p.save();
}
