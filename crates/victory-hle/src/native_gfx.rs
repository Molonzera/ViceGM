//! ViceGM's native graphics menu: the title's own graphics settings (shadows,
//! water, vegetation, texture distances and the rest), set from the mod menu
//! while the game runs.
//!
//! The way in is LARP 1.3.0's (`apps/larp/src/hooks.rs`, `larp-hle`
//! `settings.rs`), on the same build of the title: the title keeps all its
//! settings in one block of 0x6F8 bytes ([`table::BLOCK_SIZE`]), made current
//! only by `frame_settings_mgr_apply(manager, block, flag)`.
//!
//! - At that function's entry our values go into the block it is about to
//!   apply, so they hold through the title's own applies (boot, its menus).
//! - At the entry of `frame_settings_mgr_needs_update(manager)`, asked once a
//!   frame, a change made in the menu goes to the manager's own `set` in a
//!   copy of its current block: the title then commits it the way it commits
//!   a change of its own pause menu (at once, or by its frame reset for the
//!   fields it keeps apart).
//!
//! The menu writes lines `@gfx.<key>=<value>` into the file
//! `VICTORY_SKIP_FILE` names; `<value>` is one of the option's choices (its
//! text, or its number), and `default` (or no line) leaves the title's own
//! value. The file is read at install and looked at again every half second.
//!
//! When the title first applies its settings, the options, their choices and
//! the title's own values are written to `vicegm_gfx.txt` beside that file,
//! for the menu to build its pages from.
//!
//! `VICTORY_NATIVE_GFX=0` leaves all of this out.

#[allow(dead_code)]
mod table;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use victory_loader::callhook::{self, Regs};

use table::{BLOCK_SIZE, Kind, Page, SETTINGS, Setting, Target, When, size, size_of};

/// `frame_settings_mgr_apply` (title+0x1D70C40): push r15, r14, r13, r12,
/// rsi, rdi, rbp, rbx.
const APPLY_RVA: usize = 0x1D7_0C40;
const APPLY_PROLOGUE: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53];
/// `frame_settings_mgr_needs_update` (title+0x4F6C90): mov edx, [rcx+840h];
/// mov al, 1.
const ASK_RVA: usize = 0x4F_6C90;
const ASK_PROLOGUE: [u8; 8] = [0x8B, 0x91, 0x40, 0x08, 0x00, 0x00, 0xB0, 0x01];
/// Offsets in the settings manager: its current block, the pending block's
/// flag, the restart-pending flag, and its vtable slot of `set(manager,
/// block) -> bool`.
const CURRENT_AT: usize = 0x848;
const PENDING_FLAG_AT: usize = 0x2488;
const RESTART_FLAG_AT: usize = 0x248B;
const SET_SLOT: usize = 0x40;

/// One option of the block.
struct Opt {
    def: &'static Setting,
    /// The value the menu asks for (`None`: the title's own).
    want: Option<f64>,
    /// The value given to the title last (`None`: the title's own).
    running: Option<f64>,
    /// The title's own value, read at its first apply.
    title: Option<f64>,
}

struct State {
    opts: Vec<Opt>,
    applied: bool,
    /// Where `vicegm_gfx.txt` goes.
    catalog: Option<PathBuf>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// A change waits for the next frame's ask.
static QUEUED: AtomicBool = AtomicBool::new(false);

fn state() -> std::sync::MutexGuard<'static, Option<State>> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Places the two hooks in the title image at `base` and starts reading the
/// menu's file.
///
/// # Safety
/// The title image is mapped at `base` and no title thread runs yet.
pub unsafe fn install(base: usize) {
    if std::env::var("VICTORY_NATIVE_GFX").is_ok_and(|v| v.trim() == "0") {
        tracing::info!("native graphics: off (VICTORY_NATIVE_GFX=0)");
        return;
    }
    let file = std::env::var_os("VICTORY_SKIP_FILE").filter(|v| !v.is_empty()).map(PathBuf::from);
    let opts = SETTINGS
        .iter()
        .filter(|s| s.target.in_block())
        .map(|def| Opt { def, want: None, running: None, title: None })
        .collect();
    let catalog = file.as_ref().map(|f| f.with_file_name("vicegm_gfx.txt"));
    *state() = Some(State { opts, applied: false, catalog });
    if let Some(f) = &file {
        read_live(&std::fs::read_to_string(f).unwrap_or_default());
    }
    // SAFETY: the caller's mapped image, no title code running; the
    // prologues are compared before anything is written.
    if let Err(e) = unsafe { callhook::hook_entry(base + APPLY_RVA, &APPLY_PROLOGUE, applying) } {
        tracing::warn!("native graphics: frame_settings_mgr_apply not hooked ({e:#}); the menu's graphics page does nothing");
        *state() = None;
        return;
    }
    // SAFETY: as above.
    match unsafe { callhook::hook_entry(base + ASK_RVA, &ASK_PROLOGUE, asking) } {
        Ok(()) => tracing::info!("native graphics: hooked (apply title+{APPLY_RVA:#x}, ask title+{ASK_RVA:#x})"),
        Err(e) => tracing::warn!(
            "native graphics: frame_settings_mgr_needs_update not hooked ({e:#}); changes take effect only at the title's next apply"
        ),
    }
    if let Some(f) = file {
        let watched = std::thread::Builder::new().name("vicegm-gfx".to_owned()).spawn(move || {
            let mut last = String::new();
            loop {
                std::thread::sleep(std::time::Duration::from_millis(500));
                let Ok(text) = std::fs::read_to_string(&f) else { continue };
                if text != last {
                    read_live(&text);
                    last = text;
                }
            }
        });
        if let Err(e) = watched {
            tracing::warn!("native graphics: the menu's file is not looked at again ({e})");
        }
    }
}

/// The value a line gives an option: a choice's text, a number, or `default`.
fn parse(def: &Setting, text: &str) -> Option<Option<f64>> {
    let text = text.trim();
    if text.eq_ignore_ascii_case("default") || text.is_empty() {
        return Some(None);
    }
    if let Some(c) = def.choices.iter().find(|c| c.text.eq_ignore_ascii_case(text)) {
        return Some(Some(c.value));
    }
    let v: f64 = text.parse().ok()?;
    v.is_finite().then_some(Some(v))
}

/// Takes the `@gfx.` lines of the menu's file.
fn read_live(text: &str) {
    let mut guard = state();
    let Some(s) = guard.as_mut() else { return };
    let mut given: Vec<(&str, &str)> = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix("@gfx.") else { continue };
        let Some((key, value)) = rest.split_once('=') else { continue };
        given.push((key.trim(), value));
    }
    let mut changed = Vec::new();
    for o in &mut s.opts {
        let want = match given.iter().rev().find(|(k, _)| *k == o.def.key) {
            None => None,
            Some((_, v)) => match parse(o.def, v) {
                Some(w) => w,
                None => {
                    tracing::warn!("native graphics: @gfx.{}={} is not one of its values; left as it was", o.def.key, v.trim());
                    o.want
                }
            },
        };
        if want != o.want {
            o.want = want;
            changed.push(format!("{}={}", o.def.key, want.map_or("default".to_owned(), |v| v.to_string())));
        }
    }
    if !changed.is_empty() {
        tracing::info!("native graphics: asked {}", changed.join(", "));
        if s.applied {
            QUEUED.store(true, Ordering::Release);
        }
    }
}

/// # Safety
/// `block + at` lies inside a settings block.
unsafe fn read(block: *const u8, at: usize, kind: Kind) -> f64 {
    // SAFETY: the caller's.
    unsafe {
        let p = block.add(at);
        match kind {
            Kind::Bool => f64::from(p.read()),
            Kind::U32 => f64::from(p.cast::<u32>().read_unaligned()),
            Kind::I32 => f64::from(p.cast::<i32>().read_unaligned()),
            Kind::F32 => f64::from(p.cast::<f32>().read_unaligned()),
        }
    }
}

/// # Safety
/// `block + at` lies inside a writable settings block.
unsafe fn write(block: *mut u8, at: usize, kind: Kind, v: f64) {
    // SAFETY: the caller's.
    unsafe {
        let p = block.add(at);
        match kind {
            Kind::Bool => p.write(u8::from(v != 0.0)),
            Kind::U32 => p.cast::<u32>().write_unaligned(v as u32),
            Kind::I32 => p.cast::<i32>().write_unaligned(v as i32),
            Kind::F32 => p.cast::<f32>().write_unaligned(v as f32),
        }
    }
}

/// # Safety
/// `block` is a settings block of [`BLOCK_SIZE`] bytes.
unsafe fn get(block: *const u8, target: Target) -> Option<f64> {
    // SAFETY: the caller's block; the table's offsets lie inside it.
    unsafe {
        match target {
            Target::Field { at, kind } => Some(read(block, at, kind)),
            Target::OutputSize { width_at, height_at } => {
                Some(size(read(block, width_at, Kind::U32) as u32, read(block, height_at, Kind::U32) as u32))
            }
            _ => None,
        }
    }
}

/// # Safety
/// `block` is a writable settings block of [`BLOCK_SIZE`] bytes.
unsafe fn put(block: *mut u8, target: Target, v: f64) {
    // SAFETY: the caller's block; the table's offsets lie inside it.
    unsafe {
        match target {
            Target::Field { at, kind } => write(block, at, kind, v),
            Target::OutputSize { width_at, height_at } => {
                let (w, h) = size_of(v);
                write(block, width_at, Kind::U32, f64::from(w));
                write(block, height_at, Kind::U32, f64::from(h));
                // Below 4K the title's legacy 4K UI layout (+0x638, its size
                // at +0x63C/+0x640) keeps the HUD and menus scaled (LARP).
                if (w, h) != (3840, 2160) {
                    write(block, 0x638, Kind::Bool, 1.0);
                    write(block, 0x63C, Kind::U32, 3840.0);
                    write(block, 0x640, Kind::U32, 2160.0);
                }
            }
            _ => {}
        }
    }
}

/// At the entry of `frame_settings_mgr_apply(manager, block, flag)`.
unsafe extern "C" fn applying(regs: *mut Regs) {
    // SAFETY: the thunk's saved registers; rdx is the block the title is
    // about to read whole on this thread.
    let block = unsafe { (*regs).rdx } as *mut u8;
    if block.is_null() {
        return;
    }
    let mut guard = state();
    let Some(s) = guard.as_mut() else { return };
    let first = !s.applied;
    s.applied = true;
    let mut ours = Vec::new();
    for o in &mut s.opts {
        // SAFETY: the title's block.
        let Some(was) = (unsafe { get(block, o.def.target) }) else { continue };
        if first || o.want.is_none() {
            o.title = Some(was);
        }
        if let Some(v) = o.want {
            // SAFETY: as above, writable.
            unsafe { put(block, o.def.target, v) };
            if first {
                ours.push(format!("{}={v} (title {was})", o.def.key));
            }
        }
        o.running = o.want;
    }
    if first {
        tracing::info!(
            "native graphics: the title's first settings apply: {}",
            if ours.is_empty() { "nothing of ours".to_owned() } else { ours.join(", ") }
        );
        if let Some(path) = &s.catalog
            && let Err(e) = std::fs::write(path, catalog(&s.opts))
        {
            tracing::warn!("native graphics: {} not written ({e})", path.display());
        }
    }
}

/// At the entry of `frame_settings_mgr_needs_update(manager)`, once a frame.
unsafe extern "C" fn asking(regs: *mut Regs) {
    if !QUEUED.load(Ordering::Acquire) {
        return;
    }
    // SAFETY: the thunk's saved registers; rcx is the title's settings manager.
    let manager = unsafe { (*regs).rcx } as usize;
    if manager == 0 {
        return;
    }
    // SAFETY: the manager's flag bytes (offsets of this build).
    let busy = unsafe {
        ((manager + PENDING_FLAG_AT) as *const u8).read() != 0 || ((manager + RESTART_FLAG_AT) as *const u8).read() != 0
    };
    if busy {
        return;
    }
    let mut copy = vec![0u128; BLOCK_SIZE.div_ceil(16)];
    let block = copy.as_mut_ptr().cast::<u8>();
    // SAFETY: the manager's current block, BLOCK_SIZE bytes, written only on
    // this thread (by the apply).
    unsafe { std::ptr::copy_nonoverlapping((manager + CURRENT_AT) as *const u8, block, BLOCK_SIZE) };
    let mut given = Vec::new();
    {
        let mut guard = state();
        let Some(s) = guard.as_mut() else { return };
        for o in &mut s.opts {
            if o.want == o.running {
                continue;
            }
            o.running = o.want;
            if let Some(v) = o.want.or(o.title) {
                // SAFETY: our copy, BLOCK_SIZE bytes.
                unsafe { put(block, o.def.target, v) };
                given.push(format!("{}={v}", o.def.key));
            }
        }
        QUEUED.store(false, Ordering::Release);
    }
    if given.is_empty() {
        return;
    }
    // SAFETY: the manager's vtable and its set slot (this build); the set
    // copies the block into its pending one and does not keep ours.
    let changed = unsafe {
        let vtable = *(manager as *const usize);
        let set: extern "system" fn(usize, usize) -> u8 = std::mem::transmute(*((vtable + SET_SLOT) as *const usize));
        set(manager, block as usize)
    };
    tracing::info!(
        "native graphics: given to the title: {}{}",
        given.join(", "),
        if changed & 1 != 0 { "" } else { " (the title took no change)" }
    );
}

/// The menu tab of an option, as LARP's settings look groups them
/// (`larp-hle` `settings/look.rs` `untested_tab`): the tested options on
/// `display`, the untested ones by their key.
fn tab(d: &Setting) -> &'static str {
    let key = d.key;
    if d.page == Page::Picture {
        "display"
    } else if key.contains("shadow") || key.starts_with("rt_") {
        "shadows"
    } else if key.starts_with("water") || key.starts_with("volumetrics") {
        "water"
    } else if key.starts_with("tex_")
        || key.contains("lod")
        || key.contains("texture")
        || key.contains("mip")
        || key.contains("cull")
        || key.contains("decoration")
        || key == "object_detail_distance"
    {
        "textures"
    } else {
        "quality"
    }
}

/// The catalog with none of the title's values: what the menu ships with
/// (`rx580/modmenu/gfx_options.txt`).
pub fn menu_catalog() -> String {
    let opts: Vec<Opt> = SETTINGS
        .iter()
        .filter(|s| s.target.in_block())
        .map(|def| Opt { def, want: None, running: None, title: None })
        .collect();
    catalog(&opts)
}

/// The options for the menu, one a line, tab separated: key, menu tab
/// (display, quality, shadows, textures, water), page (picture = tested,
/// untested), when (now, reset or start), label, the title's value, the
/// value asked, then the choices as `text=value` joined by `|`; about last.
fn catalog(opts: &[Opt]) -> String {
    let mut out = String::from("# ViceGM native graphics options (written by victory.exe at the title's first settings apply)\n");
    for o in opts {
        let d = o.def;
        let page = match d.page {
            Page::Picture => "picture",
            Page::Untested => "untested",
        };
        let when = match d.when {
            When::Now => "now",
            When::Reset => "reset",
            When::Start(_) => "start",
        };
        let num = |v: Option<f64>| v.map_or(String::new(), |v| v.to_string());
        let choices: Vec<String> = d.choices.iter().map(|c| format!("{}={}", c.text, c.value)).collect();
        out.push_str(&format!(
            "{}\t{}\t{page}\t{when}\t{}\t{}\t{}\t{}\t{}\n",
            d.key,
            tab(d),
            d.label,
            num(o.title),
            num(o.want),
            choices.join("|"),
            d.about.replace(['\t', '\n'], " ")
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opt(key: &str) -> &'static Setting {
        SETTINGS.iter().find(|s| s.key == key).unwrap_or_else(|| panic!("{key}"))
    }

    #[test]
    fn values_by_text_number_or_default() {
        let fr = opt("frame_rate");
        assert_eq!(parse(fr, "40"), Some(Some(40.0)));
        assert_eq!(parse(fr, " default "), Some(None));
        assert_eq!(parse(fr, "fast"), None);
    }

    /// Writes the menu's copy of the catalog to the file `VICEGM_CATALOG_OUT`
    /// names (`cargo test -p victory-hle --lib write_menu_catalog -- --ignored`).
    #[test]
    #[ignore]
    fn write_menu_catalog() {
        let out = std::env::var("VICEGM_CATALOG_OUT").expect("VICEGM_CATALOG_OUT");
        std::fs::write(out, menu_catalog()).unwrap();
    }

    #[test]
    fn every_catalog_line_has_nine_fields() {
        for line in menu_catalog().lines().skip(1) {
            assert_eq!(line.split('\t').count(), 9, "{line}");
        }
    }

    #[test]
    fn block_fields_round_trip() {
        let mut b = vec![0u8; BLOCK_SIZE];
        for s in SETTINGS.iter().filter(|s| s.target.in_block()) {
            let v = s.choices.last().map_or(1.0, |c| c.value);
            // SAFETY: a local block of BLOCK_SIZE bytes.
            unsafe { put(b.as_mut_ptr(), s.target, v) };
            let got = unsafe { get(b.as_ptr(), s.target) }.unwrap();
            if let Target::Field { kind: Kind::Bool, .. } = s.target {
                assert_eq!(got != 0.0, v != 0.0, "{}", s.key);
            } else if let Target::Field { kind: Kind::F32, .. } = s.target {
                assert!((got - v).abs() < 1e-3, "{}", s.key);
            } else {
                assert_eq!(got, v.trunc(), "{}", s.key);
            }
        }
    }
}
