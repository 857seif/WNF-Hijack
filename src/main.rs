mod known;
mod wnf;

use eframe::egui::{self, Color32, RichText};

const BG: Color32 = Color32::from_rgb(11, 14, 20);
const CARD: Color32 = Color32::from_rgb(18, 23, 34);
const LINE: Color32 = Color32::from_rgb(35, 43, 59);
const ACC: Color32 = Color32::from_rgb(70, 224, 192);
const BLUE: Color32 = Color32::from_rgb(110, 168, 255);
const DIM: Color32 = Color32::from_rgb(122, 134, 154);

struct App {
    input: String,
    names_path: String,
    custom: Vec<(String, u64)>,
    status: String,
    history: Vec<u64>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.extreme_bg_color = Color32::from_rgb(8, 10, 15);
        cc.egui_ctx.set_visuals(v);
        Self {
            input: String::from("0x1589012FA3BC0875"),
            names_path: String::new(),
            custom: Vec::new(),
            status: String::new(),
            history: Vec::new(),
        }
    }

    fn name_for(&self, v: u64) -> Option<(String, String)> {
        if let Some(k) = known::lookup(v) {
            return Some((k.name.to_string(), k.source.to_string()));
        }
        self.custom
            .iter()
            .find(|(_, x)| *x == v)
            .map(|(n, _)| (n.clone(), "your names file".to_string()))
    }
}

fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0, LINE))
        .corner_radius(10.0)
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn title(ui: &mut egui::Ui, t: &str) {
    ui.label(RichText::new(t.to_uppercase()).size(12.0).color(DIM));
    ui.add_space(6.0);
}

fn row(ui: &mut egui::Ui, k: &str, v: &str) {
    ui.horizontal(|ui| {
        ui.label(k);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(RichText::new(v).monospace().color(ACC)).truncate());
        });
    });
    ui.separator();
}

fn bit_bar(ui: &mut egui::Ui, d: &wnf::Decoded) {
    let total = ui.available_width();
    let h = 30.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(total, h), egui::Sense::hover());
    let p = ui.painter();
    let parts: [(&str, f32, Color32); 5] = [
        ("Unique · 53", 53.0, Color32::from_rgb(31, 59, 99)),
        ("P", 1.0, Color32::from_rgb(90, 58, 30)),
        ("Scope", 4.0, Color32::from_rgb(39, 77, 63)),
        ("Life", 2.0, Color32::from_rgb(77, 39, 80)),
        ("Ver", 4.0, Color32::from_rgb(75, 75, 30)),
    ];
    let weights = [53.0f32, 3.0, 6.0, 4.0, 5.0];
    let sum: f32 = weights.iter().sum();
    let gap = 3.0;
    let usable = total - gap * 4.0;
    let mut x = rect.left();
    for (i, (label, _, col)) in parts.iter().enumerate() {
        let w = usable * weights[i] / sum;
        let r = egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(w, h));
        p.rect_filled(r, 4.0, *col);
        p.text(r.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::monospace(12.0), Color32::from_gray(220));
        x += w + gap;
    }
    let _ = d;
    ui.horizontal(|ui| {
        ui.label(RichText::new("bit 63").size(11.0).color(DIM));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new("bit 0").size(11.0).color(DIM));
        });
    });
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("WNF").size(19.0).strong().color(ACC));
                ui.label(RichText::new("lens").size(19.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("● offline · static · nothing is executed").size(12.0).color(ACC));
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let parsed = wnf::parse_hex(&self.input);
            egui::ScrollArea::vertical().show(ui, |ui| {
                card(ui, |ui| {
                    title(ui, "State name (64-bit hex)");
                    if ui.button("Load example (WNF_BOOT_DIRTY_SHUTDOWN)").clicked() {
                        self.input = String::from("0x1589012FA3BC0875");
                    }
                    ui.add_space(6.0);
                    let r = ui.add(
                        egui::TextEdit::singleline(&mut self.input)
                            .font(egui::FontId::monospace(28.0))
                            .desired_width(f32::INFINITY),
                    );
                    if r.lost_focus() {
                        if let Some(v) = parsed {
                            if self.history.first() != Some(&v) {
                                self.history.insert(0, v);
                                self.history.truncate(10);
                            }
                        }
                    }
                    ui.add_space(6.0);
                    match parsed {
                        Some(v) => {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("XOR key").size(12.0).color(DIM));
                                ui.label(RichText::new(format!("0x{:016X}", wnf::STATE_KEY)).monospace().size(12.0).color(BLUE));
                                ui.label(RichText::new("=").size(12.0).color(DIM));
                                ui.label(RichText::new(format!("0x{:016X}", v ^ wnf::STATE_KEY)).monospace().size(12.0).color(ACC));
                            });
                        }
                        None => {
                            ui.label(RichText::new("Not a valid hex number (up to 16 hex digits).").color(Color32::from_rgb(255, 120, 120)));
                        }
                    }
                });
                if let Some(v) = parsed {
                    let d = wnf::decode(v);
                    ui.add_space(12.0);
                    card(ui, |ui| {
                        title(ui, "Bit layout (after XOR)");
                        bit_bar(ui, &d);
                    });
                    ui.add_space(12.0);
                    card(ui, |ui| {
                        title(ui, "Decoded fields");
                        row(ui, "Version", &d.version.to_string());
                        row(ui, "Lifetime", &format!("{} · {}", d.lifetime, wnf::lifetime_name(d.lifetime)));
                        row(ui, "Data scope", &format!("{} · {}", d.scope, wnf::scope_name(d.scope)));
                        row(ui, "Permanent data", if d.permanent { "1 · yes" } else { "0 · no" });
                        row(ui, "Unique / sequence", &format!("0x{:X}", d.unique));
                        if d.lifetime == 0 {
                            if let Some(t) = wnf::ascii_tag(&d) {
                                row(ui, "ASCII tag in top bytes", &format!("\"{}\"", t));
                            }
                        }
                    });
                    ui.add_space(12.0);
                    card(ui, |ui| {
                        title(ui, "Known name");
                        match self.name_for(v) {
                            Some((n, s)) => {
                                ui.label(RichText::new(n).monospace().size(20.0).color(ACC));
                                ui.label(RichText::new(format!("Source: {}", s)).size(12.0).color(DIM));
                            }
                            None => {
                                ui.label("Not in the known names list. Only the structure is decoded.");
                            }
                        }
                    });
                    ui.add_space(12.0);
                    card(ui, |ui| {
                        title(ui, "In plain words");
                        ui.label(format!("Lifetime: {}", wnf::lifetime_help(d.lifetime)));
                        ui.add_space(4.0);
                        ui.label(format!("Scope: {}", wnf::scope_help(d.scope)));
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("The meaning of the data stored under a name is shown only when public research documents it.")
                                .color(DIM),
                        );
                    });
                }
                ui.add_space(12.0);
                card(ui, |ui| {
                    title(ui, "Your names file (optional)");
                    ui.label(RichText::new("Text file, one per line: NAME,0xHEX").size(12.0).color(DIM));
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut self.names_path).desired_width(ui.available_width() - 80.0));
                        if ui.button("Load").clicked() {
                            match std::fs::read_to_string(self.names_path.trim()) {
                                Ok(t) => {
                                    self.custom = known::parse_names_file(&t);
                                    self.status = format!("Loaded {} names", self.custom.len());
                                }
                                Err(e) => self.status = format!("Cannot read file: {}", e),
                            }
                        }
                    });
                    if !self.status.is_empty() {
                        ui.label(RichText::new(self.status.clone()).size(12.0).color(DIM));
                    }
                });
                if !self.history.is_empty() {
                    ui.add_space(12.0);
                    let mut pick = None;
                    card(ui, |ui| {
                        title(ui, "Recent");
                        for h in &self.history {
                            let label = match self.name_for(*h) {
                                Some((n, _)) => format!("0x{:016X}  {}", h, n),
                                None => format!("0x{:016X}", h),
                            };
                            if ui.add(egui::Label::new(RichText::new(label).monospace()).sense(egui::Sense::click())).clicked() {
                                pick = Some(*h);
                            }
                        }
                    });
                    if let Some(h) = pick {
                        self.input = format!("0x{:016X}", h);
                    }
                }
            });
        });
    }
}

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 900.0]).with_min_inner_size([520.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native("WNFlens", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
