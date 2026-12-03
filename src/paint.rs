//! Menggambar: tendril, kapsul, mata Venom, ikon radial, panel, tooltip.
//! Semua warna diambil dari tema (Pure Flat atau Gelap ungu).

use super::*;
use crate::theme::{rgba, theme_for, Theme};

/// Mata Venom: bilah miring yang menyapu ke pelipis (mata kiri; mata kanan dicerminkan).
fn eye_blade() -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(-9.0, -8.0);
    pb.cubic_to(-3.0, -6.5, 4.0, -3.0, 7.0, 2.5);
    pb.cubic_to(7.6, 4.0, 6.0, 6.0, 3.5, 5.5);
    pb.cubic_to(-2.0, 4.5, -8.0, 0.0, -9.0, -8.0);
    pb.close();
    pb.finish()
}

impl App {
    pub(crate) fn th(&self) -> Theme {
        theme_for(self.cfg.theme)
    }

    pub(crate) fn render(&mut self) {
        self.pixmap.fill(Color::TRANSPARENT);
        let th = self.th();
        let base = Transform::from_scale(self.scale, self.scale);

        // area hampir transparan supaya kursor dan scroll tetap diterima di sela lubang tendril
        if self.open || self.view.is_some() {
            let big = self.view.is_some();
            let (px, pw, ph) = if big {
                (CX - 390.0, 780.0, (Y0 + self.ph_cur + 24.0).max(272.0))
            } else {
                (CX - 330.0, 660.0, 214.0)
            };
            if let Some(p) = rounded_rect(px, 0.0, pw, ph, 1.0) {
                fill(&mut self.pixmap, &p, [0, 0, 0, 2], base);
            }
        }

        self.paint_wing(base, &th);
        self.paint_capsule(base, &th);
        self.paint_face(base);
        self.paint_nodes(base, &th);
        self.paint_panel(base, &th);
        self.paint_hud(base, &th);
        self.paint_toast(base, &th);
        self.paint_tip(base, &th);
    }

    fn paint_wing(&mut self, base: Transform, th: &Theme) {
        let g = self.t.min(1.2);
        if g < 0.01 {
            return;
        }
        let sx = (0.5 + 0.5 * g) * (1.0 + 0.18 * self.pv.min(1.0));
        let sy = g;
        let tf = base
            .pre_translate(CX, 48.0)
            .pre_scale(sx, sy)
            .pre_translate(-CX, -48.0)
            .pre_translate(CX, 14.0);
        let col = rgba(th.island, 255);
        for p in &self.wing_paths {
            fill(&mut self.pixmap, p, col, tf);
        }
        for p in &self.hole_paths {
            fill_clear(&mut self.pixmap, p, tf);
        }
    }

    fn paint_capsule(&mut self, base: Transform, th: &Theme) {
        let (x, y, w, h) = (CX - CAP_W / 2.0, MARGIN, CAP_W, CAP_H);
        if let Some(p) = rounded_rect(x, y, w, h, 19.0) {
            fill(&mut self.pixmap, &p, rgba(th.capsule, 255), base);
        }
        if let Some(p) = rounded_rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, 18.0) {
            stroke(&mut self.pixmap, &p, rgba(th.led, 64), 6.0, base);
            stroke(&mut self.pixmap, &p, rgba(th.led, 255), 2.0, base);
        }
        let gaps: [(f32, f32, f32, f32); 3] = [
            (CX - 4.0, y, 8.0, 4.0),
            (CX - 86.0, y + h - 4.0, 6.0, 4.0),
            (CX + 80.0, y + h - 4.0, 6.0, 4.0),
        ];
        for (gx, gy, gw, gh) in gaps.iter() {
            if let Some(p) = rounded_rect(*gx, *gy, *gw, *gh, 1.0) {
                fill(&mut self.pixmap, &p, rgba(th.capsule, 255), base);
            }
        }
    }

    fn paint_face(&mut self, base: Transform) {
        let mode = self.face_mode();
        let col: [u8; 3] = match mode {
            Face::Low | Face::Critical => [248, 113, 113],
            Face::Full => [52, 211, 153],
            Face::Charging => [34, 211, 238],
            Face::Hot => [251, 146, 60],
            Face::Normal => [255, 255, 255],
        };
        let blink = if mode == Face::Critical {
            if self.crit_phase {
                1.0
            } else {
                0.15
            }
        } else if self.blink_until.is_some() {
            0.15
        } else {
            1.0
        };
        let eye = match eye_blade() {
            Some(p) => p,
            None => return,
        };
        let ox = self.face_dx * 0.5;
        let oy = self.face_dy * 0.5;
        for i in 0..2 {
            let sx = if i == 0 { 1.0f32 } else { -1.0f32 };
            let ex = CX + if i == 0 { -13.0 } else { 13.0 };
            let tf = base.pre_translate(ex + ox, CAP_CY + oy).pre_scale(sx, blink);
            let glows: [(f32, u8); 3] = [(7.0, 26), (4.5, 51), (2.5, 90)];
            for (w, a) in glows.iter() {
                stroke(&mut self.pixmap, &eye, [col[0], col[1], col[2], *a], *w, tf);
            }
            fill(&mut self.pixmap, &eye, [col[0], col[1], col[2], 255], tf);
        }
        if mode == Face::Hot {
            let dx = CX + 34.0;
            let dy = CAP_CY - 4.0;
            let drop = [(dx, dy - 6.0), (dx - 3.0, dy), (dx + 3.0, dy)];
            if let Some(p) = poly_path(&drop, true) {
                fill(&mut self.pixmap, &p, [120, 200, 255, 255], base);
            }
            if let Some(p) = circle_path(dx, dy + 1.5, 3.0) {
                fill(&mut self.pixmap, &p, [120, 200, 255, 255], base);
            }
        }
    }

    fn node_icon(&self, f: Feat) -> Icon {
        match f {
            Feat::Sound => {
                if self.mic_muted == Some(true) {
                    Icon::MicOff
                } else {
                    Icon::Mic
                }
            }
            Feat::Addons => Icon::Plus,
            _ => f.base_icon(),
        }
    }

    fn node_active(&self, f: Feat) -> bool {
        match self.view {
            Some(v) => v == f || (f == Feat::Addons && !v.is_main()),
            None => false,
        }
    }

    fn paint_nodes(&mut self, base: Transform, th: &Theme) {
        let a = ((self.t - 0.55) / 0.35).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let a255 = (255.0 * a) as u8;
        let items = main_items();
        for (i, f) in items.iter().enumerate() {
            let (x, y) = self.node_pos(i);
            let hot = self.hover_ring == Some(i) || self.node_active(*f);
            let fc = if hot { th.hot } else { th.node };
            if let Some(p) = circle_path(x, y, 18.0) {
                fill(&mut self.pixmap, &p, rgba(fc, a255), base);
                stroke(&mut self.pixmap, &p, rgba(th.node_ring, a255), 1.5, base);
            }
            let ic = self.node_icon(*f);
            let col = if hot {
                th.hot_icon
            } else if *f == Feat::Sound && self.mic_muted == Some(true) {
                th.red
            } else {
                th.node_icon
            };
            let tf = base.pre_translate(x, y).pre_scale(0.95, 0.95);
            draw_icon(&mut self.pixmap, ic, tf, rgba(col, a255));
        }
    }

    fn paint_panel(&mut self, base: Transform, th: &Theme) {
        let page = match self.view {
            Some(p) => p,
            None => return,
        };
        if self.pv < 0.02 {
            return;
        }
        let (x, y, w, h) = self.panel_rect();
        if h < 6.0 || w < 6.0 {
            return;
        }
        let r = 12.0f32.min(h / 2.0).min(w / 2.0);
        if let Some(p) = rounded_rect(x, y, w, h, r) {
            fill(&mut self.pixmap, &p, rgba(th.panel_bg, 255), base);
        }
        let hh = 26.0f32.min(h);
        if let Some(p) = round_top_rect(x, y, w, hh, r) {
            fill(&mut self.pixmap, &p, rgba(th.head_bg, 255), base);
        }
        if let Some(p) = rounded_rect(x, y, w, h, r) {
            stroke(&mut self.pixmap, &p, rgba(th.panel_bd, 255), 1.5, base);
        }
        let ca = ((self.pv - 0.7) / 0.25).clamp(0.0, 1.0);
        if ca < 0.02 {
            return;
        }
        let a255 = (255.0 * ca) as u8;
        let title = page.tip().0.to_uppercase();
        self.txt(&title, X0 + 14.0, Y0 + 18.0, 11.0, rgba(th.head_tx, a255));
        self.paint_widgets(base, ca, th);
        match page {
            Feat::Music => self.paint_music(ca, th),
            Feat::Shot => self.paint_shot(ca, th),
            Feat::Power => {
                let sub = rgba(th.sub, a255);
                self.txt_c("Klik dua kali untuk mengonfirmasi", CX, Y0 + 138.0, 11.0, sub);
            }
            Feat::Calendar => self.paint_calendar(base, ca, th),
            Feat::Clip => self.paint_clips(ca, th),
            Feat::Prayer => self.paint_prayer(ca, th),
            Feat::Traffic => self.paint_traffic(base, ca, th),
            Feat::Shelf => self.paint_shelf(ca, th),
            Feat::Phone => self.paint_phone(base, ca, th),
            Feat::Settings => {
                let sub = rgba(th.sub, a255);
                self.txt("Tema", X0 + 16.0, Y0 + 54.0, 11.0, sub);
                self.txt("Tampilan dan sistem", X0 + 16.0, Y0 + 106.0, 11.0, sub);
            }
            _ => {}
        }
    }

    fn paint_widgets(&mut self, base: Transform, ca: f32, th: &Theme) {
        let ws = self.widgets();
        let a255 = (255.0 * ca) as u8;
        for (i, w) in ws.iter().enumerate() {
            let hov = self.hover_w == Some(i);
            let (x, y, wdt, ht) = w.r;
            match w.kind {
                WKind::Plain => {}
                WKind::Slider => self.paint_slider(base, w, ca, th),
                WKind::Todo => self.paint_todo(base, w, ca, hov, th),
                WKind::Card => self.paint_card(base, w, ca, hov, th),
                WKind::Switch => self.paint_switch(base, w, ca, hov, th),
                WKind::Button => {
                    if w.tab {
                        if hov {
                            if let Some(p) = rounded_rect(x, y, wdt, ht, 8.0) {
                                fill(&mut self.pixmap, &p, rgba(th.head_tx, (40.0 * ca) as u8), base);
                            }
                        }
                        let tf = base.pre_translate(x + wdt / 2.0, y + ht / 2.0).pre_scale(0.8, 0.8);
                        draw_icon(&mut self.pixmap, w.icon, tf, rgba(th.head_tx, a255));
                        continue;
                    }
                    let pending = match self.confirm {
                        Some((a, t0)) => a == w.act && t0.elapsed().as_secs_f32() < 3.0,
                        None => false,
                    };
                    let danger = w.act == Act::Quit;
                    let bg = if pending {
                        th.red
                    } else if w.on {
                        th.on_bg
                    } else if hov && w.enabled {
                        th.btn_hover
                    } else {
                        th.btn
                    };
                    let alpha = if w.enabled { a255 } else { (110.0 * ca) as u8 };
                    if let Some(p) = rounded_rect(x, y, wdt, ht, 10.0) {
                        fill(&mut self.pixmap, &p, rgba(bg, alpha), base);
                        let bd = if danger { th.red } else { th.btn_bd };
                        stroke(&mut self.pixmap, &p, rgba(bd, alpha), 1.2, base);
                    }
                    let tcol = if pending {
                        [255u8, 255, 255]
                    } else if w.on {
                        th.on_tx
                    } else if !w.enabled {
                        th.sub
                    } else if danger {
                        th.red
                    } else {
                        th.tx
                    };
                    let has_label = !w.label.is_empty();
                    if w.icon != Icon::None {
                        let icon_cy = if has_label { y + ht * 0.38 } else { y + ht / 2.0 };
                        let tf = base.pre_translate(x + wdt / 2.0, icon_cy);
                        draw_icon(&mut self.pixmap, w.icon, tf, rgba(tcol, alpha));
                    }
                    if has_label {
                        let label = if pending { "Yakin?".to_string() } else { w.label.clone() };
                        let fitted = self.fit(&label, 11.0, wdt - 8.0);
                        let by = if w.icon == Icon::None { y + ht / 2.0 + 4.0 } else { y + ht - 9.0 };
                        self.txt_c(&fitted, x + wdt / 2.0, by, 11.0, rgba(tcol, alpha));
                    }
                }
            }
        }
    }

    fn paint_card(&mut self, base: Transform, w: &Widget, ca: f32, hov: bool, th: &Theme) {
        let (x, y, wdt, ht) = w.r;
        let a255 = (255.0 * ca) as u8;
        let alpha = if w.enabled { a255 } else { (120.0 * ca) as u8 };
        let bg = if hov && w.enabled { th.btn_hover } else { th.btn };
        if let Some(p) = rounded_rect(x, y, wdt, ht, 10.0) {
            fill(&mut self.pixmap, &p, rgba(bg, alpha), base);
            stroke(&mut self.pixmap, &p, rgba(th.btn_bd, alpha), 1.2, base);
        }
        let live = w.enabled && w.on;
        let col = if live { th.tx } else { th.sub };
        let tf = base.pre_translate(x + 20.0, y + ht / 2.0).pre_scale(0.85, 0.85);
        draw_icon(&mut self.pixmap, w.icon, tf, rgba(col, alpha));
        let name = if w.enabled { w.label.clone() } else { format!("{} (segera)", w.label) };
        let fitted = self.fit(&name, 12.0, wdt - 80.0);
        self.txt(&fitted, x + 38.0, y + ht / 2.0 + 4.0, 12.0, rgba(col, alpha));
    }

    fn paint_switch(&mut self, base: Transform, w: &Widget, ca: f32, hov: bool, th: &Theme) {
        let (x, y, _wdt, ht) = w.r;
        let a255 = (255.0 * ca) as u8;
        let ty = y + ht / 2.0 - 8.0;
        let track = if w.on { th.on_bg } else { th.btn_bd };
        let off_a = if hov { 140.0 } else { 90.0 };
        let ta = if w.on { a255 } else { (off_a * ca) as u8 };
        if let Some(p) = rounded_rect(x, ty, 36.0, 16.0, 8.0) {
            fill(&mut self.pixmap, &p, rgba(track, ta), base);
        }
        let kx = if w.on { x + 28.0 } else { x + 8.0 };
        let kc = if w.on { th.on_tx } else { [255u8, 255, 255] };
        if let Some(p) = circle_path(kx, ty + 8.0, 6.0) {
            fill(&mut self.pixmap, &p, rgba(kc, a255), base);
        }
    }

    fn paint_slider(&mut self, base: Transform, w: &Widget, ca: f32, th: &Theme) {
        let (x, y, wdt, _) = w.r;
        let a255 = (255.0 * ca) as u8;
        let tx = rgba(th.tx, a255);
        let sub = rgba(th.sub, a255);
        self.txt(&w.label, x, y + 12.0, 11.0, sub);
        let vtxt = if w.val < 0.0 {
            "N/A".to_string()
        } else {
            format!("{}%", (w.val * 100.0).round() as i32)
        };
        let tw = self.txt_w(&vtxt, 11.0);
        self.txt(&vtxt, x + wdt - tw, y + 12.0, 11.0, tx);
        let ty = y + 22.0;
        if let Some(p) = rounded_rect(x, ty, wdt, 6.0, 3.0) {
            fill(&mut self.pixmap, &p, rgba(th.btn_hover, a255), base);
            stroke(&mut self.pixmap, &p, rgba(th.btn_bd, (120.0 * ca) as u8), 1.0, base);
        }
        if w.val >= 0.0 {
            let fw = (wdt * w.val).max(6.0);
            if let Some(p) = rounded_rect(x, ty, fw, 6.0, 3.0) {
                fill(&mut self.pixmap, &p, rgba(th.on_bg, a255), base);
            }
            if let Some(p) = circle_path(x + fw, ty + 3.0, 7.0) {
                fill(&mut self.pixmap, &p, rgba(th.panel_bg, a255), base);
                stroke(&mut self.pixmap, &p, rgba(th.btn_bd, a255), 1.5, base);
            }
        }
    }

    fn paint_todo(&mut self, base: Transform, w: &Widget, ca: f32, hov: bool, th: &Theme) {
        let (x, y, wdt, ht) = w.r;
        let a255 = (255.0 * ca) as u8;
        let bg = if hov { th.btn_hover } else { th.btn };
        if let Some(p) = rounded_rect(x, y, wdt, ht, 8.0) {
            fill(&mut self.pixmap, &p, rgba(bg, a255), base);
        }
        if let Some(p) = rounded_rect(x + 6.0, y + 4.0, 14.0, 14.0, 4.0) {
            if w.on {
                fill(&mut self.pixmap, &p, rgba(th.on_bg, a255), base);
                let tf = base.pre_translate(x + 13.0, y + 11.0).pre_scale(0.62, 0.62);
                draw_icon(&mut self.pixmap, Icon::Check, tf, rgba(th.on_tx, a255));
            } else {
                stroke(&mut self.pixmap, &p, rgba(th.btn_bd, a255), 1.5, base);
            }
        }
        let fitted = self.fit(&w.label, 12.0, wdt - 36.0);
        let c = if w.on { rgba(th.sub, a255) } else { rgba(th.tx, a255) };
        self.txt(&fitted, x + 28.0, y + 16.0, 12.0, c);
    }

    fn paint_shot(&mut self, ca: f32, th: &Theme) {
        let sub = rgba(th.sub, (255.0 * ca) as u8);
        self.txt_c("Layar penuh tersimpan di Gambar\\Dyland", CX, Y0 + 130.0, 11.0, sub);
        self.txt_c("Area dan pipet warna menyusul di tahap berikutnya", CX, Y0 + 146.0, 10.0, sub);
    }

    fn paint_hud(&mut self, base: Transform, th: &Theme) {
        let (kind, value, until) = match self.hud {
            Some(h) => h,
            None => return,
        };
        let now = Instant::now();
        if now >= until {
            return;
        }
        let left = until.duration_since(now).as_secs_f32();
        let fade = (left / 0.3).min(1.0);
        let al = |v: f32| (v * fade) as u8;
        let bottom = self.shape_bottom();
        let (rx, ry, rw, rh) = (CX - 92.0, bottom + 10.0, 184.0f32, 34.0f32);
        let cy = ry + rh / 2.0;
        if let Some(p) = rounded_rect(rx, ry, rw, rh, 17.0) {
            fill(&mut self.pixmap, &p, rgba(th.capsule, al(250.0)), base);
            stroke(&mut self.pixmap, &p, rgba(th.led, al(200.0)), 1.5, base);
        }
        let white = [255u8, 255, 255, al(235.0)];
        let ic = if kind == Kind::Volume { Icon::Speaker } else { Icon::Sun };
        draw_icon(&mut self.pixmap, ic, base.pre_translate(rx + 24.0, cy), white);
        let track_x = rx + 44.0;
        if let Some(p) = rounded_rect(track_x, cy - 3.0, 80.0, 6.0, 3.0) {
            fill(&mut self.pixmap, &p, [255, 255, 255, al(40.0)], base);
        }
        let label = match value {
            Some(v) => {
                let w = (80.0 * (v as f32) / 100.0).max(6.0);
                if let Some(p) = rounded_rect(track_x, cy - 3.0, w, 6.0, 3.0) {
                    fill(&mut self.pixmap, &p, white, base);
                }
                format!("{}%", v)
            }
            None => String::from("N/A"),
        };
        if label == "N/A" {
            self.txt("N/A", rx + 142.0, cy + 4.5, 12.0, white);
        } else {
            draw_digits(&mut self.pixmap, base, &label, rx + 172.0, cy, white);
        }
    }

    fn paint_toast(&mut self, base: Transform, th: &Theme) {
        let (msg, until) = match &self.toast {
            Some((m, u)) => (m.clone(), *u),
            None => return,
        };
        let now = Instant::now();
        if now >= until {
            return;
        }
        let left = until.duration_since(now).as_secs_f32();
        let fade = (left / 0.3).min(1.0);
        let al = |v: f32| (v * fade) as u8;
        let mut y = self.shape_bottom() + 10.0;
        if self.hud.is_some() {
            y += 42.0;
        }
        let tw = self.txt_w(&msg, 12.0);
        let w = (tw + 28.0).min(W - 20.0);
        let h = 28.0;
        if let Some(p) = rounded_rect(CX - w / 2.0, y, w, h, 14.0) {
            fill(&mut self.pixmap, &p, rgba(th.tip_bg, al(250.0)), base);
            stroke(&mut self.pixmap, &p, rgba(th.tip_bd, al(255.0)), 1.5, base);
        }
        let fitted = self.fit(&msg, 12.0, w - 20.0);
        self.txt_c(&fitted, CX, y + 19.0, 12.0, rgba(th.tip_tx, al(255.0)));
    }

    fn paint_tip(&mut self, base: Transform, th: &Theme) {
        let (title, desc, cx, y) = match &self.tip {
            Some(t) => t.clone(),
            None => return,
        };
        let w1 = self.txt_w(&title, 12.0);
        let w2 = self.txt_w(&desc, 11.0);
        let w = w1.max(w2) + 28.0;
        let x = (cx - w / 2.0).max(6.0).min(W - w - 6.0);
        let h = if desc.is_empty() { 26.0 } else { 40.0 };
        if let Some(p) = rounded_rect(x, y, w, h, 8.0) {
            fill(&mut self.pixmap, &p, rgba(th.tip_bg, 255), base);
            stroke(&mut self.pixmap, &p, rgba(th.tip_bd, 255), 1.5, base);
        }
        self.txt_c(&title, x + w / 2.0, y + 17.0, 12.0, rgba(th.tip_tx, 255));
        if !desc.is_empty() {
            self.txt_c(&desc, x + w / 2.0, y + 32.0, 11.0, rgba(th.tip_sub, 255));
        }
    }

    fn paint_music(&mut self, ca: f32, th: &Theme) {
        let dim = rgba(th.sub, (255.0 * ca) as u8);
        self.txt_c("Mengendalikan pemutar yang sedang aktif", CX, Y0 + 130.0, 11.0, dim);
        self.txt_c("(Spotify, YouTube, dan pemutar lainnya)", CX, Y0 + 145.0, 10.0, dim);
    }

    fn paint_prayer(&mut self, ca: f32, th: &Theme) {
        let white = rgba(th.tx, (255.0 * ca) as u8);
        let dim = rgba(th.sub, (255.0 * ca) as u8);
        let accent = rgba(th.accent, (255.0 * ca) as u8);

        if let Some(p) = self.city_page {
            let pages = (CITIES.len() - 1) / 10 + 1;
            let s = format!("{}/{}", p + 1, pages);
            self.txt_c(&s, CX + 109.0, Y0 + 224.0, 11.0, dim);
            return;
        }
        self.txt("Jadwal shalat", X0 + 16.0, Y0 + 61.0, 12.0, dim);

        let (status, times) = match self.prayer.lock() {
            Ok(g) => (g.status, g.times.clone()),
            Err(_) => (2u8, Vec::new()),
        };
        if times.len() < 6 {
            let msg = if status == 2 {
                "Gagal memuat jadwal. Periksa internet."
            } else {
                "Memuat jadwal shalat…"
            };
            self.txt_c(msg, CX, Y0 + 140.0, 13.0, dim);
            return;
        }
        let lt = sys::now_local();
        let nowsec = lt.hour * 3600 + lt.min * 60 + lt.sec;
        let days = cal::days_from_civil(lt.year, lt.month, lt.day);
        let ramadan = cal::hijri(days).1 == 9;
        let mut next: Option<(usize, u32)> = None;
        for (i, (_, m)) in times.iter().enumerate() {
            if i == 0 && !ramadan {
                continue;
            }
            let ts = *m * 60;
            if ts > nowsec {
                next = Some((i, ts - nowsec));
                break;
            }
        }
        let (ni, secs) = match next {
            Some(v) => v,
            None => {
                let i = if ramadan { 0 } else { 1 };
                (i, times[i].1 * 60 + 86400 - nowsec)
            }
        };
        let head = format!("Menuju {}", times[ni].0);
        self.txt_c(&head, CX, Y0 + 96.0, 13.0, dim);
        let clock = format!("{:02}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60);
        self.txt_c(&clock, CX, Y0 + 138.0, 36.0, white);
        for i in 0..6 {
            let col = i % 3;
            let row = i / 3;
            let x = CX - 150.0 + (col as f32) * 104.0;
            let by = Y0 + 178.0 + (row as f32) * 24.0;
            let s = format!("{} {:02}:{:02}", times[i].0, times[i].1 / 60, times[i].1 % 60);
            let c = if i == ni {
                accent
            } else if i == 0 && !ramadan {
                dim
            } else {
                white
            };
            self.txt(&s, x, by, 12.0, c);
        }
        self.txt_c("Metode Kemenag RI (Aladhan)", CX, Y0 + 236.0, 10.0, dim);
    }

    fn paint_calendar(&mut self, base: Transform, ca: f32, th: &Theme) {
        let white = rgba(th.tx, (255.0 * ca) as u8);
        let dim = rgba(th.sub, (255.0 * ca) as u8);
        let red = rgba(th.red, (255.0 * ca) as u8);
        let lt = sys::now_local();
        let (yy, mm) = (self.cal_year, self.cal_month);
        let title = format!("{} {}", cal::BULAN[(mm - 1) as usize], yy);
        self.txt_c(&title, CX, Y0 + 62.0, 14.0, white);

        let heads = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];
        for i in 0..7 {
            let cx = CX - 132.0 + (i as f32) * 44.0;
            let c = if i == 6 { red } else { dim };
            self.txt_c(heads[i], cx, Y0 + 84.0, 10.0, c);
        }
        let first = cal::weekday(cal::days_from_civil(yy, mm, 1));
        let first_idx = (first + 6) % 7;
        let dim_m = cal::days_in_month(yy, mm);
        for d in 1..=dim_m {
            let idx = first_idx + (d as usize) - 1;
            let row = idx / 7;
            let col = idx % 7;
            let cx = CX - 132.0 + (col as f32) * 44.0;
            let by = Y0 + 96.0 + (row as f32) * 16.0;
            let is_sel = self.cal_sel == (yy, mm, d);
            let is_today = yy == lt.year && mm == lt.month && d == lt.day;
            if is_sel {
                if let Some(p) = rounded_rect(cx - 12.0, by - 12.0, 24.0, 16.0, 6.0) {
                    fill(&mut self.pixmap, &p, rgba(th.on_bg, (255.0 * ca) as u8), base);
                }
            } else if is_today {
                if let Some(p) = rounded_rect(cx - 12.0, by - 12.0, 24.0, 16.0, 6.0) {
                    stroke(&mut self.pixmap, &p, rgba(th.accent, (200.0 * ca) as u8), 1.4, base);
                }
            }
            let holiday = cal::holiday(yy, mm, d).is_some();
            let c = if is_sel {
                rgba(th.on_tx, (255.0 * ca) as u8)
            } else if col == 6 || holiday {
                red
            } else {
                white
            };
            self.txt_c(&d.to_string(), cx, by, 11.0, c);
            let key = (yy as u32) * 10000 + mm * 100 + d;
            if self.todos.iter().any(|t| t.date == key && !t.done) {
                if let Some(p) = circle_path(cx, by + 3.0, 1.3) {
                    fill(&mut self.pixmap, &p, rgba(th.accent, (255.0 * ca) as u8), base);
                }
            }
        }

        let (sy, sm, sd) = self.cal_sel;
        let days = cal::days_from_civil(sy, sm, sd);
        let line1 = format!(
            "{}, {} {} {}",
            cal::HARI[cal::weekday(days)],
            sd,
            cal::BULAN[(sm - 1) as usize],
            sy
        );
        self.txt_c(&line1, CX, Y0 + 204.0, 12.0, white);
        let mut parts: Vec<String> = Vec::new();
        if self.cfg.show_jawa {
            parts.push(cal::PASARAN[cal::pasaran(days)].to_string());
        }
        if self.cfg.show_hijri {
            let (hy, hm, hd) = cal::hijri(days);
            let name = cal::HIJRI[((hm - 1).max(0).min(11)) as usize];
            parts.push(format!("{} {} {} H", hd, name, hy));
        }
        if !parts.is_empty() {
            let line2 = parts.join(" • ");
            self.txt_c(&line2, CX, Y0 + 220.0, 11.0, dim);
        }
        if let Some(h) = cal::holiday(sy, sm, sd) {
            self.txt_c(h, CX, Y0 + 235.0, 11.0, red);
        }

        self.txt("Tugas", X0 + 16.0, Y0 + 247.0, 11.0, dim);
        if let Some(buf) = self.input.clone() {
            let rows = self.todo_rows();
            let y = Y0 + 252.0 + 23.0 * (rows.len() as f32);
            if let Some(p) = rounded_rect(X0 + 14.0, y, 312.0, 22.0, 8.0) {
                fill(&mut self.pixmap, &p, rgba(th.btn, (255.0 * ca) as u8), base);
                stroke(&mut self.pixmap, &p, rgba(th.accent, (230.0 * ca) as u8), 1.4, base);
            }
            let shown = if buf.is_empty() {
                String::from("Ketik tugas, Enter untuk simpan, Esc batal")
            } else {
                buf.clone()
            };
            let fitted = self.fit(&shown, 12.0, 290.0);
            let c = if buf.is_empty() { dim } else { white };
            self.txt(&fitted, X0 + 22.0, y + 16.0, 12.0, c);
            if self.caret_phase && !buf.is_empty() {
                let tw = self.txt_w(&fitted, 12.0);
                let cx = X0 + 22.0 + tw + 1.0;
                line(&mut self.pixmap, base, white, 1.4, (cx, y + 4.0), (cx, y + 18.0));
            }
        }
    }

    fn paint_clips(&mut self, ca: f32, th: &Theme) {
        let white = rgba(th.tx, (255.0 * ca) as u8);
        let dim = rgba(th.sub, (255.0 * ca) as u8);
        if self.clips.is_empty() {
            self.txt_c("Belum ada yang disalin", CX, Y0 + 120.0, 13.0, dim);
            return;
        }
        let n = self.clips.len().min(5);
        for i in 0..n {
            let (text, otp, age) = {
                let c = &self.clips[i];
                (c.text.clone(), c.otp, c.at.elapsed().as_secs())
            };
            let shown = if otp {
                let mask: String = text.chars().map(|_| '•').collect();
                format!("Kode OTP {}  (hapus {} dtk)", mask, 60u64.saturating_sub(age))
            } else {
                text
            };
            let fitted = self.fit(&shown, 12.0, 292.0);
            self.txt(&fitted, X0 + 24.0, Y0 + 46.0 + (i as f32) * 31.0 + 18.0, 12.0, white);
        }
    }

    fn paint_traffic(&mut self, base: Transform, ca: f32, th: &Theme) {
        let white = rgba(th.tx, (255.0 * ca) as u8);
        let dim = rgba(th.sub, (255.0 * ca) as u8);
        let down = fmt_rate(self.traffic.down);
        let up = fmt_rate(self.traffic.up);
        self.txt("↓ Unduh", X0 + 16.0, Y0 + 66.0, 12.0, dim);
        self.txt(&down, X0 + 16.0, Y0 + 90.0, 22.0, white);
        self.txt("↑ Unggah", X0 + 186.0, Y0 + 66.0, 12.0, dim);
        self.txt(&up, X0 + 186.0, Y0 + 90.0, 22.0, white);

        let (gx, gy, gw, gh) = (X0 + 14.0, Y0 + 108.0, 312.0f32, 56.0f32);
        if let Some(p) = rounded_rect(gx, gy, gw, gh, 8.0) {
            fill(&mut self.pixmap, &p, rgba(th.btn, (255.0 * ca) as u8), base);
        }
        let hist = self.traffic.hist.clone();
        if hist.len() >= 2 {
            let mut maxv = 1024.0f32;
            for v in hist.iter() {
                if *v > maxv {
                    maxv = *v;
                }
            }
            let mut pts: Vec<Pt> = Vec::new();
            for (i, v) in hist.iter().enumerate() {
                let x = gx + 6.0 + (gw - 12.0) * (i as f32) / 59.0;
                let y = gy + gh - 6.0 - (gh - 12.0) * (*v / maxv);
                pts.push((x, y));
            }
            if let Some(p) = poly_path(&pts, false) {
                stroke(&mut self.pixmap, &p, rgba(th.accent, (240.0 * ca) as u8), 1.8, base);
            }
        }
        self.txt_c("60 detik terakhir (unduh)", CX, Y0 + 180.0, 10.0, dim);
        if !self.cfg.on[Feat::Traffic.idx()] {
            self.txt_c("Addon ini mati. Nyalakan di Addons.", CX, Y0 + 150.0, 11.0, dim);
        }
    }

    fn paint_shelf(&mut self, ca: f32, th: &Theme) {
        let white = rgba(th.tx, (255.0 * ca) as u8);
        let dim = rgba(th.sub, (255.0 * ca) as u8);
        let list = web::shelf_list(&self.web_shared);
        if list.is_empty() {
            self.txt_c("Rak file masih kosong", CX, Y0 + 100.0, 13.0, dim);
            self.txt_c("Tarik file ke pulau ini untuk menambahkan", CX, Y0 + 122.0, 11.0, dim);
            self.txt_c("File di rak bisa diunduh dari HP lewat Sambung HP", CX, Y0 + 140.0, 11.0, dim);
            return;
        }
        for (i, f) in list.iter().enumerate().take(5) {
            let label = format!("{}  ({})", f.name, fmt_size(f.size));
            let fitted = self.fit(&label, 12.0, 250.0);
            self.txt(&fitted, X0 + 24.0, Y0 + 46.0 + (i as f32) * 32.0 + 18.0, 12.0, white);
        }
        if list.len() > 5 {
            let more = format!("+{} file lagi", list.len() - 5);
            self.txt_c(&more, CX, Y0 + 205.0, 10.0, dim);
        }
    }

    fn paint_phone(&mut self, base: Transform, ca: f32, th: &Theme) {
        let white = rgba(th.tx, (255.0 * ca) as u8);
        let dim = rgba(th.sub, (255.0 * ca) as u8);
        let accent = rgba(th.accent, (255.0 * ca) as u8);
        if self.web.is_none() {
            self.txt_c("Kirim file dan teks antara HP dan PC lewat browser", CX, Y0 + 116.0, 12.0, dim);
            self.txt_c("HP dan PC harus memakai Wi-Fi yang sama", CX, Y0 + 138.0, 11.0, dim);
            self.txt_c("Nyalakan hanya di jaringan yang kamu percaya", CX, Y0 + 154.0, 11.0, dim);
            self.txt_c("Windows akan meminta izin Firewall: pilih Izinkan", CX, Y0 + 176.0, 10.0, dim);
            return;
        }
        let port = match &self.web {
            Some(w) => w.port,
            None => 0,
        };
        let (bx, by, bs) = (X0 + 14.0, Y0 + 48.0, 118.0f32);
        if let Some(p) = rounded_rect(bx, by, bs, bs, 8.0) {
            fill(&mut self.pixmap, &p, [255, 255, 255, (255.0 * ca) as u8], base);
        }
        let qr = self.qr.clone();
        match qr {
            Some((n, cells)) => {
                let ms = (bs - 18.0) / (n as f32);
                let mut pb = PathBuilder::new();
                for r in 0..n {
                    for c in 0..n {
                        if cells[r * n + c] {
                            if let Some(rc) = Rect::from_xywh(
                                bx + 9.0 + (c as f32) * ms,
                                by + 9.0 + (r as f32) * ms,
                                ms,
                                ms,
                            ) {
                                pb.push_rect(rc);
                            }
                        }
                    }
                }
                if let Some(p) = pb.finish() {
                    fill(&mut self.pixmap, &p, [0, 0, 0, (255.0 * ca) as u8], base);
                }
            }
            None => {
                self.txt_c("QR tidak tersedia", bx + bs / 2.0, by + bs / 2.0, 10.0, [60, 60, 60, (255.0 * ca) as u8]);
            }
        }
        let tx = X0 + 144.0;
        self.txt("Buka di browser HP:", tx, Y0 + 62.0, 11.0, dim);
        let url = match &self.phone_ip {
            Some(ip) => format!("http://{}:{}", ip, port),
            None => String::from("Tidak terhubung ke jaringan"),
        };
        let fu = self.fit(&url, 12.0, 184.0);
        self.txt(&fu, tx, Y0 + 80.0, 12.0, white);
        self.txt("atau pindai kode QR di kiri", tx, Y0 + 96.0, 10.0, dim);
        self.txt("PIN", tx, Y0 + 114.0, 11.0, dim);
        let pin = web::get_pin(&self.web_shared);
        self.txt(&pin, tx, Y0 + 134.0, 22.0, accent);
        let last = web::last_inbox(&self.web_shared);
        self.txt("Terakhir diterima dari HP:", X0 + 16.0, Y0 + 184.0, 11.0, dim);
        let name = last.unwrap_or_else(|| String::from("-"));
        let nf = self.fit(&name, 12.0, 300.0);
        self.txt(&nf, X0 + 16.0, Y0 + 200.0, 12.0, white);
    }

}
