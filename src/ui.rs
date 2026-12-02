use eframe::egui::{self, Color32, RichText};

pub const BG: Color32 = Color32::from_rgb(14, 8, 22);
pub const CARD: Color32 = Color32::from_rgb(27, 16, 40);
pub const LINE: Color32 = Color32::from_rgb(64, 38, 86);
pub const ACC: Color32 = Color32::from_rgb(255, 107, 74);
pub const BLUE: Color32 = Color32::from_rgb(178, 132, 255);
pub const DIM: Color32 = Color32::from_rgb(158, 138, 178);
pub const RED: Color32 = Color32::from_rgb(255, 120, 120);
pub const INK: Color32 = Color32::from_rgb(238, 230, 244);

pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0_f32, LINE))
        .corner_radius(14.0)
        .inner_margin(16.0)
        .shadow(egui::epaint::Shadow {
            offset: [0, 6],
            blur: 18,
            spread: 0,
            color: Color32::from_black_alpha(70),
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn title(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t).size(14.0).strong().color(INK));
    ui.add_space(6.0);
}

pub fn row(ui: &mut egui::Ui, k: &str, v: &str) {
    ui.horizontal(|ui| {
        ui.label(k);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(RichText::new(v).monospace().color(ACC)).truncate());
        });
    });
    ui.separator();
}

pub fn copy_button(ui: &mut egui::Ui, text: &str) {
    if ui.small_button("Copy").clicked() {
        ui.ctx().copy_text(text.to_string());
    }
}

pub fn field_color(bit: u32) -> Color32 {
    match bit {
        0..=3 => Color32::from_rgb(200, 84, 56),
        4..=5 => Color32::from_rgb(150, 62, 150),
        6..=9 => Color32::from_rgb(56, 120, 108),
        10 => Color32::from_rgb(190, 110, 60),
        _ => Color32::from_rgb(72, 60, 140),
    }
}

pub fn bits_view(ui: &mut egui::Ui, x: u64) {
    let total = ui.available_width();
    let gap = 2.0;
    let cw = ((total - gap * 31.0) / 32.0).max(6.0);
    let ch = 26.0;
    for half in 0..2u32 {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(total, ch), egui::Sense::hover());
        let p = ui.painter();
        for i in 0..32u32 {
            let bit = 63 - (half * 32 + i);
            let r = egui::Rect::from_min_size(
                egui::pos2(rect.left() + i as f32 * (cw + gap), rect.top()),
                egui::vec2(cw, ch),
            );
            p.rect_filled(r, 3.0, field_color(bit));
            let c = if (x >> bit) & 1 == 1 { '1' } else { '0' };
            p.text(r.center(), egui::Align2::CENTER_CENTER, c, egui::FontId::monospace(13.0), Color32::from_gray(235));
        }
        ui.add_space(3.0);
    }
    ui.horizontal_wrapped(|ui| {
        for (n, c) in [("Unique", 11u32), ("Permanent", 10), ("Scope", 6), ("Lifetime", 4), ("Version", 0)] {
            ui.label(RichText::new("■").color(field_color(c)));
            ui.label(RichText::new(n).size(12.0).color(DIM));
        }
    });
}

pub fn stats_bars(ui: &mut egui::Ui, heading: &str, items: &[(String, usize)]) {
    ui.label(RichText::new(heading).size(12.0).color(DIM));
    let max = items.iter().map(|x| x.1).max().unwrap_or(1).max(1) as f32;
    for (n, c) in items {
        ui.horizontal(|ui| {
            ui.add_sized([110.0, 18.0], egui::Label::new(n.as_str()));
            let w = (ui.available_width() - 40.0).max(10.0) * (*c as f32 / max);
            let (r, _) = ui.allocate_exact_size(egui::vec2(w.max(2.0), 14.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 3.0, ACC);
            ui.label(RichText::new(c.to_string()).monospace());
        });
    }
}

#[cfg(windows)]
pub fn pick_file() -> Option<String> {
    rfd::FileDialog::new().pick_file().map(|p| p.to_string_lossy().to_string())
}

#[cfg(not(windows))]
pub fn pick_file() -> Option<String> {
    None
}

pub const HAS_PICKER: bool = cfg!(windows);
