//! DYLAND - Dynamic Island untuk Windows (Rust)
//!
//! v0.3: radial menampilkan semua ikon fitur (dengan tooltip), klik ikon membuka
//! panel dengan deretan tab fitur, pengaturan utama, addons, kalender + tugas.
//! Semua digambar lewat kode. Tanpa WebView2, tanpa file gambar.

#![windows_subsystem = "windows"]

mod cal;
mod cfg;
mod geo;
mod sys;
mod paint;
mod theme;
mod ui;
mod web;

use cfg::{Cfg, Todo, N_FEAT};
use geo::*;
use std::cell::RefCell;
use std::mem;
use std::ptr::{null, null_mut};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tiny_skia::{Color, Path, PathBuilder, Pixmap, Rect, Transform};
use ui::*;
use winapi::shared::minwindef::{LPARAM, LRESULT, UINT, WPARAM};
use winapi::shared::windef::{HDC, HWND, POINT, SIZE};
use winapi::um::combaseapi::CoInitializeEx;
use winapi::um::libloaderapi::GetModuleHandleW;
use winapi::um::objbase::COINIT_APARTMENTTHREADED;
use winapi::um::wingdi::{
    CreateCompatibleDC, CreateDIBSection, GetDeviceCaps, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BLENDFUNCTION, DIB_RGB_COLORS, LOGPIXELSX,
};
use winapi::um::shellapi::{DragFinish, DragQueryFileW, HDROP};
use winapi::um::winuser::*;

// ---------------------------------------------------------------------------
// PENGATURAN
// ---------------------------------------------------------------------------
const LEAVE_DELAY: f32 = 0.18;
const PANEL_LEAVE: f32 = 0.5;
const VOLUME_STEP: f32 = 4.0;
const BRIGHT_STEP: f32 = 5.0;
const HUD_MS: u64 = 1300;
const PANEL_W: f32 = 340.0;
const ACCENT: [u8; 3] = [110, 185, 255];
const X0: f32 = CX - PANEL_W / 2.0;
const Y0: f32 = MARGIN + 52.0;

const CITIES: &[&str] = &[
    "Jakarta", "Bandung", "Surabaya", "Medan", "Semarang", "Makassar", "Palembang", "Tangerang", "Depok",
    "Bekasi", "Bogor", "Yogyakarta", "Malang", "Denpasar", "Batam", "Pekanbaru", "Padang", "Bandar Lampung",
    "Banjarmasin", "Pontianak", "Samarinda", "Balikpapan", "Manado", "Jayapura", "Ambon", "Kupang", "Mataram",
    "Palu", "Kendari", "Jambi", "Bengkulu", "Banda Aceh", "Serang", "Cirebon", "Surakarta", "Pangkal Pinang",
    "Tanjung Pinang", "Gorontalo", "Ternate", "Sorong", "Palangka Raya", "Tarakan", "Sukabumi", "Tasikmalaya",
    "Magelang", "Kediri", "Jember", "Purwokerto",
];

// ---------------------------------------------------------------------------
// FITUR
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq)]
enum Feat {
    Music,
    Sound,
    Mic,
    Shot,
    Awake,
    Lock,
    Power,
    Calendar,
    Clip,
    Shelf,
    Phone,
    Prayer,
    Traffic,
    Addons,
    Settings,
}

const FEATS: [Feat; N_FEAT] = [
    Feat::Music,
    Feat::Sound,
    Feat::Mic,
    Feat::Shot,
    Feat::Awake,
    Feat::Lock,
    Feat::Power,
    Feat::Calendar,
    Feat::Clip,
    Feat::Shelf,
    Feat::Phone,
    Feat::Prayer,
    Feat::Traffic,
    Feat::Addons,
    Feat::Settings,
];

impl Feat {
    fn idx(self) -> usize {
        self as usize
    }

    fn base_icon(self) -> Icon {
        match self {
            Feat::Music => Icon::Note,
            Feat::Sound => Icon::Speaker,
            Feat::Mic => Icon::Mic,
            Feat::Shot => Icon::Camera,
            Feat::Awake => Icon::Coffee,
            Feat::Lock => Icon::Lock,
            Feat::Power => Icon::Power,
            Feat::Calendar => Icon::Calendar,
            Feat::Clip => Icon::Clipboard,
            Feat::Shelf => Icon::Shelf,
            Feat::Phone => Icon::Phone,
            Feat::Prayer => Icon::Mosque,
            Feat::Traffic => Icon::Chart,
            Feat::Addons => Icon::Puzzle,
            Feat::Settings => Icon::Gear,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Feat::Music => "Musik",
            Feat::Sound => "Audio",
            Feat::Mic => "Mikrofon",
            Feat::Shot => "Screenshot",
            Feat::Awake => "Awake",
            Feat::Lock => "Kunci",
            Feat::Power => "Daya",
            Feat::Calendar => "Kalender",
            Feat::Clip => "Clipboard",
            Feat::Shelf => "Rak file",
            Feat::Phone => "Sambung HP",
            Feat::Prayer => "Jadwal shalat",
            Feat::Traffic => "Traffic",
            Feat::Addons => "Add-ons",
            Feat::Settings => "Pengaturan",
        }
    }

    fn tip(self) -> (&'static str, &'static str) {
        match self {
            Feat::Music => ("Musik", "Lagu sebelumnya, jeda, berikutnya"),
            Feat::Sound => ("Audio dan mikrofon", "Bisukan mic, volume, kecerahan, output"),
            Feat::Mic => ("Mikrofon", "Bisukan atau aktifkan mikrofon"),
            Feat::Shot => ("Screenshot dan pipet", "Layar penuh, area, pipet warna"),
            Feat::Awake => ("Awake", "Cegah layar dan komputer tidur"),
            Feat::Lock => ("Kunci", "Kunci komputer"),
            Feat::Power => ("Daya", "Tidur, restart, matikan"),
            Feat::Calendar => ("Kalender dan tugas", "Libur nasional, Jawa dan Hijriah, to-do"),
            Feat::Clip => ("Clipboard", "Riwayat salinan terakhir"),
            Feat::Shelf => ("Rak file", "Tarik file ke sini, buka atau bagikan ke HP"),
            Feat::Phone => ("Sambung HP", "Kirim file dan teks lewat Wi-Fi (QR dan PIN)"),
            Feat::Prayer => ("Jadwal shalat", "Waktu shalat, hitung mundur, pilih kota"),
            Feat::Traffic => ("Traffic monitor", "Kecepatan unduh dan unggah internet"),
            Feat::Addons => ("Add-ons", "Nyalakan atau matikan fitur tambahan"),
            Feat::Settings => ("Pengaturan", "Tema, tanggal, notifikasi, startup"),
        }
    }

    fn page_h(self) -> f32 {
        match self {
            Feat::Music => 160.0,
            Feat::Sound => 232.0,
            Feat::Shot => 160.0,
            Feat::Power => 150.0,
            Feat::Calendar => 350.0,
            Feat::Clip => 240.0,
            Feat::Shelf => 250.0,
            Feat::Phone => 244.0,
            Feat::Prayer => 250.0,
            Feat::Traffic => 190.0,
            Feat::Addons => 284.0,
            Feat::Settings => 236.0,
            _ => 160.0,
        }
    }

    fn has_panel(self) -> bool {
        !matches!(self, Feat::Mic | Feat::Awake | Feat::Lock)
    }

    fn is_main(self) -> bool {
        matches!(
            self,
            Feat::Sound | Feat::Shot | Feat::Calendar | Feat::Shelf | Feat::Phone | Feat::Addons | Feat::Settings
        )
    }
}

fn main_items() -> [Feat; 7] {
    [Feat::Sound, Feat::Shot, Feat::Calendar, Feat::Shelf, Feat::Phone, Feat::Addons, Feat::Settings]
}


// ---------------------------------------------------------------------------
// TOMBOL DI PANEL
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq)]
enum Act {
    None,
    Close,
    Feature(Feat),
    Prev,
    PlayPause,
    Next,
    SpkMute,
    OpenSound,
    SliderVol,
    SliderBri,
    Sleep,
    Restart,
    Shutdown,
    CalPrev,
    CalNext,
    Day(u32),
    TodoToggle(usize),
    TodoDel(usize),
    TodoAdd,
    ClipCopy(usize),
    ClipClear,
    ShelfOpen(usize),
    ShelfDel(usize),
    ShelfClear,
    PhoneToggle,
    PhoneNewPin,
    OpenInbox,
    CityBtn,
    City(usize),
    CityPrev,
    CityNext,
    CityBack,
    AddonToggle(Feat),
    SetFeat(Feat),
    SetJawa,
    SetHijri,
    SetNotify,
    SetStartup,
    Quit,
    TakeShot,
    AddonOpen(Feat),
    SetTheme(u8),
}

#[derive(Clone, Copy, PartialEq)]
enum WKind {
    Button,
    Slider,
    Todo,
    Plain,
    Card,
    Switch,
}

#[derive(Clone)]
struct Widget {
    r: (f32, f32, f32, f32),
    act: Act,
    label: String,
    icon: Icon,
    on: bool,
    enabled: bool,
    tab: bool,
    tip: (&'static str, &'static str),
    kind: WKind,
    val: f32,
}

fn wd(r: (f32, f32, f32, f32), act: Act, label: &str, icon: Icon) -> Widget {
    Widget {
        r,
        act,
        label: label.to_string(),
        icon,
        on: false,
        enabled: true,
        tab: false,
        tip: ("", ""),
        kind: WKind::Button,
        val: -1.0,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Volume,
    Brightness,
}

#[derive(Clone, Copy, PartialEq)]
enum Face {
    Normal,
    Low,
    Critical,
    Charging,
    Full,
    Hot,
}

#[derive(Clone, Copy)]
struct Anim {
    from: f32,
    to: f32,
    start: Instant,
    dur: f32,
    elastic: bool,
}

fn eval_anim(a: &Anim) -> (f32, bool) {
    let p = (a.start.elapsed().as_secs_f32() / a.dur).min(1.0);
    let e = if a.elastic { out_elastic(p) } else { bezier_ease(0.65, 0.0, 0.35, 1.0, p) };
    ((a.from + (a.to - a.from) * e).max(0.0), p >= 1.0)
}

struct ClipItem {
    text: String,
    at: Instant,
    otp: bool,
}

fn fmt_rate(b: f32) -> String {
    if b < 1024.0 {
        format!("{:.0} B/s", b)
    } else if b < 1024.0 * 1024.0 {
        format!("{:.0} KB/s", b / 1024.0)
    } else {
        format!("{:.1} MB/s", b / 1024.0 / 1024.0)
    }
}

fn fmt_size(b: u64) -> String {
    if b < 1024 {
        format!("{} B", b)
    } else if b < 1024 * 1024 {
        format!("{} KB", b / 1024)
    } else if b < 1024 * 1024 * 1024 {
        format!("{:.1} MB", (b as f64) / 1048576.0)
    } else {
        format!("{:.2} GB", (b as f64) / 1073741824.0)
    }
}

/// Bentuk mata Venom (mata kiri; ujung runcing di bagian dalam bawah).
fn eye_path() -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(6.5, 6.0);
    pb.cubic_to(1.0, 8.5, -6.5, 5.5, -7.0, -1.0);
    pb.cubic_to(-7.5, -6.5, -2.0, -9.0, 2.5, -6.5);
    pb.cubic_to(5.0, -4.5, 6.5, 0.5, 6.5, 6.0);
    pb.close();
    pb.finish()
}

// ---------------------------------------------------------------------------
// STATUS APLIKASI
// ---------------------------------------------------------------------------
struct App {
    hwnd: HWND,
    x0: i32,
    y0: i32,
    wpx: i32,
    hpx: i32,
    scale: f32,
    screen_dc: HDC,
    mem_dc: HDC,
    bits: *mut u8,
    pixmap: Pixmap,
    text: TextEngine,
    epoch: Instant,
    cfg: Cfg,

    t: f32,
    open: bool,
    anim: Option<Anim>,
    leave_at: Option<Instant>,
    body_pts: Vec<Pt>,
    hl: [f32; 16],
    hover_ring: Option<usize>,
    tip: Option<(String, String, f32, f32)>,
    wing_paths: Vec<Path>,
    hole_paths: Vec<Path>,
    hover_since: Option<Instant>,

    view: Option<Feat>,
    panel_open: bool,
    pv: f32,
    ph_cur: f32,
    panel_anim: Option<Anim>,
    panel_leave: Option<Instant>,
    hover_w: Option<usize>,
    confirm: Option<(Act, Instant)>,
    drag: Option<Act>,

    cal_year: i32,
    cal_month: u32,
    cal_sel: (i32, u32, u32),
    todos: Vec<Todo>,
    input: Option<String>,
    caret_phase: bool,
    city_page: Option<usize>,
    startup: bool,

    hud: Option<(Kind, Option<i32>, Instant)>,
    toast: Option<(String, Instant)>,
    bright: sys::Brightness,
    traffic: sys::Traffic,
    web_shared: web::WebShared,
    web: Option<web::WebServer>,
    phone_ip: Option<String>,
    qr: Option<(usize, Vec<bool>)>,
    shot_result: sys::ShotResult,
    vol_pct: Option<i32>,
    bri_pct: Option<i32>,
    awake: bool,
    mic_muted: Option<bool>,
    spk_muted: Option<bool>,
    caps: bool,
    clips: Vec<ClipItem>,

    prayer: sys::PrayerShared,
    prayer_try: Option<Instant>,
    notified: String,
    last_sec: u32,

    power: sys::PowerInfo,
    cpu: sys::CpuMeter,
    hot_count: u32,
    last_sys: Instant,

    face_dx: f32,
    face_dy: f32,
    blink_until: Option<Instant>,
    next_blink: Instant,
    rng: u32,
    crit_phase: bool,

    interval: u32,
    dirty: bool,
}

impl App {
    unsafe fn new(hwnd: HWND, x0: i32, y0: i32, wpx: i32, hpx: i32, scale: f32) -> App {
        let screen_dc = GetDC(null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);
        let mut bmi: BITMAPINFO = mem::zeroed();
        bmi.bmiHeader.biSize = mem::size_of::<winapi::um::wingdi::BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = wpx;
        bmi.bmiHeader.biHeight = -hpx;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = 0;
        let mut bits: *mut winapi::ctypes::c_void = null_mut();
        let bmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        SelectObject(mem_dc, bmp as *mut _);

        let lt = sys::now_local();
        let now = Instant::now();
        let wing_paths: Vec<Path> = wing_polys(WING_HW).iter().filter_map(|p| poly_path(p, true)).collect();
        let hole_paths: Vec<Path> = hole_polys(WING_HW).iter().filter_map(|p| poly_path(p, true)).collect();
        App {
            hwnd,
            x0,
            y0,
            wpx,
            hpx,
            scale,
            screen_dc,
            mem_dc,
            bits: bits as *mut u8,
            pixmap: Pixmap::new(wpx as u32, hpx as u32).unwrap(),
            text: TextEngine::new(),
            epoch: now,
            cfg: Cfg::load(),
            t: 0.0,
            open: false,
            anim: None,
            leave_at: None,
            body_pts: body_points(0.0),
            hl: [0.0; 16],
            hover_ring: None,
            wing_paths,
            hole_paths,
            hover_since: None,
            tip: None,
            view: None,
            panel_open: false,
            pv: 0.0,
            ph_cur: 160.0,
            panel_anim: None,
            panel_leave: None,
            hover_w: None,
            confirm: None,
            drag: None,
            cal_year: lt.year,
            cal_month: lt.month,
            cal_sel: (lt.year, lt.month, lt.day),
            todos: cfg::load_todos(),
            input: None,
            caret_phase: false,
            city_page: None,
            startup: sys::startup_enabled(),
            hud: None,
            toast: None,
            bright: sys::Brightness::new(),
            traffic: sys::Traffic::new(),
            web_shared: web::new_shared(),
            web: None,
            phone_ip: None,
            qr: None,
            shot_result: sys::new_shot_result(),
            vol_pct: None,
            bri_pct: None,
            awake: false,
            mic_muted: sys::mic_muted(),
            spk_muted: sys::spk_muted(),
            caps: sys::caps_on(),
            clips: Vec::new(),
            prayer: sys::new_prayer(),
            prayer_try: None,
            notified: String::new(),
            last_sec: 99,
            power: sys::power_info(),
            cpu: sys::CpuMeter::new(),
            hot_count: 0,
            last_sys: now,
            face_dx: 0.0,
            face_dy: 0.0,
            blink_until: None,
            next_blink: now + Duration::from_millis(2500),
            rng: 2463534242,
            crit_phase: false,
            interval: 30,
            dirty: true,
        }
    }

    // --- utilitas -------------------------------------------------------------
    fn cursor_phys(&self) -> (i32, i32) {
        let mut p = POINT { x: 0, y: 0 };
        unsafe {
            GetCursorPos(&mut p);
        }
        (p.x, p.y)
    }

    fn cursor_local(&self) -> (f32, f32) {
        let (px, py) = self.cursor_phys();
        ((px - self.x0) as f32 / self.scale, (py - self.y0) as f32 / self.scale)
    }

    fn rnd(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x % 10000) as f32 / 10000.0
    }

    fn set_interval(&mut self, ms: u32) {
        if ms != self.interval {
            self.interval = ms;
            unsafe {
                SetTimer(self.hwnd, 1, ms, None);
            }
        }
    }

    fn say(&mut self, s: &str, secs: f32) {
        self.toast = Some((s.to_string(), Instant::now() + Duration::from_millis((secs * 1000.0) as u64)));
        self.dirty = true;
    }

    fn txt(&mut self, s: &str, x: f32, base_y: f32, size: f32, c: [u8; 4]) {
        let sc = self.scale;
        self.text.draw(&mut self.pixmap, s, x * sc, base_y * sc, size * sc, c);
    }

    fn txt_w(&mut self, s: &str, size: f32) -> f32 {
        let sc = self.scale;
        self.text.width(s, size * sc) / sc
    }

    fn txt_c(&mut self, s: &str, cx: f32, base_y: f32, size: f32, c: [u8; 4]) {
        let w = self.txt_w(s, size);
        self.txt(s, cx - w / 2.0, base_y, size, c);
    }

    fn fit(&mut self, s: &str, size: f32, maxw: f32) -> String {
        if self.txt_w(s, size) <= maxw {
            return s.to_string();
        }
        let mut out = s.to_string();
        while !out.is_empty() {
            out.pop();
            let cand = format!("{}…", out);
            if self.txt_w(&cand, size) <= maxw {
                return cand;
            }
        }
        String::new()
    }

    // --- fitur di radial ------------------------------------------------------
    fn ring_items(&self) -> Vec<Feat> {
        main_items().to_vec()
    }

    fn feat_icon(&self, f: Feat) -> Icon {
        match f {
            Feat::Mic => {
                if self.mic_muted == Some(true) {
                    Icon::MicOff
                } else {
                    Icon::Mic
                }
            }
            Feat::Sound => {
                if self.spk_muted == Some(true) {
                    Icon::SpeakerOff
                } else {
                    Icon::Speaker
                }
            }
            _ => f.base_icon(),
        }
    }

    fn feat_active(&self, f: Feat) -> bool {
        match f {
            Feat::Mic => self.mic_muted == Some(true),
            Feat::Sound => self.spk_muted == Some(true),
            Feat::Awake => self.awake,
            _ => false,
        }
    }

    /// Posisi ikon radial: deretan melengkung saat hover, pindah ke kiri/kanan saat panel terbuka.
    fn node_pos(&self, i: usize) -> (f32, f32) {
        let c = self.pv.min(1.0);
        let k = (i as f32) - 3.0;
        let hx = CX + k * 54.0;
        let hy = 132.0 + 5.0 * (k.abs() / 3.0) * (k.abs() / 3.0);
        let (sx, sy) = if i < 3 {
            (CX - 215.0, 96.0 + (i as f32) * 44.0)
        } else {
            (CX + 215.0, 82.0 + ((i - 3) as f32) * 38.0)
        };
        (hx + (sx - hx) * c, hy + (sy - hy) * c)
    }

    fn ring_hit(&self, mx: f32, my: f32) -> Option<usize> {
        for i in 0..7 {
            let (x, y) = self.node_pos(i);
            if (mx - x) * (mx - x) + (my - y) * (my - y) <= 20.0 * 20.0 {
                return Some(i);
            }
        }
        None
    }


    // --- bentuk panel ---------------------------------------------------------
    fn panel_rect(&self) -> (f32, f32, f32, f32) {
        let p = self.pv.max(0.0);
        let w = 120.0 + (PANEL_W - 120.0) * p.min(1.25);
        let h = self.ph_cur * p.min(1.25);
        (CX - w / 2.0, Y0, w, h)
    }

    fn shape_bottom(&self) -> f32 {
        let mut b = MARGIN + CAP_H;
        if self.t > 0.02 {
            let wb = 14.0 + 176.0 * self.t.min(1.0);
            if wb > b {
                b = wb;
            }
        }
        if self.view.is_some() {
            let (_, y, _, h) = self.panel_rect();
            if y + h > b {
                b = y + h;
            }
        }
        b
    }

    // --- animasi busur/panel ----------------------------------------------------
    fn set_open(&mut self, want: bool) {
        if want == self.open {
            return;
        }
        self.open = want;
        self.anim = Some(Anim {
            from: self.t,
            to: if want { 1.0 } else { 0.0 },
            start: Instant::now(),
            dur: if want { 0.8 } else { 0.28 },
            elastic: want,
        });
    }

    fn open_page(&mut self, f: Feat) {
        self.cancel_input();
        self.city_page = None;
        self.hover_w = None;
        self.confirm = None;
        let was_open = self.panel_open;
        self.view = Some(f);
        self.panel_open = true;
        self.panel_leave = None;
        if !was_open {
            self.ph_cur = f.page_h();
            self.set_open(true);
            self.panel_anim = Some(Anim {
                from: self.pv,
                to: 1.0,
                start: Instant::now(),
                dur: 0.75,
                elastic: true,
            });
        }
        match f {
            Feat::Sound => {
                self.vol_pct = sys::get_volume();
                self.spk_muted = sys::spk_muted();
                self.bri_pct = self.bright.current();
            }
            Feat::Calendar => {
                let lt = sys::now_local();
                self.cal_year = lt.year;
                self.cal_month = lt.month;
                self.cal_sel = (lt.year, lt.month, lt.day);
            }
            Feat::Phone => {
                if self.web.is_some() {
                    self.phone_ip = web::local_ip();
                    self.update_qr();
                }
            }
            Feat::Settings => {
                self.startup = sys::startup_enabled();
            }
            _ => {}
        }
        self.dirty = true;
    }

    fn close_panel(&mut self) {
        if !self.panel_open {
            return;
        }
        self.cancel_input();
        self.panel_open = false;
        self.panel_anim = Some(Anim {
            from: self.pv,
            to: 0.0,
            start: Instant::now(),
            dur: 0.26,
            elastic: false,
        });
    }

    fn step_anims(&mut self) {
        if let Some(a) = self.anim {
            let (v, done) = eval_anim(&a);
            self.t = v;
            if done {
                self.t = a.to;
                self.anim = None;
            }
            self.body_pts = body_points(self.t);
            self.dirty = true;
        }
        if let Some(a) = self.panel_anim {
            let (v, done) = eval_anim(&a);
            self.pv = v;
            if done {
                self.pv = a.to;
                self.panel_anim = None;
                if a.to < 0.01 {
                    self.view = None;
                    self.hover_w = None;
                    self.confirm = None;
                    self.drag = None;
                }
            }
            self.dirty = true;
        }
    }

    fn smooth_height(&mut self) -> bool {
        if let Some(f) = self.view {
            let target = f.page_h();
            let d = target - self.ph_cur;
            if d.abs() > 0.5 {
                self.ph_cur += d * 0.35;
                self.dirty = true;
                return true;
            } else if d != 0.0 {
                self.ph_cur = target;
                self.dirty = true;
            }
        }
        false
    }

    // --- daftar tombol di panel ---------------------------------------------------
    fn todo_rows(&self) -> Vec<usize> {
        let (y, m, d) = self.cal_sel;
        let key = (y as u32) * 10000 + m * 100 + d;
        let mut v = Vec::new();
        for (i, t) in self.todos.iter().enumerate() {
            if t.date == key {
                v.push(i);
                if v.len() >= 3 {
                    break;
                }
            }
        }
        v
    }

    fn widgets(&self) -> Vec<Widget> {
        let mut v: Vec<Widget> = Vec::new();
        let page = match self.view {
            Some(p) => p,
            None => return v,
        };
        let mut close = wd((X0 + PANEL_W - 34.0, Y0 + 2.0, 30.0, 24.0), Act::Close, "", Icon::Close);
        close.tab = true;
        v.push(close);

        match page {
            Feat::Music => {
                let bw = 64.0;
                let gap = 12.0;
                let sx = CX - (3.0 * bw + 2.0 * gap) / 2.0;
                let y = Y0 + 52.0;
                v.push(wd((sx, y, bw, 54.0), Act::Prev, "", Icon::Prev));
                v.push(wd((sx + bw + gap, y, bw, 54.0), Act::PlayPause, "", Icon::PlayPause));
                v.push(wd((sx + 2.0 * (bw + gap), y, bw, 54.0), Act::Next, "", Icon::Next));
            }
            Feat::Sound => {
                let mic_muted = self.mic_muted == Some(true);
                let mut mb = wd(
                    (X0 + 14.0, Y0 + 46.0, 152.0, 46.0),
                    Act::Feature(Feat::Mic),
                    if mic_muted { "Mic: bisu" } else { "Mic: aktif" },
                    if mic_muted { Icon::MicOff } else { Icon::Mic },
                );
                mb.on = mic_muted;
                v.push(mb);
                let spk_muted = self.spk_muted == Some(true);
                let mut sb = wd(
                    (X0 + 174.0, Y0 + 46.0, 152.0, 46.0),
                    Act::SpkMute,
                    if spk_muted { "Audio bisu" } else { "Audio aktif" },
                    if spk_muted { Icon::SpeakerOff } else { Icon::Speaker },
                );
                sb.on = spk_muted;
                v.push(sb);
                let mut s1 = wd((X0 + 14.0, Y0 + 102.0, 312.0, 36.0), Act::SliderVol, "Volume", Icon::None);
                s1.kind = WKind::Slider;
                s1.val = match self.vol_pct {
                    Some(p) => (p as f32) / 100.0,
                    None => -1.0,
                };
                v.push(s1);
                let mut s2 = wd((X0 + 14.0, Y0 + 144.0, 312.0, 36.0), Act::SliderBri, "Kecerahan", Icon::None);
                s2.kind = WKind::Slider;
                s2.val = match self.bri_pct {
                    Some(p) => (p as f32) / 100.0,
                    None => -1.0,
                };
                v.push(s2);
                v.push(wd((X0 + 14.0, Y0 + 190.0, 312.0, 30.0), Act::OpenSound, "Pengaturan output suara", Icon::None));
            }
            Feat::Shot => {
                let y = Y0 + 46.0;
                v.push(wd((X0 + 14.0, y, 96.0, 64.0), Act::TakeShot, "Layar penuh", Icon::Camera));
                let mut area = wd((X0 + 122.0, y, 96.0, 64.0), Act::None, "Area", Icon::Camera);
                area.enabled = false;
                v.push(area);
                let mut pip = wd((X0 + 230.0, y, 96.0, 64.0), Act::None, "Pipet", Icon::Sun);
                pip.enabled = false;
                v.push(pip);
            }
            Feat::Power => {
                let bw = 100.0;
                let gap = 8.0;
                let sx = CX - (3.0 * bw + 2.0 * gap) / 2.0;
                let y = Y0 + 52.0;
                v.push(wd((sx, y, bw, 66.0), Act::Sleep, "Tidur", Icon::Moon));
                v.push(wd((sx + bw + gap, y, bw, 66.0), Act::Restart, "Restart", Icon::Restart));
                v.push(wd((sx + 2.0 * (bw + gap), y, bw, 66.0), Act::Shutdown, "Matikan", Icon::Power));
            }
            Feat::Calendar => {
                v.push(wd((CX - 158.0, Y0 + 44.0, 30.0, 24.0), Act::CalPrev, "", Icon::Left));
                v.push(wd((CX + 128.0, Y0 + 44.0, 30.0, 24.0), Act::CalNext, "", Icon::Right));
                let first = cal::weekday(cal::days_from_civil(self.cal_year, self.cal_month, 1));
                let first_idx = (first + 6) % 7;
                let dim = cal::days_in_month(self.cal_year, self.cal_month);
                for d in 1..=dim {
                    let idx = first_idx + (d as usize) - 1;
                    let row = idx / 7;
                    let col = idx % 7;
                    let cx = CX - 132.0 + (col as f32) * 44.0;
                    let by = Y0 + 96.0 + (row as f32) * 16.0;
                    let mut w = wd((cx - 20.0, by - 12.0, 40.0, 16.0), Act::Day(d), "", Icon::None);
                    w.kind = WKind::Plain;
                    v.push(w);
                }
                let rows = self.todo_rows();
                let mut y = Y0 + 252.0;
                for &i in rows.iter() {
                    let mut w = wd((X0 + 14.0, y, 276.0, 22.0), Act::TodoToggle(i), &self.todos[i].text, Icon::None);
                    w.kind = WKind::Todo;
                    w.on = self.todos[i].done;
                    v.push(w);
                    let mut x = wd((X0 + 294.0, y, 32.0, 22.0), Act::TodoDel(i), "", Icon::Close);
                    x.tab = true;
                    v.push(x);
                    y += 23.0;
                }
                if self.input.is_none() {
                    v.push(wd((X0 + 14.0, y, 312.0, 22.0), Act::TodoAdd, "+ Tambah tugas", Icon::None));
                }
            }
            Feat::Clip => {
                let n = self.clips.len().min(5);
                for i in 0..n {
                    let mut w = wd((X0 + 14.0, Y0 + 46.0 + (i as f32) * 31.0, 312.0, 27.0), Act::ClipCopy(i), "", Icon::None);
                    v.push(w);
                }
                v.push(wd((X0 + 14.0, Y0 + 204.0, 312.0, 26.0), Act::ClipClear, "Hapus riwayat", Icon::None));
            }
            Feat::Prayer => {
                if let Some(p) = self.city_page {
                    let from = p * 10;
                    for k in 0..10 {
                        let idx = from + k;
                        if idx >= CITIES.len() {
                            break;
                        }
                        let c = (k % 2) as f32;
                        let r = (k / 2) as f32;
                        let mut w = wd(
                            (CX - 158.0 + c * 162.0, Y0 + 46.0 + r * 30.0, 154.0, 26.0),
                            Act::City(idx),
                            CITIES[idx],
                            Icon::None,
                        );
                        w.on = CITIES[idx] == self.cfg.city.as_str();
                        v.push(w);
                    }
                    v.push(wd((CX - 158.0, Y0 + 206.0, 90.0, 26.0), Act::CityBack, "Kembali", Icon::None));
                    v.push(wd((CX + 60.0, Y0 + 206.0, 30.0, 26.0), Act::CityPrev, "", Icon::Left));
                    v.push(wd((CX + 128.0, Y0 + 206.0, 30.0, 26.0), Act::CityNext, "", Icon::Right));
                } else {
                    let label = format!("Kota: {}", self.cfg.city);
                    v.push(wd((CX + 8.0, Y0 + 44.0, 150.0, 24.0), Act::CityBtn, &label, Icon::None));
                }
            }
            Feat::Shelf => {
                let list = web::shelf_list(&self.web_shared);
                for (i, _f) in list.iter().enumerate().take(5) {
                    let y = Y0 + 46.0 + (i as f32) * 32.0;
                    let mut d = wd((X0 + 294.0, y, 32.0, 27.0), Act::ShelfDel(i), "", Icon::Close);
                    d.tab = true;
                    v.push(d);
                    let o = wd((X0 + 14.0, y, 276.0, 27.0), Act::ShelfOpen(i), "", Icon::None);
                    v.push(o);
                }
                if !list.is_empty() {
                    v.push(wd((X0 + 14.0, Y0 + 210.0, 312.0, 26.0), Act::ShelfClear, "Kosongkan rak", Icon::None));
                }
            }
            Feat::Phone => {
                if self.web.is_some() {
                    v.push(wd((X0 + 144.0, Y0 + 140.0, 86.0, 26.0), Act::PhoneNewPin, "Acak PIN", Icon::None));
                    v.push(wd((X0 + 240.0, Y0 + 140.0, 86.0, 26.0), Act::PhoneToggle, "Matikan", Icon::None));
                    v.push(wd((X0 + 14.0, Y0 + 208.0, 312.0, 26.0), Act::OpenInbox, "Buka folder file dari HP", Icon::None));
                } else {
                    v.push(wd((X0 + 14.0, Y0 + 52.0, 312.0, 38.0), Act::PhoneToggle, "Nyalakan Sambung HP", Icon::Phone));
                }
            }
            Feat::Traffic => {}
            Feat::Addons => {
                let cards: [Feat; 8] = [
                    Feat::Music,
                    Feat::Mic,
                    Feat::Awake,
                    Feat::Lock,
                    Feat::Power,
                    Feat::Clip,
                    Feat::Prayer,
                    Feat::Traffic,
                ];
                for (i, f) in cards.iter().enumerate() {
                    let c = (i % 2) as f32;
                    let r = (i / 2) as f32;
                    let x = X0 + 14.0 + c * 160.0;
                    let y = Y0 + 46.0 + r * 46.0;
                    let mut cd = wd((x, y, 152.0, 40.0), Act::AddonOpen(*f), f.name(), self.feat_icon(*f));
                    cd.kind = WKind::Card;
                    cd.on = self.cfg.on[f.idx()];
                    v.push(cd);
                    let mut sw = wd((x + 108.0, y + 8.0, 40.0, 24.0), Act::AddonToggle(*f), "", Icon::None);
                    sw.kind = WKind::Switch;
                    sw.on = self.cfg.on[f.idx()];
                    v.push(sw);
                }
                let mut tp = wd((X0 + 14.0, Y0 + 46.0 + 4.0 * 46.0, 152.0, 40.0), Act::None, "Teleprompter", Icon::Note);
                tp.kind = WKind::Card;
                tp.enabled = false;
                v.push(tp);
            }
            Feat::Settings => {
                for t in 0..2u8 {
                    let mut w = wd(
                        (X0 + 14.0 + (t as f32) * 158.0, Y0 + 60.0, 154.0, 26.0),
                        Act::SetTheme(t),
                        if t == 0 { "Pure Flat" } else { "Gelap ungu" },
                        Icon::None,
                    );
                    w.on = self.cfg.theme == t;
                    v.push(w);
                }
                let opts: [(Act, &str, bool); 4] = [
                    (Act::SetJawa, "Tanggal Jawa", self.cfg.show_jawa),
                    (Act::SetHijri, "Tanggal Hijriah", self.cfg.show_hijri),
                    (Act::SetNotify, "Notifikasi shalat", self.cfg.notify),
                    (Act::SetStartup, "Mulai bersama Windows", self.startup),
                ];
                for (i, (act, name, on)) in opts.iter().enumerate() {
                    let c = (i % 2) as f32;
                    let r = (i / 2) as f32;
                    let mut w = wd(
                        (X0 + 14.0 + c * 158.0, Y0 + 112.0 + r * 32.0, 154.0, 26.0),
                        *act,
                        name,
                        Icon::None,
                    );
                    w.on = *on;
                    v.push(w);
                }
                v.push(wd((X0 + 14.0, Y0 + 184.0, 312.0, 30.0), Act::Quit, "Keluar dari DYLAND", Icon::None));
            }
            _ => {}
        }
        v
    }

    fn widget_at(&self, mx: f32, my: f32) -> Option<usize> {
        let ws = self.widgets();
        for (i, w) in ws.iter().enumerate().rev() {
            let (x, y, wdt, ht) = w.r;
            if w.enabled && mx >= x && mx <= x + wdt && my >= y && my <= y + ht {
                return Some(i);
            }
        }
        None
    }

    // --- klik dan aksi ----------------------------------------------------------------
    fn on_click(&mut self) {
        let (mx, my) = self.cursor_local();
        if self.open && self.t > 0.85 {
            if let Some(i) = self.ring_hit(mx, my) {
                let items = main_items();
                if i < items.len() {
                    self.activate(items[i]);
                    return;
                }
            }
        }
        if self.view.is_some() && self.panel_open && self.pv > 0.85 {
            if let Some(i) = self.widget_at(mx, my) {
                let w = self.widgets()[i].clone();
                if w.kind == WKind::Slider {
                    self.drag = Some(w.act);
                    self.apply_slider(w.act, w.r, mx);
                    self.dirty = true;
                } else {
                    self.perform(w.act);
                }
            }
        }
    }

    fn apply_slider(&mut self, act: Act, r: (f32, f32, f32, f32), mx: f32) {
        let frac = ((mx - r.0) / r.2).clamp(0.0, 1.0);
        match act {
            Act::SliderVol => {
                self.vol_pct = sys::set_volume(frac * 100.0);
                if self.vol_pct.is_some() {
                    self.spk_muted = Some(false);
                }
            }
            Act::SliderBri => {
                self.bri_pct = self.bright.set_level(frac * 100.0);
            }
            _ => {}
        }
    }

    fn update_drag(&mut self, mx: f32) {
        let act = match self.drag {
            Some(a) => a,
            None => return,
        };
        if sys::left_button_down() {
            let ws = self.widgets();
            for w in ws.iter() {
                if w.act == act {
                    self.apply_slider(act, w.r, mx);
                    break;
                }
            }
            self.dirty = true;
        } else {
            self.drag = None;
        }
    }

    fn confirm_or(&mut self, act: Act, run: fn()) {
        let ok = match self.confirm {
            Some((a, t0)) => a == act && t0.elapsed().as_secs_f32() < 3.0,
            None => false,
        };
        if ok {
            self.confirm = None;
            run();
        } else {
            self.confirm = Some((act, Instant::now()));
        }
        self.dirty = true;
    }

    fn activate(&mut self, f: Feat) {
        match f {
            Feat::Mic => {
                self.mic_muted = sys::mic_toggle();
                match self.mic_muted {
                    Some(true) => self.say("Mikrofon dibisukan", 2.0),
                    Some(false) => self.say("Mikrofon aktif", 2.0),
                    None => self.say("Mikrofon tidak ditemukan (lihat log.txt)", 3.0),
                }
            }
            Feat::Awake => {
                self.awake = !self.awake;
                sys::set_awake(self.awake);
                if self.awake {
                    self.say("Awake aktif: layar tidak akan tidur", 3.0);
                } else {
                    self.say("Awake dimatikan", 2.0);
                }
            }
            Feat::Lock => sys::lock_pc(),
            _ => {
                if f.has_panel() {
                    self.open_page(f);
                }
            }
        }
        self.dirty = true;
    }

    fn do_screenshot(&mut self) {
        match sys::capture_screen(self.hwnd) {
            Some(shot) => {
                sys::save_shot_async(shot, self.shot_result.clone());
                self.say("Menyimpan screenshot…", 1.5);
            }
            None => self.say("Screenshot gagal (lihat log.txt)", 3.5),
        }
        self.dirty = true;
        self.refresh();
    }

    fn poll_shot(&mut self) {
        let res = match self.shot_result.lock() {
            Ok(mut g) => g.take(),
            Err(_) => None,
        };
        if let Some(r) = res {
            match r {
                Ok(_) => self.say("Screenshot tersimpan di Gambar\\Dyland", 3.5),
                Err(e) => {
                    let msg = format!("Screenshot gagal: {}", e);
                    self.say(&msg, 4.0);
                }
            }
        }
    }

    fn perform(&mut self, act: Act) {
        match act {
            Act::None => {}
            Act::Close => self.close_panel(),
            Act::Feature(f) => self.activate(f),
            Act::Prev => sys::media_key(0xB1),
            Act::PlayPause => sys::media_key(0xB3),
            Act::Next => sys::media_key(0xB0),
            Act::SpkMute => {
                self.spk_muted = sys::spk_toggle_mute();
                if self.spk_muted.is_none() {
                    self.say("Perangkat suara tidak ditemukan (lihat log.txt)", 3.0);
                }
            }
            Act::OpenSound => sys::open_sound_settings(),
            Act::SliderVol | Act::SliderBri => {}
            Act::Sleep => self.confirm_or(Act::Sleep, sys::sleep_pc),
            Act::Restart => self.confirm_or(Act::Restart, sys::restart_pc),
            Act::Shutdown => self.confirm_or(Act::Shutdown, sys::shutdown_pc),
            Act::CalPrev => {
                if self.cal_month == 1 {
                    self.cal_month = 12;
                    self.cal_year -= 1;
                } else {
                    self.cal_month -= 1;
                }
            }
            Act::CalNext => {
                if self.cal_month == 12 {
                    self.cal_month = 1;
                    self.cal_year += 1;
                } else {
                    self.cal_month += 1;
                }
            }
            Act::Day(d) => {
                self.cal_sel = (self.cal_year, self.cal_month, d);
                self.cancel_input();
            }
            Act::TodoToggle(i) => {
                if let Some(t) = self.todos.get_mut(i) {
                    t.done = !t.done;
                }
                cfg::save_todos(&self.todos);
            }
            Act::TodoDel(i) => {
                if i < self.todos.len() {
                    self.todos.remove(i);
                    cfg::save_todos(&self.todos);
                }
            }
            Act::TodoAdd => self.begin_input(),
            Act::ClipCopy(i) => {
                let t = self.clips.get(i).map(|c| c.text.clone());
                if let Some(t) = t {
                    sys::clipboard_set(&t);
                    self.say("Disalin", 1.5);
                }
            }
            Act::ClipClear => {
                self.clips.clear();
            }
            Act::ShelfOpen(i) => {
                let list = web::shelf_list(&self.web_shared);
                if let Some(f) = list.get(i) {
                    sys::shell_open(&f.path);
                }
            }
            Act::ShelfDel(i) => {
                web::remove_shelf(&self.web_shared, i);
            }
            Act::ShelfClear => {
                web::clear_shelf(&self.web_shared);
            }
            Act::PhoneToggle => {
                if self.web.is_some() {
                    self.stop_phone();
                } else {
                    self.start_phone();
                }
            }
            Act::PhoneNewPin => {
                web::new_pin(&self.web_shared);
                self.update_qr();
                self.say("PIN baru dibuat", 2.0);
            }
            Act::OpenInbox => {
                let d = web::recv_dir(&self.web_shared);
                let _ = std::fs::create_dir_all(&d);
                sys::shell_open(&d);
            }
            Act::TakeShot => self.do_screenshot(),
            Act::AddonOpen(f) => {
                if self.cfg.on[f.idx()] {
                    self.activate(f);
                } else {
                    self.say("Nyalakan dulu addon-nya", 2.0);
                }
            }
            Act::SetTheme(t) => {
                self.cfg.theme = t;
                self.cfg.save();
            }
            Act::CityBtn => {
                let p = CITIES.iter().position(|c| *c == self.cfg.city.as_str()).unwrap_or(0) / 10;
                self.city_page = Some(p);
            }
            Act::City(idx) => {
                if let Some(c) = CITIES.get(idx) {
                    self.cfg.city = c.to_string();
                    self.cfg.country = String::from("Indonesia");
                    self.cfg.save();
                    sys::reset_prayer(&self.prayer);
                    self.prayer_try = None;
                    self.city_page = None;
                    let msg = format!("Kota: {}", c);
                    self.say(&msg, 2.0);
                }
            }
            Act::CityPrev => {
                if let Some(p) = self.city_page {
                    let max = (CITIES.len() - 1) / 10;
                    self.city_page = Some(if p == 0 { max } else { p - 1 });
                }
            }
            Act::CityNext => {
                if let Some(p) = self.city_page {
                    let max = (CITIES.len() - 1) / 10;
                    self.city_page = Some(if p >= max { 0 } else { p + 1 });
                }
            }
            Act::CityBack => {
                self.city_page = None;
            }
            Act::AddonToggle(f) => {
                self.cfg.on[f.idx()] = !self.cfg.on[f.idx()];
                self.cfg.save();
                if f == Feat::Prayer {
                    self.prayer_try = None;
                }
            }
            Act::SetFeat(f) => {
                self.cfg.on[f.idx()] = !self.cfg.on[f.idx()];
                self.cfg.save();
            }
            Act::SetJawa => {
                self.cfg.show_jawa = !self.cfg.show_jawa;
                self.cfg.save();
            }
            Act::SetHijri => {
                self.cfg.show_hijri = !self.cfg.show_hijri;
                self.cfg.save();
            }
            Act::SetNotify => {
                self.cfg.notify = !self.cfg.notify;
                self.cfg.save();
            }
            Act::SetStartup => {
                let want = !self.startup;
                if sys::set_startup(want) {
                    self.startup = want;
                } else {
                    self.say("Gagal mengubah pengaturan startup", 3.0);
                }
            }
            Act::Quit => unsafe {
                PostQuitMessage(0);
            },
        }
        self.dirty = true;
    }

    // --- mengetik (tugas) ---------------------------------------------------------------
    fn start_phone(&mut self) {
        if self.web.is_some() {
            return;
        }
        web::new_pin(&self.web_shared);
        match web::start(self.web_shared.clone()) {
            Some(srv) => {
                self.web = Some(srv);
                self.phone_ip = web::local_ip();
                self.update_qr();
                self.cfg.phone_on = true;
                self.cfg.save();
                self.say("Sambung HP aktif", 2.5);
            }
            None => {
                sys::log("hp: server tidak bisa dimulai (port terpakai?)");
                self.say("Sambung HP gagal dimulai (lihat log.txt)", 3.5);
            }
        }
        self.dirty = true;
    }

    fn stop_phone(&mut self) {
        if let Some(srv) = self.web.take() {
            srv.stop.store(true, Ordering::Relaxed);
        }
        self.qr = None;
        self.cfg.phone_on = false;
        self.cfg.save();
        self.say("Sambung HP dimatikan", 2.0);
        self.dirty = true;
    }

    fn update_qr(&mut self) {
        let port = match &self.web {
            Some(w) => w.port,
            None => {
                self.qr = None;
                return;
            }
        };
        let ip = match &self.phone_ip {
            Some(i) => i.clone(),
            None => {
                self.qr = None;
                return;
            }
        };
        let pin = web::get_pin(&self.web_shared);
        let url = format!("http://{}:{}/#{}", ip, port, pin);
        self.qr = web::make_qr(&url);
    }

    fn poll_web(&mut self) {
        if self.web.is_none() {
            return;
        }
        let (clip, ev) = match self.web_shared.lock() {
            Ok(mut g) => (g.clip_in.take(), g.event.take()),
            Err(_) => (None, None),
        };
        if let Some(t) = clip {
            sys::clipboard_set(&t);
            self.say("Teks dari HP disalin ke clipboard PC", 3.0);
        }
        if let Some(e) = ev {
            sys::beep();
            self.say(&e, 4.0);
            self.dirty = true;
        }
    }

    fn on_drop(&mut self, h: HDROP) {
        let mut added = 0;
        unsafe {
            let count = DragQueryFileW(h, 0xFFFF_FFFF, null_mut(), 0);
            for i in 0..count {
                let len = DragQueryFileW(h, i, null_mut(), 0) as usize;
                if len == 0 {
                    continue;
                }
                let mut buf = vec![0u16; len + 1];
                DragQueryFileW(h, i, buf.as_mut_ptr(), (len + 1) as u32);
                let path = String::from_utf16_lossy(&buf[..len]);
                if web::add_shelf(&self.web_shared, path) {
                    added += 1;
                }
            }
            DragFinish(h);
        }
        if added > 0 {
            let msg = format!("{} file masuk ke rak", added);
            self.say(&msg, 2.5);
            self.open_page(Feat::Shelf);
        }
        self.dirty = true;
    }

    fn begin_input(&mut self) {
        self.input = Some(String::new());
        sys::set_noactivate(self.hwnd, false);
        sys::take_focus(self.hwnd);
        self.dirty = true;
    }

    fn cancel_input(&mut self) {
        if self.input.is_some() {
            self.input = None;
            sys::set_noactivate(self.hwnd, true);
            self.dirty = true;
        }
    }

    fn commit_input(&mut self) {
        let text = self.input.take().unwrap_or_default();
        let t = text.trim().to_string();
        if !t.is_empty() {
            let (y, m, d) = self.cal_sel;
            let key = (y as u32) * 10000 + m * 100 + d;
            self.todos.push(Todo { date: key, done: false, text: t });
            cfg::save_todos(&self.todos);
        }
        sys::set_noactivate(self.hwnd, true);
        self.dirty = true;
    }

    fn on_char(&mut self, c: u32) {
        let mut buf = match self.input.take() {
            Some(b) => b,
            None => return,
        };
        match c {
            8 => {
                buf.pop();
                self.input = Some(buf);
            }
            13 => {
                self.input = Some(buf);
                self.commit_input();
            }
            27 => {
                self.input = Some(buf);
                self.cancel_input();
            }
            22 => {
                if let Some(t) = sys::clipboard_get(self.hwnd) {
                    let one = t.lines().next().unwrap_or("").trim().to_string();
                    for ch in one.chars() {
                        if buf.chars().count() < 80 {
                            buf.push(ch);
                        }
                    }
                }
                self.input = Some(buf);
            }
            _ => {
                if c >= 32 {
                    if let Some(ch) = char::from_u32(c) {
                        if buf.chars().count() < 80 {
                            buf.push(ch);
                        }
                    }
                }
                self.input = Some(buf);
            }
        }
        self.dirty = true;
    }

    fn on_clipboard(&mut self) {
        let raw = match sys::clipboard_get(self.hwnd) {
            Some(t) => t,
            None => return,
        };
        web::set_pc_clip(&self.web_shared, &raw);
        let cleaned: String = raw.replace('\r', " ").replace('\n', " ").replace('\t', " ");
        let trimmed = cleaned.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let otp = trimmed.len() >= 4 && trimmed.len() <= 8 && trimmed.chars().all(|c| c.is_ascii_digit());
        self.clips.retain(|c| c.text != trimmed);
        self.clips.insert(0, ClipItem { text: trimmed, at: Instant::now(), otp });
        self.clips.truncate(10);
        self.dirty = true;
    }

    /// Scroll di pulau: sisi kanan = volume, sisi kiri = kecerahan.
    fn on_wheel(&mut self, delta: i16) {
        if self.view.is_some() {
            return;
        }
        let (mx, _) = self.cursor_local();
        let steps = delta as f32 / 120.0;
        let (kind, val) = if mx >= CX {
            let v = sys::change_volume(steps * VOLUME_STEP);
            if v.is_some() {
                self.vol_pct = v;
            }
            (Kind::Volume, v)
        } else {
            let b = self.bright.change(steps * BRIGHT_STEP);
            if b.is_some() {
                self.bri_pct = b;
            }
            (Kind::Brightness, b)
        };
        self.hud = Some((kind, val, Instant::now() + Duration::from_millis(HUD_MS)));
        self.dirty = true;
        self.set_interval(10);
        self.refresh();
    }

    // --- wajah Venom ---------------------------------------------------------------------
    fn face_alpha(&self) -> f32 {
        1.0
    }

    fn face_mode(&self) -> Face {
        let p = self.power;
        if p.has_battery {
            if p.plugged {
                return if p.percent >= 100 { Face::Full } else { Face::Charging };
            }
            if p.percent < 10 {
                return Face::Critical;
            }
            if p.percent <= 20 {
                return Face::Low;
            }
        }
        if self.hot_count >= 2 {
            return Face::Hot;
        }
        Face::Normal
    }

    fn update_face(&mut self, now: Instant) {
        if self.face_alpha() < 0.02 {
            return;
        }
        let cxp = self.x0 as f32 + CX * self.scale;
        let cyp = self.y0 as f32 + CAP_CY * self.scale;
        let (px, py) = self.cursor_phys();
        let dx = px as f32 - cxp;
        let dy = py as f32 - cyp;
        let dist = (dx * dx + dy * dy).sqrt().max(1.0);
        let k = (dist / (150.0 * self.scale)).min(1.0) * 2.4;
        let tx = dx / dist * k;
        let ty = dy / dist * k * 0.7;
        let nx = self.face_dx + (tx - self.face_dx) * 0.3;
        let ny = self.face_dy + (ty - self.face_dy) * 0.3;
        let mut changed = (nx - self.face_dx).abs() > 0.05 || (ny - self.face_dy).abs() > 0.05;
        self.face_dx = nx;
        self.face_dy = ny;

        let bu = self.blink_until;
        match bu {
            Some(u) => {
                if now >= u {
                    self.blink_until = None;
                    let r = self.rnd();
                    self.next_blink = now + Duration::from_millis(1800 + (r * 3500.0) as u64);
                    changed = true;
                }
            }
            None => {
                if now >= self.next_blink {
                    self.blink_until = Some(now + Duration::from_millis(130));
                    changed = true;
                }
            }
        }
        if self.face_mode() == Face::Critical {
            let phase = (self.epoch.elapsed().as_millis() / 280) % 2 == 0;
            if phase != self.crit_phase {
                self.crit_phase = phase;
                changed = true;
            }
        }
        if changed {
            self.dirty = true;
        }
    }

    // --- pemantauan berkala ---------------------------------------------------------------
    fn update_sys(&mut self, now: Instant) {
        let c = sys::caps_on();
        if c != self.caps {
            self.caps = c;
            self.dirty = true;
        }
        if now.duration_since(self.last_sys).as_secs_f32() > 2.0 {
            self.last_sys = now;
            self.power = sys::power_info();
            let u = self.cpu.usage();
            if u > 90.0 {
                self.hot_count += 1;
            } else {
                self.hot_count = 0;
            }
            self.dirty = true;
        }
        let before = self.clips.len();
        self.clips.retain(|c| !(c.otp && now.duration_since(c.at).as_secs() > 60));
        if self.clips.len() != before {
            self.dirty = true;
        }
        let expired = match self.confirm {
            Some((_, t0)) => t0.elapsed().as_secs_f32() >= 3.0,
            None => false,
        };
        if expired {
            self.confirm = None;
            self.dirty = true;
        }
        if self.input.is_some() {
            let ph = (self.epoch.elapsed().as_millis() / 500) % 2 == 0;
            if ph != self.caret_phase {
                self.caret_phase = ph;
                self.dirty = true;
            }
        }
    }

    fn per_second(&mut self, now: Instant) {
        let lt = sys::now_local();
        if lt.sec == self.last_sec {
            return;
        }
        self.last_sec = lt.sec;

        if self.cfg.on[Feat::Traffic.idx()] {
            self.traffic.sample();
            if self.view == Some(Feat::Traffic) {
                self.dirty = true;
            }
        }

        if !self.cfg.on[Feat::Prayer.idx()] {
            return;
        }
        if self.view == Some(Feat::Prayer) {
            self.dirty = true;
        }

        let daykey = (lt.year as u32) * 10000 + lt.month * 100 + lt.day;
        let need = match self.prayer.lock() {
            Ok(g) => g.day != daykey,
            Err(_) => false,
        };
        let can = match self.prayer_try {
            None => true,
            Some(t0) => now.duration_since(t0).as_secs() > 300,
        };
        if need && can {
            self.prayer_try = Some(now);
            sys::fetch_prayer(
                self.prayer.clone(),
                self.cfg.city.clone(),
                self.cfg.country.clone(),
                daykey,
            );
        }

        if !self.cfg.notify {
            return;
        }
        let times: Vec<(String, u32)> = match self.prayer.lock() {
            Ok(g) => {
                if g.status == 1 {
                    g.times.clone()
                } else {
                    Vec::new()
                }
            }
            Err(_) => Vec::new(),
        };
        let nowmin = lt.hour * 60 + lt.min;
        let days = cal::days_from_civil(lt.year, lt.month, lt.day);
        let ramadan = cal::hijri(days).1 == 9;
        for (i, (name, m)) in times.iter().enumerate() {
            if *m != nowmin || (i == 0 && !ramadan) {
                continue;
            }
            let key = format!("{}-{}", daykey, name);
            if key != self.notified {
                self.notified = key;
                sys::beep();
                let msg = if ramadan && i == 4 {
                    "Waktu berbuka puasa (Maghrib)".to_string()
                } else if i == 0 {
                    "Waktu imsak".to_string()
                } else {
                    format!("Waktunya shalat {}", name)
                };
                self.say(&msg, 10.0);
            }
        }
    }

    // --- tick utama (dipanggil timer) ---------------------------------------------------------
    fn tick(&mut self) {
        let now = Instant::now();
        self.step_anims();
        let (mx, my) = self.cursor_local();
        self.update_sys(now);
        self.update_face(now);
        self.per_second(now);
        self.poll_shot();
        self.poll_web();
        self.update_drag(mx);
        let height_moving = self.smooth_height();

        let big = self.view.is_some();
        if self.open || big {
            let bottom = if big { (Y0 + self.ph_cur + 24.0).max(272.0) } else { 214.0 };
            let half = if big { 390.0 } else { 330.0 };
            let inside = mx >= CX - half && mx <= CX + half && my >= 0.0 && my <= bottom;
            let holding = self.input.is_some() || self.drag.is_some();
            if inside || holding {
                self.leave_at = None;
            } else {
                match self.leave_at {
                    None => {
                        self.leave_at = Some(now);
                    }
                    Some(t0) => {
                        let lim = if big { PANEL_LEAVE } else { LEAVE_DELAY };
                        if now.duration_since(t0).as_secs_f32() > lim {
                            self.leave_at = None;
                            if self.panel_open {
                                self.close_panel();
                            }
                            self.set_open(false);
                        }
                    }
                }
            }
            self.hover_since = None;
        } else if in_trigger(mx, my) {
            match self.hover_since {
                None => {
                    self.hover_since = Some(now);
                }
                Some(t0) => {
                    if now.duration_since(t0).as_secs_f32() > 0.12 {
                        self.hover_since = None;
                        self.set_open(true);
                    }
                }
            }
        } else {
            self.hover_since = None;
        }

        let mut hover_ring: Option<usize> = None;
        if self.open && self.t > 0.7 {
            hover_ring = self.ring_hit(mx, my);
        }
        if hover_ring != self.hover_ring {
            self.hover_ring = hover_ring;
            self.dirty = true;
        }

        let hw = if self.view.is_some() && self.pv > 0.85 { self.widget_at(mx, my) } else { None };
        if hw != self.hover_w {
            self.hover_w = hw;
            self.dirty = true;
        }

        let new_tip: Option<(String, String, f32, f32)> = if let Some(i) = hover_ring {
            let (x, y) = self.node_pos(i);
            let t = main_items()[i].tip();
            Some((t.0.to_string(), t.1.to_string(), x, y + 26.0))
        } else if let Some(i) = hw {
            let ws = self.widgets();
            match ws.get(i) {
                Some(w) if !w.tip.0.is_empty() => Some((
                    w.tip.0.to_string(),
                    w.tip.1.to_string(),
                    w.r.0 + w.r.2 / 2.0,
                    w.r.1 + w.r.3 + 6.0,
                )),
                _ => None,
            }
        } else {
            None
        };
        if new_tip != self.tip {
            self.tip = new_tip;
            self.dirty = true;
        }

        if let Some((_, _, until)) = self.hud {
            if now >= until {
                self.hud = None;
            }
            self.dirty = true;
        }
        let toast_expired = match &self.toast {
            Some((_, u)) => now >= *u,
            None => false,
        };
        if toast_expired {
            self.toast = None;
            self.dirty = true;
        }

        let fast = self.anim.is_some()
            || self.panel_anim.is_some()
            || self.hud.is_some()
            || self.toast.is_some()
            || height_moving
            || self.drag.is_some();
        self.set_interval(if fast { 10 } else { 30 });
        if self.dirty {
            self.refresh();
        }
    }

    fn refresh(&mut self) {
        self.render();
        unsafe {
            self.present();
        }
        self.dirty = false;
    }

    /// Kirim gambar ke jendela (per-piksel transparan).
    unsafe fn present(&mut self) {
        let src = self.pixmap.data();
        let dst = std::slice::from_raw_parts_mut(self.bits, src.len());
        for (d, s) in dst.chunks_exact_mut(4).zip(src.chunks_exact(4)) {
            d[0] = s[2];
            d[1] = s[1];
            d[2] = s[0];
            d[3] = s[3];
        }
        let mut pt_dst = POINT { x: self.x0, y: self.y0 };
        let mut size = SIZE { cx: self.wpx, cy: self.hpx };
        let mut pt_src = POINT { x: 0, y: 0 };
        let mut blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA,
        };
        UpdateLayeredWindow(
            self.hwnd,
            self.screen_dc,
            &mut pt_dst,
            &mut size,
            self.mem_dc,
            &mut pt_src,
            0,
            &mut blend,
            ULW_ALPHA,
        );
    }
}

// ---------------------------------------------------------------------------
// JENDELA WINDOWS
// ---------------------------------------------------------------------------
thread_local! {
    static APP: RefCell<Option<App>> = RefCell::new(None);
}

fn with_app<F: FnOnce(&mut App)>(f: F) {
    APP.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            if let Some(app) = guard.as_mut() {
                f(app);
            }
        }
    });
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn show_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    let text = wide("Keluar dari DYLAND");
    AppendMenuW(menu, MF_STRING, 1, text.as_ptr());
    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, null());
    DestroyMenu(menu);
    if cmd == 1 {
        PostQuitMessage(0);
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            with_app(|a| a.tick());
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) & 0xFFFF) as u16 as i16;
            with_app(|a| a.on_wheel(delta));
            0
        }
        WM_LBUTTONDOWN => {
            with_app(|a| a.on_click());
            0
        }
        WM_CHAR => {
            let c = wparam as u32;
            with_app(|a| a.on_char(c));
            0
        }
        WM_KILLFOCUS => {
            with_app(|a| a.cancel_input());
            0
        }
        0x0233 => {
            let h = wparam as HDROP;
            with_app(|a| a.on_drop(h));
            0
        }
        0x031D => {
            with_app(|a| a.on_clipboard());
            0
        }
        WM_RBUTTONUP => {
            show_menu(hwnd);
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        SetProcessDPIAware();
        CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED);

        let dc = GetDC(null_mut());
        let dpi = GetDeviceCaps(dc, LOGPIXELSX);
        ReleaseDC(null_mut(), dc);
        let scale = (dpi as f32 / 96.0).max(1.0);

        let wpx = (W * scale).ceil() as i32;
        let hpx = (H * scale).ceil() as i32;
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let x0 = (screen_w - wpx) / 2;
        let y0 = 0;

        let hinst = GetModuleHandleW(null());
        let class = wide("DylandIsland");
        let wc = WNDCLASSEXW {
            cbSize: mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinst,
            hIcon: null_mut(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc);

        let title = wide("DYLAND");
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            x0,
            y0,
            wpx,
            hpx,
            null_mut(),
            null_mut(),
            hinst,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        let app = App::new(hwnd, x0, y0, wpx, hpx, scale);
        APP.with(|cell| {
            *cell.borrow_mut() = Some(app);
        });
        AddClipboardFormatListener(hwnd);
        winapi::um::shellapi::DragAcceptFiles(hwnd, 1);
        with_app(|a| {
            if a.cfg.phone_on {
                a.start_phone();
            }
            a.refresh();
        });
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(hwnd, 1, 30, None);

        let mut msg: MSG = mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
