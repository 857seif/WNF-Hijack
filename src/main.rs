mod hive;
mod inspect;
mod known;
mod online;
mod report;
mod scan;
mod ui;
mod wnf;

use eframe::egui::{self, Color32, RichText};
use std::sync::mpsc::{channel, Receiver};
use ui::*;

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Decoder,
    Builder,
    Batch,
    Names,
    Hive,
    Browse,
    Scan,
    Online,
    Compare,
    Data,
    Guide,
}

struct App {
    tab: Tab,
    input: String,
    names_path: String,
    custom: Vec<(String, u64)>,
    status: String,
    history: Vec<u64>,
    b_version: u8,
    b_life: u8,
    b_scope: u8,
    b_perm: bool,
    b_unique: String,
    batch: String,
    batch_path: String,
    names_filter: String,
    hive_path: String,
    hive_found: Vec<hive::Found>,
    hive_msg: String,
    hive_filter: String,
    hive_sel: Option<(usize, usize)>,
    hive_csv: String,
    hive_info: Vec<(String, String)>,
    net_on: bool,
    net_url: String,
    net_msg: String,
    net_rx: Option<Receiver<Result<String, String>>>,
    notes: Vec<(u64, String)>,
    note_edit: String,
    note_for: Option<u64>,
    cmp_a: String,
    cmp_b: String,
    zoom: f32,
    data_in: String,
    saved: String,
    hive_obj: Option<hive::Hive>,
    br_path: String,
    br_sel: Option<usize>,
    scan_path: String,
    scan_hits: Vec<scan::Hit>,
    scan_msg: String,
    scan_data: Vec<u8>,
    scan_hex: Option<usize>,
    scan_dir: Vec<(String, usize)>,
    scan_known_only: bool,
    batch_dedup: bool,
    add_name: String,
    add_value: String,
    mk_kind: String,
    mk_in: String,
    scan_group: bool,
    scan_pattern: String,
    scan_phits: Vec<usize>,
    br_search: String,
    br_all: Vec<String>,
    hive2_path: String,
    hive2_msg: String,
    hive2_diff: Vec<(String, String, &'static str, String)>,
    arr_kind: usize,
    show_raw_bits: bool,
    batch_tag: String,
    scan_tag: String,
    br_go: String,
    names_mine_only: bool,
    br_hist: Vec<String>,
    bnote_for: Option<u64>,
    bnote_text: String,
    shift_n: u8,
    scan_off: String,
    batch_sort: usize,
    br_wnf_only: bool,
    br_vsearch: String,
    batch_load: String,
    guide_q: String,
    names_sort: usize,
    b_series: u32,
    df_path: String,
    df_off: String,
    df_len: usize,
    dx_key: String,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut v = egui::Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.extreme_bg_color = Color32::from_rgb(8, 4, 12);
        v.hyperlink_color = ACC;
        v.override_text_color = Some(INK);
        v.window_corner_radius = egui::CornerRadius::same(14);
        v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(8);
        v.widgets.inactive.weak_bg_fill = Color32::from_rgb(38, 22, 54);
        v.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
        v.widgets.hovered.weak_bg_fill = Color32::from_rgb(52, 30, 72);
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, ACC);
        v.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
        v.widgets.active.weak_bg_fill = Color32::from_rgb(70, 36, 82);
        v.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, ACC);
        v.widgets.active.corner_radius = egui::CornerRadius::same(8);
        v.selection.bg_fill = Color32::from_rgba_unmultiplied(255, 107, 74, 60);
        v.selection.stroke = egui::Stroke::new(1.0_f32, ACC);
        cc.egui_ctx.set_visuals(v);
        let cli_tab = match std::env::args().nth(1).as_deref() {
            Some("decoder") => Some(Tab::Decoder),
            Some("builder") => Some(Tab::Builder),
            Some("batch") => Some(Tab::Batch),
            Some("names") => Some(Tab::Names),
            Some("hive") => Some(Tab::Hive),
            Some("browse") => Some(Tab::Browse),
            Some("bsearch") => Some(Tab::Browse),
            Some("scan") => Some(Tab::Scan),
            Some("online") => Some(Tab::Online),
            Some("compare") => Some(Tab::Compare),
            Some("guide") => Some(Tab::Guide),
            Some("data") => Some(Tab::Data),
            _ => None,
        };
        let mut app = Self {
            tab: Tab::Decoder,
            input: String::from("0x1589012FA3BC0875"),
            names_path: String::new(),
            custom: Vec::new(),
            status: String::new(),
            history: Vec::new(),
            b_version: 1,
            b_life: 3,
            b_scope: 3,
            b_perm: false,
            b_unique: String::from("1234"),
            batch: String::from("0x1589012FA3BC0875\n0x41c6072ea3bc1875\n0x41C64E6DA32DA085\n0x41c6072ea3bc3075"),
            batch_path: String::from("wnflens_batch.csv"),
            names_filter: String::new(),
            hive_path: match std::env::args().nth(1).as_deref() {
                Some("hive") | Some("browse") | Some("bsearch") => std::env::args().nth(2).unwrap_or_default(),
                _ => String::new(),
            },
            hive_found: Vec::new(),
            hive_msg: String::new(),
            hive_filter: String::new(),
            hive_sel: Some((0, 0)),
            hive_csv: String::from("wnflens_hive.csv"),
            hive_info: Vec::new(),
            net_on: false,
            net_url: String::new(),
            net_msg: String::new(),
            net_rx: None,
            notes: Vec::new(),
            note_edit: String::new(),
            note_for: None,
            zoom: 1.0,
            saved: String::new(),
            hive_obj: None,
            br_path: String::new(),
            br_sel: None,
            scan_path: String::new(),
            scan_hits: Vec::new(),
            scan_msg: String::new(),
            scan_data: Vec::new(),
            scan_hex: None,
            scan_dir: Vec::new(),
            scan_known_only: false,
            batch_dedup: false,
            add_name: String::new(),
            add_value: String::new(),
            mk_kind: String::from("u32 (LE)"),
            mk_in: String::new(),
            scan_group: false,
            scan_pattern: String::new(),
            scan_phits: Vec::new(),
            br_search: String::new(),
            br_all: Vec::new(),
            hive2_path: String::new(),
            hive2_msg: String::new(),
            hive2_diff: Vec::new(),
            arr_kind: 0,
            show_raw_bits: false,
            batch_tag: String::new(),
            scan_tag: String::new(),
            br_go: String::new(),
            names_mine_only: false,
            br_hist: Vec::new(),
            bnote_for: None,
            bnote_text: String::new(),
            shift_n: 1,
            scan_off: String::new(),
            data_in: String::from("00 80 3E D5 DE B1 D9 01 01 00 00 00"),
            cmp_a: String::from("0x41C6072EA3BC1875"),
            cmp_b: String::from("0x41C6072EA3BC2875"),
            batch_sort: 0,
            br_wnf_only: false,
            br_vsearch: String::new(),
            batch_load: String::new(),
            guide_q: String::new(),
            names_sort: 0,
            b_series: 8,
            df_path: String::new(),
            df_off: String::from("0x0"),
            df_len: 64,
            dx_key: String::new(),
        };
        app.load_settings(&cc.egui_ctx);
        let saved_sel = app.br_sel;
        if let (Some("scan"), Some(p)) = (std::env::args().nth(1).as_deref(), std::env::args().nth(2)) {
            app.scan_path = p;
            app.run_scan();
            if let Some(off) = std::env::args().nth(3).and_then(|a| usize::from_str_radix(a.trim_start_matches("0x"), 16).ok()) {
                if app.scan_hits.iter().any(|h| h.offset == off) {
                    app.scan_hex = Some(off);
                }
            }
            if let Some(pat) = std::env::args().nth(4) {
                app.scan_pattern = pat;
                app.scan_phits = pattern_hits(&app.scan_data, &app.scan_pattern);
            }
        }
        if let Some(t) = cli_tab {
            app.tab = t;
        }
        if let (Some("decoder"), Some(x)) = (std::env::args().nth(1).as_deref(), std::env::args().nth(2)) {
            app.input = x;
        }
        app.load_local();
        if let Some(p) = std::env::args().nth(1) {
            if std::path::Path::new(&p).is_file() {
                app.handle_path(&p);
            }
        }
        if !app.hive_path.is_empty() {
            app.open_hive();
            if app.br_sel.is_none() {
                app.br_sel = saved_sel;
            }
            if std::env::args().nth(1).as_deref() == Some("bsearch") {
                if let Some(q) = std::env::args().nth(3) {
                    app.br_search = q;
                }
            }
            if std::env::args().nth(1).as_deref() == Some("browse") {
                if let Some(p) = std::env::args().nth(3) {
                    if !p.is_empty() {
                        app.br_hist.push(String::new());
                    }
                    app.br_path = p;
                }
            }
            if let Some(p) = std::env::args().nth(4) {
                if let Ok(h2) = std::fs::read(&p).map_err(|e| e.to_string()).and_then(hive::Hive::open) {
                    app.hive2_path = p;
                    app.hive2_diff = hive::diff_detail(&app.hive_found, &h2.scan());
                    app.hive2_msg = format!("{} difference(s)", app.hive2_diff.len());
                }
            }
        }
        app
    }

    fn desc_for(&self, v: u64) -> &'static str {
        known::lookup(v).map(|k| k.desc).unwrap_or("")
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

    fn decoder_ui(&mut self, ui: &mut egui::Ui) {
        let flex = wnf::parse_flexible(&self.input);
        let parsed = flex.map(|x| x.0);
        card(ui, |ui| {
            title(ui, "State name (64-bit hex, or 8 bytes as seen in memory)");
            ui.horizontal(|ui| {
                if ui.button("Load example").clicked() {
                    self.input = String::from("0x1589012FA3BC0875");
                }
                if let Some(v) = parsed {
                    copy_button(ui, &format!("0x{:016X}", v));
                }
                let (bvals, _) = self.batch_parse();
                if bvals.len() > 1 {
                    let pos = parsed.and_then(|v| bvals.iter().position(|x| *x == v));
                    if ui.button("Prev in Batch").clicked() {
                        if let Some(i) = pos {
                            let j = if i == 0 { bvals.len() - 1 } else { i - 1 };
                            self.input = format!("0x{:016X}", bvals[j]);
                        }
                    }
                    if ui.button("Next in Batch").clicked() {
                        if let Some(i) = pos {
                            self.input = format!("0x{:016X}", bvals[(i + 1) % bvals.len()]);
                        }
                    }
                    if let Some(i) = pos {
                        ui.label(RichText::new(format!("{} of {}", i + 1, bvals.len())).size(12.0).color(DIM));
                    }
                }
            });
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
            ui.label(RichText::new("Accepts hex (0x...), decimal (dec:...), or 8 space-separated byte pairs.").size(12.0).color(DIM));
            if !self.history.is_empty() {
                ui.add_space(4.0);
                let hist = self.history.clone();
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Recent:").size(12.0).color(DIM));
                    for h in hist.iter().take(8) {
                        if ui.small_button(format!("0x{:016X}", h)).clicked() {
                            self.input = format!("0x{:016X}", h);
                        }
                    }
                });
            }
            ui.add_space(6.0);
            match parsed {
                Some(v) => {
                    if flex.map(|x| x.1).unwrap_or(false) {
                        ui.label(RichText::new(format!("Read as 8 little-endian bytes: 0x{:016X}", v)).size(12.0).color(BLUE));
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("XOR key").size(12.0).color(DIM));
                        ui.label(RichText::new(format!("0x{:016X}", wnf::STATE_KEY)).monospace().size(12.0).color(BLUE));
                        ui.label(RichText::new("=").size(12.0).color(DIM));
                        ui.label(RichText::new(format!("0x{:016X}", v ^ wnf::STATE_KEY)).monospace().size(12.0).color(ACC));
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Decimal").size(12.0).color(DIM));
                        ui.label(RichText::new(format!("{}", v)).monospace().size(12.0).color(BLUE));
                    });
                }
                None => {
                    ui.label(RichText::new("Not a valid hex number (up to 16 hex digits), decimal (dec:...), or 8 byte pairs.").color(RED));
                }
            }
        });
        if let Some(v) = parsed {
            let d = wnf::decode(v);
            ui.add_space(12.0);
            card(ui, |ui| {
                title(ui, "64 bits after XOR");
                bits_view(ui, d.xored);
                ui.add_space(6.0);
                ui.checkbox(&mut self.show_raw_bits, "Also show the 64 bits before XOR (as seen in memory)");
                if self.show_raw_bits {
                    ui.add_space(6.0);
                    ui.label(RichText::new("Before XOR, highest bit first:").size(12.0).color(DIM));
                    bits_view(ui, v);
                }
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
                row(ui, "Registry location", wnf::registry_path(d.lifetime));
                let paths = wnf::registry_paths(d.lifetime);
                for p in paths.iter().filter(|p| **p != wnf::registry_path(d.lifetime)) {
                    row(ui, "  also seen at", p);
                }
                row(ui, "Set bits (after XOR)", &d.xored.count_ones().to_string());
                let le: Vec<String> = v.to_le_bytes().iter().map(|b| format!("{:02X}", b)).collect();
                row(ui, "Bytes in memory (LE)", &le.join(" "));
                ui.horizontal(|ui| {
                    if ui.button("Open in Builder").clicked() {
                        self.b_version = d.version;
                        self.b_life = d.lifetime;
                        self.b_scope = d.scope;
                        self.b_perm = d.permanent;
                        self.b_unique = format!("{:X}", d.unique);
                        self.tab = Tab::Builder;
                    }
                    if ui.button("Copy bytes (LE)").clicked() {
                        let s = v.to_le_bytes().iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ");
                        ui.ctx().copy_text(s);
                        self.status = String::from("Bytes copied");
                    }
                    if ui.button("Copy as JSON").clicked() {
                        let name = self.name_for(v).map(|x| x.0).unwrap_or_default();
                        let j = format!(
                            "{{\"state_name\":\"0x{:016X}\",\"decimal\":\"{}\",\"version\":{},\"lifetime\":\"{}\",\"scope\":\"{}\",\"permanent\":{},\"unique\":\"0x{:X}\",\"known_name\":\"{}\"}}",
                            v,
                            v,
                            d.version,
                            wnf::lifetime_name(d.lifetime),
                            wnf::scope_name(d.scope),
                            d.permanent,
                            d.unique,
                            name
                        );
                        ui.ctx().copy_text(j);
                        self.status = String::from("JSON copied");
                    }
                    if ui.button("Copy summary line").clicked() {
                        let name = self.name_for(v).map(|x| x.0).unwrap_or_else(|| String::from("unknown"));
                        ui.ctx().copy_text(format!(
                            "0x{:016X} = {} | version {}, {}, {}, unique 0x{:X}",
                            v,
                            name,
                            d.version,
                            wnf::lifetime_name(d.lifetime),
                            wnf::scope_name(d.scope),
                            d.unique
                        ));
                        self.status = String::from("Summary line copied");
                    }
                    let note = self.notes.iter().find(|(x, _)| *x == v).map(|x| x.1.clone());
                    let md = report::single(v, self.name_for(v), note.as_deref());
                    if ui.button("Copy as Markdown").clicked() {
                        ui.ctx().copy_text(md.clone());
                        self.status = String::from("Report copied");
                    }
                    if ui.button("Save report").clicked() {
                        let p = format!("wnf_{:016X}.md", v);
                        self.status = match std::fs::write(&p, md) {
                            Ok(_) => format!("Saved {}", p),
                            Err(e) => format!("Cannot save: {}", e),
                        };
                    }
                });
            });
            ui.add_space(12.0);
            card(ui, |ui| {
                title(ui, "Known name");
                match self.name_for(v) {
                    Some((n, s)) => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(n.clone()).monospace().size(20.0).color(ACC));
                            copy_button(ui, &n);
                        });
                        let desc = self.desc_for(v);
                        if !desc.is_empty() {
                            ui.label(desc);
                        }
                        ui.label(RichText::new(format!("Source: {}", s)).size(12.0).color(DIM));
                    }
                    None => {
                        ui.label("Not in the known names list. Only the structure is decoded.");
                    }
                }
            });
            ui.add_space(12.0);
            if self.name_for(v).is_none() {
                let mut dist: Vec<(u32, String, u64)> = known::KNOWN
                    .iter()
                    .map(|k| ((v ^ k.value).count_ones(), k.name.to_string(), k.value))
                    .collect();
                for (n, x) in &self.custom {
                    dist.push(((v ^ *x).count_ones(), n.clone(), *x));
                }
                dist.retain(|x| x.0 > 0);
                dist.sort_by_key(|x| x.0);
                dist.truncate(3);
                if !dist.is_empty() {
                    let mut close_pick = None;
                    card(ui, |ui| {
                        title(ui, "Closest known names by bit distance");
                        ui.label(RichText::new("Bits that differ from each known name. A small distance can mean a typo or a related name; it does not prove any relationship.").size(12.0).color(DIM));
                        ui.add_space(6.0);
                        for (dist_n, n, x) in &dist {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("{} bit(s)", dist_n)).monospace().color(BLUE));
                                if ui.add(egui::Label::new(RichText::new(n).monospace().color(ACC)).sense(egui::Sense::click())).clicked() {
                                    close_pick = Some(*x);
                                }
                            });
                        }
                    });
                    if let Some(x) = close_pick {
                        self.input = format!("0x{:016X}", x);
                    }
                }
            }
            ui.add_space(12.0);
            {
                let key = (d.xored >> 32) as u32;
                let bytes = key.to_le_bytes();
                let label: String = bytes.iter().take_while(|b| b.is_ascii_graphic()).map(|b| *b as char).collect();
                let label = if label.is_empty() { format!("0x{:08X}", key) } else { label };
                let family: Vec<(String, u64)> = known::KNOWN
                    .iter()
                    .filter(|k| k.value != v)
                    .filter(|k| ((wnf::decode(k.value).xored >> 32) as u32) == key)
                    .map(|k| (k.name.to_string(), k.value))
                    .collect();
                if !family.is_empty() {
                    let mut fam_pick = None;
                    let mut fam_batch = false;
                    card(ui, |ui| {
                        title(ui, &format!("Tag {} in the known list ({})", label, family.len()));
                        ui.horizontal_wrapped(|ui| {
                            for (n, x) in &family {
                                if ui.small_button(n).clicked() {
                                    fam_pick = Some(*x);
                                }
                            }
                        });
                        ui.add_space(6.0);
                        if ui.button("Load family into Batch").clicked() {
                            fam_batch = true;
                        }
                    });
                    if fam_batch {
                        let mut added = 0usize;
                        for (_, x) in &family {
                            let s = format!("0x{:016X}", x);
                            if !self.batch.contains(&s) {
                                if !self.batch.is_empty() {
                                    self.batch.push('\n');
                                }
                                self.batch.push_str(&s);
                                added += 1;
                            }
                        }
                        self.status = format!("Added {} family value(s) to Batch.", added);
                    }
                    if let Some(x) = fam_pick {
                        self.input = format!("0x{:016X}", x);
                    }
                    ui.add_space(12.0);
                }
            }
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
            ui.add_space(12.0);
            let mut var_pick = None;
            card(ui, |ui| {
                title(ui, "Same version and sequence, other lifetimes and scopes");
                ui.label(RichText::new("Purely the documented encoding; whether Windows uses any of these is not claimed.").size(12.0).color(DIM));
                ui.add_space(6.0);
                egui::Grid::new("vars").striped(true).spacing([16.0, 6.0]).show(ui, |ui| {
                    for h in ["Lifetime", "Scope", "State name"] {
                        ui.label(RichText::new(h).size(12.0).color(DIM));
                    }
                    ui.end_row();
                    let combos: Vec<(u8, u8)> = (0..6u8)
                        .filter(|s| *s != d.scope)
                        .map(|s| (d.lifetime, s))
                        .chain((0..4u8).filter(|l| *l != d.lifetime).map(|l| (l, d.scope)))
                        .collect();
                    for (life, scope) in combos {
                        let raw = wnf::encode(d.version, life, scope, d.permanent, d.unique);
                        ui.label(wnf::lifetime_name(life));
                        ui.label(wnf::scope_name(scope));
                        if ui.add(egui::Label::new(RichText::new(format!("0x{:016X}", raw)).monospace().color(ACC)).sense(egui::Sense::click())).clicked() {
                            var_pick = Some(raw);
                        }
                        ui.end_row();
                    }
                });
            });
            if let Some(x) = var_pick {
                self.input = format!("0x{:016X}", x);
            }
        }
        if let Some(v) = parsed {
            ui.add_space(12.0);
            card(ui, |ui| {
                title(ui, "Your note (saved in wnflens_notes.txt)");
                let cur = self.notes.iter().position(|(x, _)| *x == v);
                if self.note_for != Some(v) {
                    self.note_edit = cur.map(|i| self.notes[i].1.clone()).unwrap_or_default();
                    self.note_for = Some(v);
                }
                ui.add(egui::TextEdit::singleline(&mut self.note_edit).desired_width(f32::INFINITY));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Save note").clicked() {
                        match cur {
                            Some(i) => self.notes[i].1 = self.note_edit.clone(),
                            None => self.notes.push((v, self.note_edit.clone())),
                        }
                        self.save_notes();
                    }
                    if cur.is_some() && ui.button("Delete note").clicked() {
                        self.notes.retain(|(x, _)| *x != v);
                        self.note_edit.clear();
                        self.save_notes();
                    }
                });
            });
        }
        ui.add_space(12.0);
        card(ui, |ui| {
            title(ui, "Your names file (optional)");
            ui.label(RichText::new("Text file, one per line: NAME,0xHEX").size(12.0).color(DIM));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.names_path).desired_width(ui.available_width() - 170.0));
                if HAS_PICKER && ui.button("Browse...").clicked() {
                    if let Some(p) = pick_file() {
                        self.names_path = p;
                    }
                }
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
    }

    fn handle_path(&mut self, path: &str) {
        let Ok(bytes) = std::fs::read(path) else {
            self.status = format!("Cannot read {}", path);
            return;
        };
        if bytes.starts_with(b"regf") {
            self.hive_path = path.to_string();
            self.open_hive();
            self.tab = Tab::Hive;
            return;
        }
        let text = String::from_utf8_lossy(&bytes).to_string();
        let names = known::parse_names_file(&text);
        if !names.is_empty() {
            self.status = format!("Loaded {} names from {}", names.len(), path);
            self.custom = names;
            self.tab = Tab::Names;
            return;
        }
        self.batch = text;
        self.tab = Tab::Batch;
    }

    fn data_ui(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            title(ui, "Make bytes from a value");
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("mk")
                    .selected_text(self.mk_kind.clone())
                    .show_ui(ui, |ui| {
                        for k in ["u32 (LE)", "u64 (LE)", "ASCII text", "UTF-16LE text"] {
                            ui.selectable_value(&mut self.mk_kind, k.to_string(), k);
                        }
                    });
                ui.add(egui::TextEdit::singleline(&mut self.mk_in).hint_text("value").desired_width(280.0));
                if ui.button("Make").clicked() {
                    let out: Option<Vec<u8>> = match self.mk_kind.as_str() {
                        "u32 (LE)" => self.mk_in.trim().parse::<u32>().ok().map(|x| x.to_le_bytes().to_vec()),
                        "u64 (LE)" => self.mk_in.trim().parse::<u64>().ok().map(|x| x.to_le_bytes().to_vec()),
                        "ASCII text" => Some(self.mk_in.bytes().collect()),
                        _ => Some(self.mk_in.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()),
                    };
                    match out {
                        Some(b) => {
                            self.data_in = b.iter().map(|x| format!("{:02X}", x)).collect::<Vec<_>>().join(" ");
                            self.status = format!("Made {} byte(s).", b.len());
                        }
                        None => self.status = String::from("Enter a number that fits the chosen type."),
                    }
                }
            });
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            title(ui, "State data bytes (hex)");
            ui.horizontal(|ui| {
                ui.label(RichText::new("From file:").size(12.0).color(DIM));
                ui.add(egui::TextEdit::singleline(&mut self.df_path).desired_width(240.0));
                ui.label(RichText::new("offset").size(12.0).color(DIM));
                ui.add(egui::TextEdit::singleline(&mut self.df_off).desired_width(90.0));
                ui.label(RichText::new("bytes").size(12.0).color(DIM));
                ui.add(egui::DragValue::new(&mut self.df_len).range(1..=4096));
                if ui.button("Load").clicked() {
                    let off = usize::from_str_radix(self.df_off.trim().trim_start_matches("0x"), 16)
                        .or_else(|_| self.df_off.trim().parse::<usize>());
                    match (std::fs::read(self.df_path.trim()), off) {
                        (Ok(data), Ok(o)) if o < data.len() => {
                            let e = (o + self.df_len).min(data.len());
                            self.data_in = data[o..e].iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ");
                            self.status = format!("Loaded {} byte(s) from offset 0x{:X}.", e - o, o);
                        }
                        (Ok(_), Ok(_)) => self.status = String::from("Offset is past the end of the file."),
                        (Ok(_), Err(_)) => self.status = String::from("Offset must be a number (hex with 0x, or decimal)."),
                        (Err(e), _) => self.status = format!("Cannot read file: {}", e),
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.small_button("Reverse byte order").clicked() {
                    if let Some(mut b) = inspect::parse_bytes(&self.data_in) {
                        b.reverse();
                        self.data_in = b.iter().map(|x| format!("{:02X}", x)).collect::<Vec<_>>().join(" ");
                        self.status = String::from("Bytes reversed.");
                    } else {
                        self.status = String::from("Enter an even number of hex digits first.");
                    }
                }
                if ui.small_button("Clear").clicked() {
                    self.data_in.clear();
                }
                ui.label(RichText::new("shift").size(12.0).color(DIM));
                ui.add(egui::DragValue::new(&mut self.shift_n).range(1..=7));
                if ui.small_button("<< bits").clicked() {
                    if let Some(b) = inspect::parse_bytes(&self.data_in) {
                        let o = inspect::shift_bits(&b, self.shift_n, true);
                        self.data_in = o.iter().map(|x| format!("{:02X}", x)).collect::<Vec<_>>().join(" ");
                        self.status = format!("Shifted left by {} bit(s).", self.shift_n);
                    } else {
                        self.status = String::from("Enter an even number of hex digits first.");
                    }
                }
                if ui.small_button(">> bits").clicked() {
                    if let Some(b) = inspect::parse_bytes(&self.data_in) {
                        let o = inspect::shift_bits(&b, self.shift_n, false);
                        self.data_in = o.iter().map(|x| format!("{:02X}", x)).collect::<Vec<_>>().join(" ");
                        self.status = format!("Shifted right by {} bit(s).", self.shift_n);
                    } else {
                        self.status = String::from("Enter an even number of hex digits first.");
                    }
                }
                if ui.small_button("From Base64").clicked() {
                    match inspect::base64_decode(&self.data_in) {
                        Some(b) => {
                            self.data_in = b.iter().map(|x| format!("{:02X}", x)).collect::<Vec<_>>().join(" ");
                            self.status = format!("Decoded {} byte(s) from Base64.", b.len());
                        }
                        None => self.status = String::from("The text is not valid Base64."),
                    }
                }
                if ui.small_button("To Base64").clicked() {
                    match inspect::parse_bytes(&self.data_in) {
                        Some(b) => {
                            self.data_in = inspect::base64_encode(&b);
                            self.status = String::from("Encoded as Base64. Use From Base64 to switch back.");
                        }
                        None => self.status = String::from("Enter an even number of hex digits first."),
                    }
                }
                ui.label(RichText::new("XOR key (hex):").size(12.0).color(DIM));
                ui.add(egui::TextEdit::singleline(&mut self.dx_key).hint_text("A3").desired_width(70.0));
                if ui.small_button("Apply XOR").clicked() {
                    match (inspect::parse_bytes(&self.data_in), inspect::parse_bytes(&self.dx_key)) {
                        (Some(mut b), Some(k)) if !k.is_empty() => {
                            for (i, x) in b.iter_mut().enumerate() {
                                *x ^= k[i % k.len()];
                            }
                            self.data_in = b.iter().map(|x| format!("{:02X}", x)).collect::<Vec<_>>().join(" ");
                            self.status = format!("XORed with {} byte key.", k.len());
                        }
                        _ => self.status = String::from("Enter hex bytes and a hex key first."),
                    }
                }
            });
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::multiline(&mut self.data_in)
                    .font(egui::FontId::monospace(16.0))
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            title(ui, "Possible readings (no meaning is guessed)");
            match inspect::parse_bytes(&self.data_in) {
                Some(b) => {
                    interpretation_rows(ui, &b);
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let text = || {
                            inspect::interpret(&b)
                                .iter()
                                .map(|(k, v)| format!("{}: {}", k, v))
                                .collect::<Vec<_>>()
                                .join("\n")
                        };
                        if ui.button("Copy readings").clicked() {
                            ui.ctx().copy_text(text());
                            self.status = String::from("Readings copied");
                        }
                        if ui.button("Save readings").clicked() {
                            self.status = match std::fs::write("wnf_readings.txt", text()) {
                                Ok(_) => String::from("Saved wnf_readings.txt"),
                                Err(e) => format!("Cannot save: {}", e),
                            };
                        }
                    });
                }
                None => {
                    ui.label(RichText::new("Enter an even number of hex digits.").color(RED));
                }
            }
        });
        if let Some(b) = inspect::parse_bytes(&self.data_in) {
            if !b.is_empty() {
                ui.add_space(12.0);
                card(ui, |ui| {
                    title(ui, "Byte statistics");
                    let n = b.len();
                    let zeros = b.iter().filter(|x| **x == 0).count();
                    row(ui, "Length", &format!("{} bytes", n));
                    row(ui, "Zero bytes", &format!("{} ({:.0}%)", zeros, zeros as f64 * 100.0 / n as f64));
                    row(ui, "Distinct byte values", &inspect::distinct(&b).to_string());
                    row(ui, "Shannon entropy", &format!("{:.2} bits per byte (8.00 is the maximum)", inspect::entropy(&b)));
                    ui.label(RichText::new("Near 8 suggests compressed or encrypted data; low values suggest plain numbers or text. Purely byte math, no meaning is guessed.").size(12.0).color(DIM));
                });
            }
        }
        if let Some(b) = inspect::parse_bytes(&self.data_in) {
            if b.len() >= 4 {
                ui.add_space(12.0);
                card(ui, |ui| {
                    title(ui, "Read as an array of numbers");
                    let kinds = ["u16 (LE)", "u32 (LE)", "i32 (LE)", "u64 (LE)", "f64 (LE)"];
                    egui::ComboBox::from_id_salt("arrk")
                        .selected_text(kinds[self.arr_kind])
                        .show_ui(ui, |ui| {
                            for (i, k) in kinds.iter().enumerate() {
                                ui.selectable_value(&mut self.arr_kind, i, *k);
                            }
                        });
                    ui.add_space(6.0);
                    let width = [2usize, 4, 4, 8, 8][self.arr_kind];
                    let chunks: Vec<&[u8]> = b.chunks(width).take(32).collect();
                    egui::Grid::new("arrg").striped(true).num_columns(4).spacing([18.0, 4.0]).show(ui, |ui| {
                        for (i, c) in chunks.iter().enumerate() {
                            if c.len() < width {
                                continue;
                            }
                            let s = match self.arr_kind {
                                0 => format!("{}", u16::from_le_bytes((*c).try_into().unwrap())),
                                1 => format!("{}", u32::from_le_bytes((*c).try_into().unwrap())),
                                2 => format!("{}", i32::from_le_bytes((*c).try_into().unwrap())),
                                3 => format!("{}", u64::from_le_bytes((*c).try_into().unwrap())),
                                _ => format!("{:?}", f64::from_le_bytes((*c).try_into().unwrap())),
                            };
                            ui.label(RichText::new(format!("[{}]", i)).size(12.0).color(DIM));
                            ui.label(RichText::new(s).monospace());
                            if i % 2 == 1 {
                                ui.end_row();
                            }
                        }
                    });
                    if b.len() / width > 32 {
                        ui.label(RichText::new("Showing the first 32 elements.").size(12.0).color(DIM));
                    }
                });
            }
        }
        if let Some(b) = inspect::parse_bytes(&self.data_in) {
            if b.len() == 8 {
                let v = u64::from_le_bytes(b[..8].try_into().unwrap());
                let d = wnf::decode(v);
                ui.add_space(12.0);
                card(ui, |ui| {
                    title(ui, "These 8 bytes read as a state name");
                    row(ui, "State name", &format!("0x{:016X}", v));
                    row(ui, "Version", &d.version.to_string());
                    row(ui, "Lifetime", &format!("{} · {}", d.lifetime, wnf::lifetime_name(d.lifetime)));
                    row(ui, "Data scope", &format!("{} · {}", d.scope, wnf::scope_name(d.scope)));
                    row(ui, "Permanent data", if d.permanent { "1 · yes" } else { "0 · no" });
                    row(ui, "Unique / sequence", &format!("0x{:X}", d.unique));
                    match self.name_for(v) {
                        Some((n, s)) => row(ui, "Known name", &format!("{}  ({})", n, s)),
                        None => row(ui, "Known name", "-"),
                    }
                    ui.add_space(6.0);
                    if ui.button("Open in Decoder").clicked() {
                        self.input = format!("0x{:016X}", v);
                        self.tab = Tab::Decoder;
                    }
                });
            }
        }
    }

    fn browse_ui(&mut self, ui: &mut egui::Ui) {
        let Some(h) = &self.hive_obj else {
            card(ui, |ui| {
                title(ui, "Browser");
                ui.label("Open a hive in the Registry hive tab, or drop a hive file on the window.");
            });
            return;
        };
        let path = self.br_path.clone();
        let Some((subs, vals)) = h.browse(&path) else {
            self.br_path.clear();
            return;
        };
        let root = h.root_name();
        let mut go: Option<String> = None;
        let mut back = false;
        card(ui, |ui| {
            title(ui, "Search keys");
            ui.add(egui::TextEdit::singleline(&mut self.br_search).hint_text("part of a key path").desired_width(f32::INFINITY));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.br_wnf_only, "WNF storage keys only");
                if self.br_wnf_only {
                    let n = self.br_all.iter().filter(|p| wnf::is_wnf_path(p)).count();
                    ui.label(RichText::new(format!("{} WNF storage key(s) in this hive", n)).size(12.0).color(DIM));
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Go to key:").size(12.0).color(DIM));
                ui.add(egui::TextEdit::singleline(&mut self.br_go).hint_text("full key path").desired_width(320.0));
                if ui.small_button("Go").clicked() {
                    let want = self.br_go.trim().trim_matches('\\').to_lowercase();
                    match self.br_all.iter().find(|p| p.trim_matches('\\').to_lowercase() == want) {
                        Some(p) => {
                            let p = p.clone();
                            go = Some(p);
                        }
                        None => self.status = String::from("That key path is not in this hive."),
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Value name:").size(12.0).color(DIM));
                ui.add(egui::TextEdit::singleline(&mut self.br_vsearch).hint_text("search value names, for example 1589012FA3BC0875").desired_width(360.0));
                if ui.small_button("Save key list").clicked() {
                    let t = self.br_all.join("\n");
                    self.status = match std::fs::write("wnflens_keys.txt", t) {
                        Ok(_) => format!("Saved {} key path(s) to wnflens_keys.txt", self.br_all.len()),
                        Err(e) => format!("Cannot save: {}", e),
                    };
                }
            });
            let q = self.br_search.trim().to_lowercase();
            let wnf = self.br_wnf_only;
            let matches = |p: &&String| {
                let l = p.to_lowercase();
                (!wnf || wnf::is_wnf_path(p)) && (wnf || q.len() >= 2) && (q.is_empty() || (q.len() >= 2 && l.contains(&q)))
            };
            if q.len() >= 2 || self.br_wnf_only {
                let mut shown = 0usize;
                let total = self.br_all.iter().filter(matches).count();
                ui.horizontal_wrapped(|ui| {
                    for p in self.br_all.iter().filter(matches).take(50) {
                        if ui.small_button(p).clicked() {
                            go = Some(p.clone());
                        }
                        shown += 1;
                    }
                });
                if total > shown {
                    ui.label(RichText::new(format!("Showing {} of {} matches", shown, total)).size(12.0).color(DIM));
                }
            }
        });
        ui.add_space(12.0);
        let vq = self.br_vsearch.trim().to_lowercase();
        if vq.len() >= 2 {
            let mut hits: Vec<(String, String)> = Vec::new();
            for p in self.br_all.iter().take(2000) {
                if let Some((_, vals)) = h.browse(p) {
                    for v in vals {
                        let nm = if v.name.is_empty() { "(Default)".to_string() } else { v.name };
                        if nm.to_lowercase().contains(&vq) {
                            hits.push((p.clone(), nm));
                        }
                    }
                }
                if hits.len() >= 100 {
                    break;
                }
            }
            ui.add_space(0.0);
            card(ui, |ui| {
                title(ui, &format!("Value search: {} match(es)", hits.len()));
                ui.label(RichText::new("Searches value names in the first 2000 keys.").size(12.0).color(DIM));
                ui.horizontal_wrapped(|ui| {
                    for (p, n) in &hits {
                        if ui.small_button(format!("{}  in  {}", n, p)).clicked() {
                            go = Some(p.clone());
                        }
                    }
                });
            });
            ui.add_space(12.0);
        }
        card(ui, |ui| {
            title(ui, "Path");
            ui.horizontal_wrapped(|ui| {
                if !self.br_hist.is_empty() && ui.small_button("Back").clicked() {
                    back = true;
                }
                if !path.is_empty() && ui.small_button("Up").clicked() {
                    let p: Vec<&str> = path.split('\\').filter(|p| !p.is_empty()).collect();
                    go = Some(p[..p.len().saturating_sub(1)].join("\\"));
                }
                if ui.small_button(if root.is_empty() { "root" } else { root.as_str() }).clicked() {
                    go = Some(String::new());
                }
                let mut acc = String::new();
                for part in path.split('\\').filter(|p| !p.is_empty()) {
                    if !acc.is_empty() {
                        acc.push('\\');
                    }
                    acc.push_str(part);
                    ui.label(RichText::new("\\").color(DIM));
                    if ui.small_button(part).clicked() {
                        go = Some(acc.clone());
                    }
                }
            });
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            title(ui, &format!("Subkeys ({})", subs.len()));
            if subs.is_empty() {
                ui.label(RichText::new("No subkeys").color(DIM));
            }
            ui.horizontal_wrapped(|ui| {
                for s in subs.iter().take(300) {
                    if ui.button(s).clicked() {
                        go = Some(if path.is_empty() { s.clone() } else { format!("{}\\{}", path, s) });
                    }
                }
            });
            if subs.len() > 300 {
                ui.label(RichText::new(format!("Showing the first 300 of {}", subs.len())).size(12.0).color(DIM));
            }
        });
        ui.add_space(12.0);
        let mut sel = self.br_sel;
        card(ui, |ui| {
            title(ui, &format!("Values ({})", vals.len()));
            egui::Grid::new("brv").striped(true).spacing([14.0, 6.0]).show(ui, |ui| {
                for hd in ["Name", "Type", "Size", "Preview"] {
                    ui.label(RichText::new(hd).size(12.0).color(DIM));
                }
                ui.end_row();
                for (i, v) in vals.iter().enumerate().take(500) {
                    let nm = if v.name.is_empty() { "(Default)".to_string() } else { v.name.clone() };
                    if ui.selectable_label(sel == Some(i), RichText::new(nm).monospace().color(ACC)).clicked() {
                        sel = Some(i);
                    }
                    ui.label(hive::kind_name(v.kind));
                    ui.label(v.size.to_string());
                    let prev = match v.kind {
                        1 | 2 => hive::utf16_text(&v.data),
                        7 => hive::multi_text(&v.data),
                        4 if v.data.len() >= 4 => u32::from_le_bytes([v.data[0], v.data[1], v.data[2], v.data[3]]).to_string(),
                        _ => v.data.iter().take(12).map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" "),
                    };
                    let prev: String = prev.chars().take(60).collect();
                    ui.label(RichText::new(prev).monospace().size(12.0));
                    ui.end_row();
                }
            });
            if !vals.is_empty() && ui.small_button("Save values as CSV").clicked() {
                let mut out = String::from("name,kind,size,data_hex\n");
                for v in vals.iter().take(4000) {
                    let nm = if v.name.is_empty() { "(Default)".to_string() } else { v.name.replace(',', " ") };
                    let hx: String = v.data.iter().take(64).map(|b| format!("{:02X}", b)).collect();
                    out.push_str(&format!("{},{},{},{}\n", nm, hive::kind_name(v.kind), v.size, hx));
                }
                self.status = match std::fs::write("wnflens_values.csv", out) {
                    Ok(_) => format!("Saved {} value(s) to wnflens_values.csv", vals.len().min(4000)),
                    Err(e) => format!("Cannot save: {}", e),
                };
            }
        });
        self.br_sel = sel;
        if let Some(v) = sel.and_then(|i| vals.get(i)) {
            ui.add_space(12.0);
            let mut to_data = false;
            card(ui, |ui| {
                title(ui, &format!("Data of {} ({} bytes)", if v.name.is_empty() { "(Default)" } else { v.name.as_str() }, v.size));
                ui.horizontal(|ui| {
                    if ui.button("Open in Data").clicked() {
                        to_data = true;
                    }
                    let hx = v.data.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ");
                    copy_button(ui, &hx);
                });
                ui.add_space(6.0);
                interpretation_rows(ui, &v.data);
            });
            if to_data {
                self.data_in = v.data.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ");
                self.tab = Tab::Data;
            }
        }
        if back {
            if let Some(p) = self.br_hist.pop() {
                self.br_path = p;
                self.br_sel = None;
            }
        } else if let Some(g) = go {
            if g != self.br_path {
                self.br_hist.push(self.br_path.clone());
                if self.br_hist.len() > 50 {
                    self.br_hist.remove(0);
                }
            }
            self.br_path = g;
            self.br_sel = None;
        }
    }

    fn run_scan(&mut self) {
        self.scan_hits.clear();
        self.scan_dir.clear();
        self.scan_hex = None;
        self.scan_phits = Vec::new();
        self.scan_data = Vec::new();
        let p = self.scan_path.trim().to_string();
        let mut names: Vec<(String, u64)> = known::KNOWN.iter().map(|k| (k.name.to_string(), k.value)).collect();
        names.extend(self.custom.iter().cloned());
        let off: usize = if self.scan_off.trim().is_empty() {
            0
        } else {
            usize::from_str_radix(self.scan_off.trim().trim_start_matches("0x"), 16).or_else(|_| self.scan_off.trim().parse()).unwrap_or(0)
        };
        let t = std::time::Instant::now();
        match std::fs::metadata(&p) {
            Err(e) => self.scan_msg = format!("Cannot read path: {}", e),
            Ok(md) if md.is_dir() => {
                let mut files = Vec::new();
                let mut stack = vec![std::path::PathBuf::from(&p)];
                while let Some(d) = stack.pop() {
                    if let Ok(rd) = std::fs::read_dir(&d) {
                        for e in rd.flatten() {
                            if let Ok(m) = e.metadata() {
                                if m.is_dir() {
                                    stack.push(e.path());
                                } else if m.is_file() && m.len() <= 32 * 1024 * 1024 {
                                    files.push(e.path());
                                }
                            }
                        }
                    }
                    if files.len() >= 200 {
                        break;
                    }
                }
                let mut rows = Vec::new();
                let mut total = 0usize;
                for f in files.iter().take(200) {
                    if let Ok(data) = std::fs::read(f) {
                        total += 1;
                        let (hits, _) = scan::scan(&data, &names, 500);
                        if !hits.is_empty() {
                            rows.push((f.to_string_lossy().to_string(), hits.len()));
                        }
                    }
                }
                rows.sort_by(|a, b| b.1.cmp(&a.1));
                self.scan_msg = format!(
                    "{} file(s) scanned (up to 200, each up to 32 MB), never executed. {} file(s) with hits. {} ms.",
                    total,
                    rows.len(),
                    t.elapsed().as_millis()
                );
                self.scan_dir = rows;
            }
            Ok(md) if md.len() > 512 * 1024 * 1024 => self.scan_msg = String::from("File is larger than 512 MB."),
            Ok(_) => match std::fs::read(&p) {
                Err(e) => self.scan_msg = format!("Cannot read file: {}", e),
                Ok(data) => {
                    let (hits, cut) = scan::scan(&data, &names, 2000);
                    let known_n = hits.iter().filter(|h| h.name.is_some()).count();
                    self.scan_msg = format!(
                        "{} bytes read, never executed. {} hit(s){}: {} known, {} candidate. {} ms. File entropy: {:.2} bits per byte.",
                        data.len(),
                        hits.len(),
                        if cut { ", stopped at 2000" } else { "" },
                        known_n,
                        hits.len() - known_n,
                        t.elapsed().as_millis(),
                        inspect::entropy(&data)
                    );
                    self.scan_hits = hits.into_iter().filter(|h| h.offset >= off).collect();
                    self.scan_phits = pattern_hits(&data, &self.scan_pattern);
                    self.scan_data = data;
                }
            },
        }
    }

    fn scan_ui(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            title(ui, "Find WNF state names inside any file (read as bytes, never run)");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.scan_path).desired_width(ui.available_width() - 170.0));
                if HAS_PICKER && ui.button("Browse...").clicked() {
                    if let Some(p) = pick_file() {
                        self.scan_path = p;
                        self.run_scan();
                    }
                }
                if ui.button("Scan").clicked() {
                    self.run_scan();
                }
            });
            ui.label(
                RichText::new("Known names are matched exactly. Other hits are well-known-style names (version 1, 4 uppercase tag characters) and may be false positives.")
                    .size(12.0)
                    .color(DIM),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Start at offset:").size(12.0).color(DIM));
                ui.add(egui::TextEdit::singleline(&mut self.scan_off).hint_text("empty = from start, 0x.. or decimal").desired_width(240.0));
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("Find bytes (hex):").size(12.0).color(DIM));
                let r = ui.add(egui::TextEdit::singleline(&mut self.scan_pattern).hint_text("for example 75 ?? BC A3").desired_width(260.0));
                if r.changed() && !self.scan_data.is_empty() {
                    self.scan_phits = pattern_hits(&self.scan_data, &self.scan_pattern);
                }
            });
            if !self.scan_pattern.trim().is_empty() && !self.scan_data.is_empty() {
                ui.label(RichText::new(format!("Pattern found {} time(s) (showing up to 200).", self.scan_phits.len())).size(12.0).color(DIM));
            }
            if !self.scan_msg.is_empty() {
                ui.label(RichText::new(self.scan_msg.clone()).size(12.0).color(DIM));
            }
        });
        let mut pick = None;
        if !self.scan_hits.is_empty() {
            ui.add_space(12.0);
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    title(ui, "Hits");
                    ui.checkbox(&mut self.scan_known_only, "Known names only");
                    ui.checkbox(&mut self.scan_group, "Group by value");
                    let mut stags: Vec<String> = Vec::new();
                    for h in &self.scan_hits {
                        let d = wnf::decode(h.value);
                        let t = wnf::ascii_tag(&d).unwrap_or_else(|| String::from("(no tag)"));
                        if !stags.contains(&t) {
                            stags.push(t);
                        }
                    }
                    stags.sort();
                    egui::ComboBox::from_id_salt("stag")
                        .selected_text(if self.scan_tag.is_empty() { "Tag: All".to_string() } else { format!("Tag: {}", self.scan_tag) })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.scan_tag, String::new(), "All");
                            for t in &stags {
                                ui.selectable_value(&mut self.scan_tag, t.clone(), t.clone());
                            }
                        });
                    if ui.small_button("To Batch").clicked() {
                        self.batch = self.scan_hits.iter().map(|h| format!("0x{:016X}", h.value)).collect::<Vec<_>>().join("\n");
                        self.tab = Tab::Batch;
                    }
                    if ui.small_button("Save candidates").clicked() {
                        let mut seen = std::collections::HashSet::new();
                        let mut txt = String::new();
                        let mut n = 0usize;
                        for h in &self.scan_hits {
                            if h.name.is_none() && seen.insert(h.value) {
                                let d = wnf::decode(h.value);
                                let tag = wnf::ascii_tag(&d).unwrap_or_else(|| String::from("XXXX"));
                                txt.push_str(&format!("CAND_{}_{:016X},0x{:016X}\n", tag, h.value, h.value));
                                n += 1;
                            }
                        }
                        self.status = match std::fs::write("wnflens_scan_names.txt", txt) {
                            Ok(_) => format!("Saved {} candidate name(s) to wnflens_scan_names.txt. Review it, then load it from Known names.", n),
                            Err(e) => format!("Cannot save: {}", e),
                        };
                    }
                    if ui.small_button("Save list").clicked() {
                        let mut txt = String::new();
                        for h in &self.scan_hits {
                            txt.push_str(&format!(
                                "0x{:X} 0x{:016X} {}\n",
                                h.offset,
                                h.value,
                                h.name.clone().unwrap_or_else(|| String::from("candidate"))
                            ));
                        }
                        match std::fs::write("wnflens_scan_hits.txt", txt) {
                            Ok(_) => self.status = String::from("Hit list saved to wnflens_scan_hits.txt next to the program."),
                            Err(e) => self.status = format!("Could not save: {}", e),
                        }
                    }
                    if ui.small_button("Save report").clicked() {
                        let mut md = format!("# WNFlens scan report\n\nPath: {}\n\n{}\n\n| Offset | Value | Match |\n| --- | --- | --- |\n", self.scan_path.trim(), self.scan_msg);
                        for h in &self.scan_hits {
                            md.push_str(&format!(
                                "| 0x{:X} | 0x{:016X} | {} |\n",
                                h.offset,
                                h.value,
                                h.name.clone().unwrap_or_else(|| String::from("candidate"))
                            ));
                        }
                        self.status = match std::fs::write("wnflens_scan_report.md", md) {
                            Ok(_) => String::from("Saved wnflens_scan_report.md next to the program."),
                            Err(e) => format!("Cannot save: {}", e),
                        };
                    }
                    if ui.small_button("Save CSV").clicked() {
                        let mut out = String::from("offset,value,version,lifetime,scope,permanent,unique,match\n");
                        for h in &self.scan_hits {
                            let d = wnf::decode(h.value);
                            out.push_str(&format!(
                                "0x{:X},0x{:016X},{},{},{},{},0x{:X},{}\n",
                                h.offset,
                                h.value,
                                d.version,
                                wnf::lifetime_name(d.lifetime),
                                wnf::scope_name(d.scope),
                                d.permanent as u8,
                                d.unique,
                                h.name.clone().unwrap_or_else(|| String::from("candidate"))
                            ));
                        }
                        self.status = match std::fs::write("wnflens_scan_hits.csv", out) {
                            Ok(_) => String::from("Saved wnflens_scan_hits.csv next to the program."),
                            Err(e) => format!("Could not save: {}", e),
                        };
                    }
                    if ui.small_button("Copy list").clicked() {
                        let mut txt = String::new();
                        for h in &self.scan_hits {
                            txt.push_str(&format!(
                                "0x{:X} 0x{:016X} {}\n",
                                h.offset,
                                h.value,
                                h.name.clone().unwrap_or_else(|| String::from("candidate"))
                            ));
                        }
                        ui.ctx().copy_text(txt);
                        self.status = String::from("Hit list copied to the clipboard.");
                    }
                });
                egui::Grid::new("scanhits").striped(true).spacing([14.0, 6.0]).show(ui, |ui| {
                    for h in ["Offset", "Value", "Match", "", "", ""] {
                        ui.label(RichText::new(h).size(12.0).color(DIM));
                    }
                    ui.end_row();
                    if self.scan_group {
                        let mut groups: Vec<(u64, Option<String>, usize, usize)> = Vec::new();
                        for h in self.scan_hits.iter().filter(|h| !self.scan_known_only || h.name.is_some()).filter(|h| self.scan_tag.is_empty() || wnf::ascii_tag(&wnf::decode(h.value)).unwrap_or_else(|| String::from("(no tag)")) == self.scan_tag) {
                            match groups.iter_mut().find(|g| g.0 == h.value) {
                                Some(g) => g.2 += 1,
                                None => groups.push((h.value, h.name.clone(), 1, h.offset)),
                            }
                        }
                        for (v, n, count, first) in &groups {
                            ui.label(RichText::new(format!("0x{:X}", first)).monospace());
                            ui.label(RichText::new(format!("0x{:016X}", v)).monospace().color(ACC));
                            match n {
                                Some(n) => ui.label(RichText::new(format!("{} (x{})", n, count)).monospace()),
                                None => {
                                    let d = wnf::decode(*v);
                                    ui.label(RichText::new(format!("candidate, tag {} (x{})", wnf::ascii_tag(&d).unwrap_or_default(), count)).color(DIM))
                                }
                            };
                            if ui.small_button("Decode").clicked() {
                                pick = Some(*v);
                            }
                            if ui.small_button("Hex").clicked() {
                                self.scan_hex = Some(*first);
                            }
                            if ui.small_button("Data").clicked() {
                                let e = (*first + 64).min(self.scan_data.len());
                                self.data_in = self.scan_data[*first..e].iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ");
                                self.tab = Tab::Data;
                            }
                            ui.end_row();
                        }
                    }
                    for h in self.scan_hits.iter().filter(|h| !self.scan_known_only || h.name.is_some()).filter(|_| !self.scan_group).filter(|h| self.scan_tag.is_empty() || wnf::ascii_tag(&wnf::decode(h.value)).unwrap_or_else(|| String::from("(no tag)")) == self.scan_tag) {
                        ui.label(RichText::new(format!("0x{:X}", h.offset)).monospace());
                        ui.label(RichText::new(format!("0x{:016X}", h.value)).monospace().color(ACC));
                        match &h.name {
                            Some(n) => ui.label(RichText::new(n).monospace()),
                            None => {
                                let d = wnf::decode(h.value);
                                ui.label(RichText::new(format!("candidate, tag {}", wnf::ascii_tag(&d).unwrap_or_default())).color(DIM))
                            }
                        };
                        if ui.small_button("Decode").clicked() {
                            pick = Some(h.value);
                        }
                        if ui.small_button("Hex").clicked() {
                            self.scan_hex = Some(h.offset);
                        }
                        if ui.small_button("Data").clicked() {
                            let e = (h.offset + 64).min(self.scan_data.len());
                            self.data_in = self.scan_data[h.offset..e].iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ");
                            self.tab = Tab::Data;
                        }
                        ui.end_row();
                    }
                });
            });
        }
        if !self.scan_dir.is_empty() {
            ui.add_space(12.0);
            let mut open: Option<String> = None;
            card(ui, |ui| {
                title(ui, "Folder results");
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for (path, n) in &self.scan_dir {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{} hit(s)", n)).color(ACC).monospace());
                            ui.label(RichText::new(path).size(12.0));
                            if ui.small_button("Scan").clicked() {
                                open = Some(path.clone());
                            }
                        });
                    }
                });
            });
            if let Some(p) = open {
                self.scan_path = p;
                self.run_scan();
            }
        }
        if !self.scan_phits.is_empty() && self.scan_hex.is_none() {
            ui.add_space(12.0);
            let mut hx: Option<usize> = None;
            card(ui, |ui| {
                title(ui, "Pattern offsets");
                ui.horizontal_wrapped(|ui| {
                    for o in self.scan_phits.iter().take(200) {
                        if ui.small_button(format!("0x{:X}", o)).clicked() {
                            hx = Some(*o);
                        }
                    }
                });
            });
            if let Some(o) = hx {
                self.scan_hex = Some(o);
            }
        }
        if let Some(off) = self.scan_hex {
            if !self.scan_data.is_empty() {
                ui.add_space(12.0);
                let mut move_to = None;
                card(ui, |ui| {
                    title(ui, &format!("Bytes around 0x{:X}", off));
                    ui.label(RichText::new("The 8 hit bytes start at the marked offset.").size(12.0).color(DIM));
                    ui.horizontal(|ui| {
                        if off > 0 && ui.small_button("Earlier bytes").clicked() {
                            move_to = Some(off.saturating_sub(136));
                        }
                        if off + 136 < self.scan_data.len() && ui.small_button("Later bytes").clicked() {
                            move_to = Some((off + 136).min(self.scan_data.len() - 1));
                        }
                    });
                    egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                        hex_view_ui(ui, &self.scan_data, off);
                    });
                });
                if let Some(t) = move_to {
                    self.scan_hex = Some(t);
                }
            }
        }
        if let Some(v) = pick {
            self.input = format!("0x{:016X}", v);
            self.tab = Tab::Decoder;
        }
    }

    fn compare_ui(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            title(ui, "Two state names");
            ui.add(egui::TextEdit::singleline(&mut self.cmp_a).font(egui::FontId::monospace(20.0)).desired_width(f32::INFINITY));
            ui.add_space(6.0);
            ui.add(egui::TextEdit::singleline(&mut self.cmp_b).font(egui::FontId::monospace(20.0)).desired_width(f32::INFINITY));
            ui.add_space(6.0);
            let hist = self.history.clone();
            ui.horizontal(|ui| {
                if ui.button("Swap A and B").clicked() {
                    std::mem::swap(&mut self.cmp_a, &mut self.cmp_b);
                }
                if ui.button("Open A in Decoder").clicked() {
                    self.input = self.cmp_a.clone();
                    self.tab = Tab::Decoder;
                }
                if ui.button("Open B in Decoder").clicked() {
                    self.input = self.cmp_b.clone();
                    self.tab = Tab::Decoder;
                }
                egui::ComboBox::from_id_salt("cmpa_h").selected_text("A from recent").show_ui(ui, |ui| {
                    for h in &hist {
                        if ui.button(format!("0x{:016X}", h)).clicked() {
                            self.cmp_a = format!("0x{:016X}", h);
                        }
                    }
                });
                egui::ComboBox::from_id_salt("cmpb_h").selected_text("B from recent").show_ui(ui, |ui| {
                    for h in &hist {
                        if ui.button(format!("0x{:016X}", h)).clicked() {
                            self.cmp_b = format!("0x{:016X}", h);
                        }
                    }
                });
            });
        });
        ui.add_space(12.0);
        let (Some(a), Some(b)) = (wnf::parse_hex(&self.cmp_a), wnf::parse_hex(&self.cmp_b)) else {
            ui.label(RichText::new("Enter two valid hex numbers.").color(RED));
            return;
        };
        let (da, db) = (wnf::decode(a), wnf::decode(b));
        let na = self.name_for(a).map(|x| x.0).unwrap_or_else(|| "-".into());
        let nb = self.name_for(b).map(|x| x.0).unwrap_or_else(|| "-".into());
        let rows: Vec<(&str, String, String)> = vec![
            ("Known name", na, nb),
            ("Version", da.version.to_string(), db.version.to_string()),
            ("Lifetime", wnf::lifetime_name(da.lifetime).into(), wnf::lifetime_name(db.lifetime).into()),
            ("Scope", wnf::scope_name(da.scope).into(), wnf::scope_name(db.scope).into()),
            ("Permanent", da.permanent.to_string(), db.permanent.to_string()),
            ("Unique", format!("0x{:X}", da.unique), format!("0x{:X}", db.unique)),
            ("XOR result", format!("0x{:016X}", da.xored), format!("0x{:016X}", db.xored)),
        ];
        card(ui, |ui| {
            title(ui, "Differences are highlighted");
            egui::Grid::new("cmp").striped(true).spacing([20.0, 8.0]).show(ui, |ui| {
                for h in ["Field", "A", "B"] {
                    ui.label(RichText::new(h).size(12.0).color(DIM));
                }
                ui.end_row();
                for (k, x, y) in &rows {
                    let c = if x == y { DIM } else { Color32::from_rgb(255, 200, 90) };
                    ui.label(*k);
                    ui.label(RichText::new(x).monospace().color(c));
                    ui.label(RichText::new(y).monospace().color(c));
                    ui.end_row();
                }
            });
            ui.add_space(8.0);
            let mut diffs: Vec<&str> = Vec::new();
            if da.version != db.version {
                diffs.push("version");
            }
            if da.lifetime != db.lifetime {
                diffs.push("lifetime");
            }
            if da.scope != db.scope {
                diffs.push("data scope");
            }
            if da.permanent != db.permanent {
                diffs.push("permanent flag");
            }
            if da.unique != db.unique {
                diffs.push("unique/sequence");
            }
            let summary = if diffs.is_empty() {
                String::from("All decoded fields are identical.")
            } else if diffs.len() == 1 {
                format!("Only the {} differs.", diffs[0])
            } else {
                format!("Differing fields: {}.", diffs.join(", "))
            };
            ui.label(RichText::new(summary).color(ACC));
            ui.add_space(8.0);
            let diff = da.xored ^ db.xored;
            ui.label(RichText::new(format!("Bits that differ after XOR: {:#018x}", diff)).monospace().size(12.0).color(DIM));
            ui.label(RichText::new(format!("{} of 64 bits differ", diff.count_ones())).size(12.0).color(DIM));
            ui.add_space(6.0);
            if ui.button("Copy comparison as Markdown").clicked() {
                let mut md = format!("| Field | A `{}` | B `{}` |\n|---|---|---|\n", self.cmp_a.trim(), self.cmp_b.trim());
                for (k, x, y) in &rows {
                    let mark = if x == y { "" } else { " **(diff)**" };
                    md.push_str(&format!("| {} | {} | {} |{}\n", k, x, y, mark));
                }
                ui.ctx().copy_text(md);
                self.status = String::from("Comparison copied as Markdown");
            }
            ui.add_space(8.0);
            ui.label(RichText::new("Bit view, highest bit first. Bits that differ are highlighted.").size(12.0).color(DIM));
            for (lbl, val, other) in [("A", da.xored, db.xored), ("B", db.xored, da.xored)] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(lbl).monospace());
                    for i in (0..64).rev() {
                        if i % 8 == 7 && i != 63 {
                            ui.add_space(6.0);
                        }
                        let b = (val >> i) & 1;
                        let ob = (other >> i) & 1;
                        let c = if b != ob { Color32::from_rgb(255, 200, 90) } else { DIM };
                        ui.label(RichText::new(if b == 1 { "1" } else { "0" }).monospace().size(13.0).color(c));
                    }
                });
            }
        });
    }

    fn settings_text(&self) -> String {
        let tab = match self.tab {
            Tab::Decoder => "decoder",
            Tab::Builder => "builder",
            Tab::Batch => "batch",
            Tab::Names => "names",
            Tab::Hive => "hive",
            Tab::Browse => "browse",
            Tab::Scan => "scan",
            Tab::Online => "online",
            Tab::Compare => "compare",
            Tab::Data => "data",
            Tab::Guide => "guide",
        };
        let hist: Vec<String> = self.history.iter().map(|h| format!("{:016X}", h)).collect();
        let base = format!(
            "tab={}\nzoom={:.1}\nhive={}\nhistory={}\nscanpath={}\nscangroup={}\nscanknown={}\n",
            tab,
            self.zoom,
            self.hive_path,
            hist.join(","),
            self.scan_path,
            self.scan_group as u8,
            self.scan_known_only as u8
        );
        format!(
            "{}input={}\nbatch={}\ncmpa={}\ncmpb={}\nnamesfilter={}\nbatchdedup={}\nbatchsort={}\nbrwnf={}\ndatain={}\nbrvsearch={}\nguideq={}\nnamesort={}\nbrsel={}\nrawbits={}\nnamesmine={}\n",
            base,
            self.input,
            self.batch.replace('\n', "\\n"),
            self.cmp_a,
            self.cmp_b,
            self.names_filter,
            self.batch_dedup as u8,
            self.batch_sort,
            self.br_wnf_only as u8,
            self.data_in.replace('\n', "\\n"),
            self.br_vsearch,
            self.guide_q,
            self.names_sort,
            self.br_sel.map(|x| x.to_string()).unwrap_or_default(),
            self.show_raw_bits as u8,
            self.names_mine_only as u8
        )
    }

    fn load_settings(&mut self, ctx: &egui::Context) {
        let Ok(t) = std::fs::read_to_string("wnflens_settings.txt") else { return };
        for l in t.lines() {
            let Some((k, v)) = l.split_once('=') else { continue };
            match k {
                "tab" => {
                    self.tab = match v {
                        "builder" => Tab::Builder,
                        "batch" => Tab::Batch,
                        "names" => Tab::Names,
                        "hive" => Tab::Hive,
                        "browse" => Tab::Browse,
                        "scan" => Tab::Scan,
                        "online" => Tab::Online,
                        "compare" => Tab::Compare,
                        "data" => Tab::Data,
                        "guide" => Tab::Guide,
                        _ => Tab::Decoder,
                    }
                }
                "zoom" => {
                    if let Ok(z) = v.parse::<f32>() {
                        self.zoom = z.clamp(0.7, 2.0);
                        ctx.set_zoom_factor(self.zoom);
                    }
                }
                "hive" => {
                    if self.hive_path.is_empty() {
                        self.hive_path = v.to_string();
                    }
                }
                "history" => self.history = v.split(',').filter_map(wnf::parse_hex).collect(),
                "scanpath" => self.scan_path = v.to_string(),
                "scangroup" => self.scan_group = v == "1",
                "scanknown" => self.scan_known_only = v == "1",
                "input" => self.input = v.to_string(),
                "batch" => self.batch = v.replace("\\n", "\n"),
                "cmpa" => self.cmp_a = v.to_string(),
                "cmpb" => self.cmp_b = v.to_string(),
                "namesfilter" => self.names_filter = v.to_string(),
                "batchdedup" => self.batch_dedup = v == "1",
                "batchsort" => self.batch_sort = v.parse().unwrap_or(0),
                "brwnf" => self.br_wnf_only = v == "1",
                "datain" => self.data_in = v.replace("\\n", "\n"),
                "brvsearch" => self.br_vsearch = v.to_string(),
                "guideq" => self.guide_q = v.to_string(),
                "namesort" => self.names_sort = v.parse().unwrap_or(0),
                "brsel" => self.br_sel = v.parse().ok(),
                "rawbits" => self.show_raw_bits = v == "1",
                "namesmine" => self.names_mine_only = v == "1",
                _ => {}
            }
        }
        self.saved = self.settings_text();
    }

    fn load_local(&mut self) {
        if let Ok(t) = std::fs::read_to_string("wnflens_names_cache.txt") {
            self.custom = known::parse_names_file(&t);
        }
        if let Ok(t) = std::fs::read_to_string("wnflens_notes.txt") {
            for l in t.lines() {
                if let Some((a, b)) = l.split_once('\t') {
                    if let Some(v) = wnf::parse_hex(a) {
                        self.notes.push((v, b.to_string()));
                    }
                }
            }
        }
    }

    fn save_notes(&self) {
        let s: String = self.notes.iter().map(|(v, n)| format!("0x{:016X}\t{}\n", v, n.replace('\n', " "))).collect();
        let _ = std::fs::write("wnflens_notes.txt", s);
    }

    fn online_ui(&mut self, ui: &mut egui::Ui) {
        if let Some(rx) = &self.net_rx {
            if let Ok(r) = rx.try_recv() {
                self.net_rx = None;
                match r {
                    Ok(t) => {
                        let list = known::parse_names_file(&t);
                        if list.is_empty() {
                            self.net_msg = String::from("Downloaded, but no NAME,0xHEX lines were found.");
                        } else {
                            let _ = std::fs::write("wnflens_names_cache.txt", &t);
                            self.net_msg = format!("Loaded {} names and saved them to wnflens_names_cache.txt", list.len());
                            self.custom = list;
                        }
                    }
                    Err(e) => self.net_msg = format!("Fetch failed: {}", e),
                }
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
        card(ui, |ui| {
            title(ui, "Online mode (off by default)");
            ui.checkbox(&mut self.net_on, "Allow WNFlens to download a names list");
            ui.label(
                RichText::new("Read-only download of a text list, one NAME,0xHEX per line. Nothing you analyze is ever uploaded.")
                    .size(12.0)
                    .color(DIM),
            );
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            title(ui, "Names list URL");
            ui.add_enabled_ui(self.net_on, |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.net_url).hint_text("https://...").desired_width(f32::INFINITY));
                ui.add_space(6.0);
                if ui.button("Download names").clicked() && self.net_rx.is_none() {
                    let (tx, rx) = channel();
                    online::fetch_list(self.net_url.trim().to_string(), tx);
                    self.net_rx = Some(rx);
                    self.net_msg = String::from("Downloading...");
                }
            });
            if !self.net_msg.is_empty() {
                ui.label(RichText::new(self.net_msg.clone()).size(12.0).color(DIM));
            }
            ui.add_space(6.0);
            if ui.button("Load the cached names file (works offline)").clicked() {
                match std::fs::read_to_string("wnflens_names_cache.txt") {
                    Ok(t) => {
                        let list = known::parse_names_file(&t);
                        if list.is_empty() {
                            self.net_msg = String::from("The cache file has no NAME,0xHEX lines.");
                        } else {
                            self.net_msg = format!("Loaded {} names from wnflens_names_cache.txt", list.len());
                            self.custom = list;
                        }
                    }
                    Err(_) => self.net_msg = String::from("No cached names file yet. Download once with online mode allowed, and the cache is kept for offline use."),
                }
            }
            ui.label(RichText::new(format!("Names loaded from your files or downloads: {}", self.custom.len())).size(12.0).color(DIM));
        });
    }

    fn open_hive(&mut self) {
        self.br_hist.clear();
        self.hive_found.clear();
        self.hive_obj = None;
        self.hive_info.clear();
        self.hive_sel = Some((0, 0));
        match std::fs::read(self.hive_path.trim()) {
            Err(e) => self.hive_msg = format!("Cannot read file: {}", e),
            Ok(b) => match hive::Hive::open(b) {
                Err(e) => self.hive_msg = e,
                Ok(h) => {
                    self.hive_info = h.info();
                    self.hive_found = h.scan();
                    self.br_all = h.all_paths();
                    self.br_search.clear();
                    self.br_path.clear();
                    self.br_sel = None;
                    self.hive_info.push(("Keys in hive".to_string(), h.count_keys().to_string()));
                    self.hive_obj = Some(h);
                    let n: usize = self.hive_found.iter().map(|f| f.values.len()).sum();
                    self.hive_msg = if self.hive_found.is_empty() {
                        String::from("Hive opened. No WNF Notifications key found in it.")
                    } else {
                        format!("Found {} key(s), {} value(s). The file was only read, never changed.", self.hive_found.len(), n)
                    };
                }
            },
        }
    }

    fn hive_ui(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            title(ui, "Offline registry hive file (SYSTEM or SOFTWARE copy)");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.hive_path).desired_width(ui.available_width() - 170.0));
                if HAS_PICKER && ui.button("Browse...").clicked() {
                    if let Some(p) = pick_file() {
                        self.hive_path = p;
                        self.open_hive();
                    }
                }
                if ui.button("Open").clicked() {
                    self.open_hive();
                }
            });
            ui.add_space(4.0);
            ui.add(egui::TextEdit::singleline(&mut self.hive_filter).hint_text("filter by value name or known name").desired_width(f32::INFINITY));
            if !self.hive_msg.is_empty() {
                ui.label(RichText::new(self.hive_msg.clone()).size(12.0).color(DIM));
            }
        });
        if !self.hive_info.is_empty() {
            ui.add_space(12.0);
            card(ui, |ui| {
                title(ui, "Hive file");
                for (k, v) in &self.hive_info {
                    row(ui, k, v);
                }
            });
        }
        let f = self.hive_filter.trim().to_lowercase();
        let mut pick = None;
        let mut sel = self.hive_sel;
        let mut csv = String::from("key,value_name,type,size,known_name\n");
        for (ki, found) in self.hive_found.iter().enumerate() {
            ui.add_space(12.0);
            card(ui, |ui| {
                title(ui, &format!("{} · {} · {} values", found.path, wnf::lifetime_name(found.lifetime), found.values.len()));
                egui::Grid::new(format!("h{}", ki)).striped(true).spacing([12.0, 6.0]).show(ui, |ui| {
                    for h in ["Value name", "Type", "Size", "Known name", ""] {
                        ui.label(RichText::new(h).size(12.0).color(DIM));
                    }
                    ui.end_row();
                    for (vi, v) in found.values.iter().enumerate() {
                        let state = wnf::parse_hex(&v.name).filter(|_| v.name.len() == 16);
                        let known = state.and_then(|s| self.name_for(s)).map(|x| x.0).unwrap_or_default();
                        csv.push_str(&format!("{},{},{},{},{}\n", found.path, v.name, hive::kind_name(v.kind), v.size, known));
                        if !f.is_empty() && !v.name.to_lowercase().contains(&f) && !known.to_lowercase().contains(&f) {
                            continue;
                        }
                        let on = sel == Some((ki, vi));
                        if ui.selectable_label(on, RichText::new(&v.name).monospace().color(ACC)).clicked() {
                            sel = Some((ki, vi));
                        }
                        ui.label(hive::kind_name(v.kind));
                        ui.label(v.size.to_string());
                        ui.label(RichText::new(if known.is_empty() { "-".to_string() } else { known }).monospace());
                        if state.is_some() && ui.small_button("Decode").clicked() {
                            pick = state;
                        }
                        ui.end_row();
                    }
                });
            });
        }
        self.hive_sel = sel;
        if let Some((ki, vi)) = sel {
            if let Some(v) = self.hive_found.get(ki).and_then(|f| f.values.get(vi)) {
                ui.add_space(12.0);
                card(ui, |ui| {
                    title(ui, &format!("Data of {} ({} bytes)", v.name, v.size));
                    if v.data.is_empty() {
                        ui.label(RichText::new("No data stored, or data too large to read here.").color(DIM));
                    }
                    for (i, chunk) in v.data.chunks(16).take(64).enumerate() {
                        let hex: Vec<String> = chunk.iter().map(|b| format!("{:02X}", b)).collect();
                        let asc: String = chunk.iter().map(|b| if b.is_ascii_graphic() { *b as char } else { '.' }).collect();
                        ui.label(RichText::new(format!("{:04X}  {:<47}  {}", i * 16, hex.join(" "), asc)).monospace().size(12.0));
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        copy_button(ui, &v.data.iter().map(|b| format!("{:02X}", b)).collect::<String>());
                        if ui.button("Save data to file").clicked() {
                            let p = format!("wnflens_value_{}.bin", if v.name.is_empty() { "default".to_string() } else { v.name.clone() });
                            self.status = match std::fs::write(&p, &v.data) {
                                Ok(_) => format!("Saved {} byte(s) to {}", v.data.len(), p),
                                Err(e) => format!("Cannot save: {}", e),
                            };
                        }
                    });
                    ui.add_space(8.0);
                    interpretation_rows(ui, &v.data);
                    if !v.data.is_empty() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("Shannon entropy: {:.2} bits per byte (8.00 is the maximum)", inspect::entropy(&v.data))).size(12.0).color(DIM));
                    }
                });
            }
        }
        if self.hive_obj.is_some() {
            ui.add_space(12.0);
            card(ui, |ui| {
                title(ui, "Names from this hive");
                if ui.button("Save 16-hex value names as a names file").clicked() {
                    let mut txt = String::new();
                    let mut n = 0usize;
                    for f in &self.hive_found {
                        for v in &f.values {
                            if v.name.len() == 16 {
                                if let Some(state) = wnf::parse_hex(&v.name) {
                                    let nm = self.name_for(state).map(|x| x.0).unwrap_or_else(|| format!("HIVE_{}", v.name));
                                    txt.push_str(&format!("{},0x{}\n", nm, v.name));
                                    n += 1;
                                }
                            }
                        }
                    }
                    self.status = match std::fs::write("wnflens_hive_names.txt", txt) {
                        Ok(_) => format!("Saved {} name(s) to wnflens_hive_names.txt. Load it from the Known names tab.", n),
                        Err(e) => format!("Cannot save: {}", e),
                    };
                }
            });
        }
        if self.hive_obj.is_some() {
            ui.add_space(12.0);
            card(ui, |ui| {
                title(ui, "Compare with another hive (for example before and after)");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.hive2_path).desired_width(ui.available_width() - 170.0));
                    if HAS_PICKER && ui.button("Browse...").clicked() {
                        if let Some(p) = pick_file() {
                            self.hive2_path = p;
                        }
                    }
                    if ui.button("Compare").clicked() {
                        self.hive2_diff.clear();
                        match std::fs::read(self.hive2_path.trim()).map_err(|e| e.to_string()).and_then(hive::Hive::open) {
                            Ok(h2) => {
                                self.hive2_diff = hive::diff_detail(&self.hive_found, &h2.scan());
                                self.hive2_msg = format!("{} difference(s)", self.hive2_diff.len());
                            }
                            Err(e) => self.hive2_msg = e,
                        }
                    }
                });
                if !self.hive2_msg.is_empty() {
                    ui.label(RichText::new(self.hive2_msg.clone()).size(12.0).color(DIM));
                }
                for (k, n, s, det) in &self.hive2_diff {
                    let c = match *s {
                        "added" => ACC,
                        "removed" => RED,
                        _ => Color32::from_rgb(255, 200, 90),
                    };
                    ui.horizontal(|ui| {
                        ui.add_sized([70.0, 18.0], egui::Label::new(RichText::new(*s).color(c)));
                        ui.label(RichText::new(n).monospace());
                        if det.is_empty() {
                            ui.label(RichText::new(k).size(12.0).color(DIM));
                        } else {
                            ui.label(RichText::new(format!("{}  ({})", k, det)).size(12.0).color(DIM));
                        }
                    });
                }
            });
        }
        if !self.hive_found.is_empty() {
            ui.add_space(12.0);
            card(ui, |ui| {
                title(ui, "Export all values as CSV");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.hive_csv).desired_width(ui.available_width() - 80.0));
                    if ui.button("Save").clicked() {
                        self.hive_msg = match std::fs::write(self.hive_csv.trim(), &csv) {
                            Ok(_) => format!("Saved to {}", self.hive_csv.trim()),
                            Err(e) => format!("Cannot save: {}", e),
                        };
                    }
                });
            });
        }
        if let Some(v) = pick {
            self.input = format!("0x{:016X}", v);
            self.tab = Tab::Decoder;
        }
    }

    fn batch_parse(&self) -> (Vec<u64>, usize) {
        let mut vals = Vec::new();
        let mut ignored = 0usize;
        for t in self.batch.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
            if t.is_empty() {
                continue;
            }
            match wnf::parse_hex(t) {
                Some(v) => vals.push(v),
                None => ignored += 1,
            }
        }
        if self.batch_dedup {
            let mut seen = std::collections::HashSet::new();
            vals.retain(|v| seen.insert(*v));
        }
        (vals, ignored)
    }


    fn batch_ui(&mut self, ui: &mut egui::Ui) {
        let (vals, ignored) = self.batch_parse();
        card(ui, |ui| {
            title(ui, "Paste many state names (any separator)");
            ui.add(
                egui::TextEdit::multiline(&mut self.batch)
                    .font(egui::FontId::monospace(14.0))
                    .desired_rows(6)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Or load a file:").size(12.0).color(DIM));
                ui.add(egui::TextEdit::singleline(&mut self.batch_load).desired_width(280.0));
                if HAS_PICKER && ui.button("Browse...").clicked() {
                    if let Some(p) = pick_file() {
                        self.batch_load = p;
                    }
                }
                if ui.button("Load").clicked() {
                    match std::fs::read_to_string(self.batch_load.trim()) {
                        Ok(t) => {
                            self.batch = t;
                            self.status = String::from("File loaded into the list.");
                        }
                        Err(e) => self.status = format!("Cannot read file: {}", e),
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.batch_dedup, "Remove duplicates");
                if ui.small_button("Clear list").clicked() {
                    self.batch.clear();
                    self.status = String::from("List cleared.");
                }
                if ignored > 0 && ui.small_button("Keep only valid").clicked() {
                    self.batch = vals.iter().map(|v| format!("0x{:016X}", v)).collect::<Vec<_>>().join("\n");
                    self.status = String::from("Invalid tokens removed from the list.");
                }
                ui.label(RichText::new("Sort:").size(12.0).color(DIM));
                let opts = ["Input order", "Value", "Version", "Lifetime", "Scope", "Known name"];
                egui::ComboBox::from_id_salt("bsort")
                    .selected_text(opts[self.batch_sort.min(opts.len() - 1)])
                    .show_ui(ui, |ui| {
                        for (i, o) in opts.iter().enumerate() {
                            ui.selectable_value(&mut self.batch_sort, i, *o);
                        }
                    });
                ui.label(RichText::new(format!("{} valid, {} ignored", vals.len(), ignored)).size(12.0).color(DIM));
            });
            let mut tags: Vec<String> = Vec::new();
            for v in &vals {
                let d = wnf::decode(*v);
                let t = wnf::ascii_tag(&d).unwrap_or_else(|| String::from("(no tag)"));
                if !tags.contains(&t) {
                    tags.push(t);
                }
            }
            tags.sort();
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Tag filter:").size(12.0).color(DIM));
                egui::ComboBox::from_id_salt("btag")
                    .selected_text(if self.batch_tag.is_empty() { "All".to_string() } else { self.batch_tag.clone() })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.batch_tag, String::new(), "All");
                        for t in &tags {
                            ui.selectable_value(&mut self.batch_tag, t.clone(), t.clone());
                        }
                    });
            });
        });
        ui.add_space(12.0);
        let mut sorted: Vec<u64> = if self.batch_tag.is_empty() {
            vals.clone()
        } else {
            vals.iter()
                .copied()
                .filter(|v| wnf::ascii_tag(&wnf::decode(*v)).unwrap_or_else(|| String::from("(no tag)")) == self.batch_tag)
                .collect()
        };
        match self.batch_sort {
            1 => sorted.sort_unstable(),
            2 => sorted.sort_by_key(|v| wnf::decode(*v).version),
            3 => sorted.sort_by_key(|v| wnf::decode(*v).lifetime),
            4 => sorted.sort_by_key(|v| wnf::decode(*v).scope),
            5 => sorted.sort_by_key(|v| self.name_for(*v).map(|x| x.0).unwrap_or_default()),
            _ => {}
        }
        let mut pick = None;
        let mut cmp_pick = None;
        let mut note_pick = None;
        let mut note_save = None;
        let rows_pre: Vec<(u64, u8, u8, u8, bool, Option<String>, Option<String>)> = sorted
            .iter()
            .map(|v| {
                let d = wnf::decode(*v);
                (
                    *v,
                    d.version,
                    d.lifetime,
                    d.scope,
                    d.permanent,
                    self.name_for(*v).map(|x| x.0),
                    self.notes.iter().find(|(x, _)| x == v).map(|x| x.1.clone()),
                )
            })
            .collect();
        card(ui, |ui| {
            title(ui, &format!("Results ({})", sorted.len()));
            egui::Grid::new("bt").striped(true).num_columns(8).spacing([14.0, 6.0]).show(ui, |ui| {
                for h in ["State name", "Ver", "Life", "Scope", "P", "Known name", "Note", "Compare"] {
                    ui.label(RichText::new(h).size(12.0).color(DIM));
                }
                ui.end_row();
                for (v, ver, life, scope, perm, name, note) in &rows_pre {
                    if ui.add(egui::Label::new(RichText::new(format!("0x{:016X}", v)).monospace().color(ACC)).sense(egui::Sense::click())).clicked() {
                        pick = Some(*v);
                    }
                    ui.label(ver.to_string());
                    ui.label(wnf::lifetime_name(*life));
                    ui.label(wnf::scope_name(*scope));
                    ui.label(if *perm { "1" } else { "0" });
                    match name {
                        Some(n) => ui.add(egui::Label::new(RichText::new(n).monospace()).truncate()),
                        None => ui.label(RichText::new("-").color(DIM)),
                    };
                    if self.bnote_for == Some(*v) {
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut self.bnote_text).desired_width(140.0));
                            if ui.small_button("Save").clicked() {
                                note_save = Some(*v);
                            }
                        });
                    } else {
                        let t = note.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| String::from("-"));
                        let c = if note.as_deref().map(|t| !t.is_empty()).unwrap_or(false) { Color32::WHITE } else { DIM };
                        if ui.add(egui::Label::new(RichText::new(t).size(12.0).color(c)).sense(egui::Sense::click()).truncate()).clicked() {
                            note_pick = Some(*v);
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.small_button("A").clicked() {
                            cmp_pick = Some((true, *v));
                        }
                        if ui.small_button("B").clicked() {
                            cmp_pick = Some((false, *v));
                        }
                    });
                    ui.end_row();
                }
            });
            ui.label(RichText::new("Click a note to write or change it.").size(12.0).color(DIM));
        });
        if let Some(v) = note_pick {
            self.bnote_text = self.notes.iter().find(|(x, _)| *x == v).map(|x| x.1.clone()).unwrap_or_default();
            self.bnote_for = Some(v);
        }
        if let Some(v) = note_save {
            match self.notes.iter().position(|(x, _)| *x == v) {
                Some(i) => self.notes[i].1 = self.bnote_text.clone(),
                None => self.notes.push((v, self.bnote_text.clone())),
            }
            self.save_notes();
            self.bnote_for = None;
            self.bnote_text.clear();
        }
        ui.add_space(12.0);
        card(ui, |ui| {
            title(ui, "Statistics");
            let mut life = [0usize; 4];
            let mut scope = [0usize; 6];
            for v in &vals {
                let d = wnf::decode(*v);
                life[d.lifetime as usize & 3] += 1;
                if (d.scope as usize) < 6 {
                    scope[d.scope as usize] += 1;
                }
            }
            let l: Vec<(String, usize)> = (0..4u8).map(|i| (wnf::lifetime_name(i).to_string(), life[i as usize])).collect();
            let s: Vec<(String, usize)> = (0..6u8).map(|i| (wnf::scope_name(i).to_string(), scope[i as usize])).filter(|x| x.1 > 0).collect();
            stats_bars(ui, "By lifetime", &l);
            ui.add_space(8.0);
            stats_bars(ui, "By scope", &s);
            let mut tags: Vec<(String, usize)> = Vec::new();
            for v in &vals {
                let d = wnf::decode(*v);
                let t = wnf::ascii_tag(&d).unwrap_or_else(|| String::from("(no tag)"));
                match tags.iter_mut().find(|x| x.0 == t) {
                    Some(x) => x.1 += 1,
                    None => tags.push((t, 1)),
                }
            }
            tags.sort_by(|a, b| b.1.cmp(&a.1));
            tags.truncate(8);
            ui.add_space(8.0);
            stats_bars(ui, "By ASCII tag (top 8)", &tags);
        });
        ui.add_space(12.0);
        card(ui, |ui| {
            title(ui, "Export");
            if ui.button("Copy table as Markdown").clicked() {
                let rows: Vec<(u64, String)> = vals.iter().map(|v| (*v, self.name_for(*v).map(|x| x.0).unwrap_or_default())).collect();
                ui.ctx().copy_text(report::table(&rows));
                self.status = String::from("Markdown table copied");
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.batch_path).desired_width(ui.available_width() - 80.0));
                if ui.button("Save").clicked() {
                    let mut out = String::from("state_name,version,lifetime,scope,permanent,unique,known_name\n");
                    for v in &vals {
                        let d = wnf::decode(*v);
                        out.push_str(&format!(
                            "0x{:016X},{},{},{},{},0x{:X},{}\n",
                            v,
                            d.version,
                            wnf::lifetime_name(d.lifetime),
                            wnf::scope_name(d.scope),
                            d.permanent as u8,
                            d.unique,
                            self.name_for(*v).map(|x| x.0).unwrap_or_default()
                        ));
                    }
                    self.status = match std::fs::write(self.batch_path.trim(), out) {
                        Ok(_) => format!("Saved {} rows to {}", vals.len(), self.batch_path.trim()),
                        Err(e) => format!("Cannot save: {}", e),
                    };
                }
            });
            if !self.status.is_empty() {
                ui.label(RichText::new(self.status.clone()).size(12.0).color(DIM));
            }
        });
        if let Some(v) = pick {
            self.input = format!("0x{:016X}", v);
            self.tab = Tab::Decoder;
        }
        if let Some((is_a, v)) = cmp_pick {
            if is_a {
                self.cmp_a = format!("0x{:016X}", v);
            } else {
                self.cmp_b = format!("0x{:016X}", v);
            }
            self.tab = Tab::Compare;
        }
    }

    fn names_ui(&mut self, ui: &mut egui::Ui) {

        card(ui, |ui| {
            title(ui, "Search known names");
            ui.add(egui::TextEdit::singleline(&mut self.names_filter).hint_text("name or hex").desired_width(f32::INFINITY));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.add_name).hint_text("new name").desired_width(260.0));
                ui.add(egui::TextEdit::singleline(&mut self.add_value).hint_text("0x...").desired_width(180.0));
                if ui.button("Add").clicked() {
                    let n = self.add_name.trim().to_string();
                    let parsed = wnf::parse_hex(self.add_value.trim());
                    if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                        self.status = String::from("Name must be letters, digits and underscores.");
                    } else if let Some(v) = parsed {
                        if known::KNOWN.iter().any(|k| k.value == v) || self.custom.iter().any(|(_, x)| *x == v) {
                            self.status = String::from("That value is already in the list.");
                        } else {
                            self.custom.push((n.clone(), v));
                            let line = format!("{},0x{:016X}\n", n, v);
                            let ok = std::fs::OpenOptions::new()
                                .create(true)
                                .append(true)
                                .open("wnflens_names.txt")
                                .and_then(|mut f| std::io::Write::write_all(&mut f, line.as_bytes()));
                            self.status = match ok {
                                Ok(_) => format!("Added {} and saved it to wnflens_names.txt", n),
                                Err(_) => format!("Added {} for this session; could not save the file", n),
                            };
                            self.add_name.clear();
                            self.add_value.clear();
                        }
                    } else {
                        self.status = String::from("Value must be a hex number.");
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Save all as names file").clicked() {
                    let mut txt = String::new();
                    for k in known::KNOWN {
                        txt.push_str(&format!("{},0x{:016X}\n", k.name, k.value));
                    }
                    for (n, v) in &self.custom {
                        txt.push_str(&format!("{},0x{:016X}\n", n, v));
                    }
                    self.status = match std::fs::write("wnflens_names.txt", txt) {
                        Ok(_) => String::from("Saved wnflens_names.txt next to the program. Edit it, then load it back."),
                        Err(e) => format!("Cannot save: {}", e),
                    };
                }
                if ui.button("Save your names").clicked() {
                    let mut txt = String::new();
                    for (n, v) in &self.custom {
                        txt.push_str(&format!("{},0x{:016X}\n", n, v));
                    }
                    self.status = match std::fs::write("wnflens_mynames.txt", txt) {
                        Ok(_) => format!("Saved {} of your own name(s) to wnflens_mynames.txt", self.custom.len()),
                        Err(e) => format!("Cannot save: {}", e),
                    };
                }
                if ui.button("All into Batch").clicked() {
                    let mut added = 0usize;
                    let mut vals: Vec<u64> = known::KNOWN.iter().map(|k| k.value).collect();
                    vals.extend(self.custom.iter().map(|(_, v)| *v));
                    for v in vals {
                        let s = format!("0x{:016X}", v);
                        if !self.batch.contains(&s) {
                            if !self.batch.is_empty() {
                                self.batch.push('\n');
                            }
                            self.batch.push_str(&s);
                            added += 1;
                        }
                    }
                    self.status = format!("Added {} value(s) to Batch.", added);
                }
                if ui.button("Load names file").clicked() {
                    match std::fs::read_to_string("wnflens_names.txt") {
                        Ok(t) => {
                            let names = known::parse_names_file(&t);
                            let fresh: Vec<(String, u64)> = names
                                .into_iter()
                                .filter(|(_, v)| !known::KNOWN.iter().any(|k| k.value == *v))
                                .collect();
                            self.status = format!("Loaded {} extra name(s) from wnflens_names.txt", fresh.len());
                            self.custom = fresh;
                        }
                        Err(e) => self.status = format!("Cannot load: {}", e),
                    }
                }
            });
        });
        ui.add_space(12.0);
        let f = self.names_filter.trim().to_lowercase();
        let mut all: Vec<(String, u64, String)> = if self.names_mine_only { Vec::new() } else { known::KNOWN
            .iter()
            .map(|k| (k.name.to_string(), k.value, if k.desc.is_empty() { k.source.to_string() } else { format!("{}. {}", k.desc, k.source) }))
            .collect()
        };
        for (n, v) in &self.custom {
            all.push((n.clone(), *v, "your names file".to_string()));
        }
        match self.names_sort {
            1 => all.sort_by(|a, b| a.1.cmp(&b.1)),
            2 => all.sort_by(|a, b| a.2.cmp(&b.2)),
            _ => all.sort_by(|a, b| a.0.cmp(&b.0)),
        }
        let mut pick = None;
        card(ui, |ui| {
            ui.horizontal(|ui| {
                title(ui, "Names");
                ui.label(RichText::new(format!("{} known + {} yours", known::KNOWN.len(), self.custom.len())).size(12.0).color(DIM));
                ui.checkbox(&mut self.names_mine_only, "Yours only");
                ui.label(RichText::new("Sort:").size(12.0).color(DIM));
                let opts = ["Name", "Value", "Source"];
                egui::ComboBox::from_id_salt("nsort")
                    .selected_text(opts[self.names_sort.min(opts.len() - 1)])
                    .show_ui(ui, |ui| {
                        for (i, o) in opts.iter().enumerate() {
                            ui.selectable_value(&mut self.names_sort, i, *o);
                        }
                    });
                if ui.small_button("Filtered into Batch").clicked() {
                    let mut added = 0usize;
                    for (name, v, _) in &all {
                        let hex = format!("0x{:016x}", v);
                        if !f.is_empty() && !name.to_lowercase().contains(&f) && !hex.contains(&f) {
                            continue;
                        }
                        let s = format!("0x{:016X}", v);
                        if !self.batch.contains(&s) {
                            if !self.batch.is_empty() {
                                self.batch.push('\n');
                            }
                            self.batch.push_str(&s);
                            added += 1;
                        }
                    }
                    self.status = format!("Added {} filtered value(s) to Batch.", added);
                }
                if ui.small_button("Save filtered").clicked() {
                    let mut txt = String::new();
                    let mut n = 0usize;
                    for (name, v, _) in &all {
                        let hex = format!("0x{:016x}", v);
                        if !f.is_empty() && !name.to_lowercase().contains(&f) && !hex.contains(&f) {
                            continue;
                        }
                        txt.push_str(&format!("{},0x{:016X}\n", name, v));
                        n += 1;
                    }
                    self.status = match std::fs::write("wnflens_names_filtered.txt", txt) {
                        Ok(_) => format!("Saved {} name(s) to wnflens_names_filtered.txt", n),
                        Err(e) => format!("Cannot save: {}", e),
                    };
                }
            });
            for (n, v, s) in all {
                let hex = format!("0x{:016x}", v);
                if !f.is_empty() && !n.to_lowercase().contains(&f) && !hex.contains(&f) {
                    continue;
                }
                ui.horizontal(|ui| {
                    if ui.add(egui::Label::new(RichText::new(&n).monospace().color(ACC)).sense(egui::Sense::click())).clicked() {
                        pick = Some(v);
                    }
                    if ui.small_button("Copy value").clicked() {
                        ui.ctx().copy_text(format!("0x{:016X}", v));
                        self.status = String::from("Value copied");
                    }
                });
                ui.label(RichText::new(format!("{}   {}", hex, s)).size(12.0).color(DIM));
                ui.separator();
            }
        });
        if let Some(v) = pick {
            self.input = format!("0x{:016X}", v);
            self.tab = Tab::Decoder;
        }
    }

    fn builder_ui(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| {
            title(ui, "Build a state name from fields");
            egui::Grid::new("bgrid").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
                ui.label("Version");
                ui.add(egui::DragValue::new(&mut self.b_version).range(0..=15));
                ui.end_row();
                ui.label("Lifetime");
                egui::ComboBox::from_id_salt("life")
                    .selected_text(format!("{} · {}", self.b_life, wnf::lifetime_name(self.b_life)))
                    .show_ui(ui, |ui| {
                        for i in 0..4u8 {
                            ui.selectable_value(&mut self.b_life, i, format!("{} · {}", i, wnf::lifetime_name(i)));
                        }
                    });
                ui.end_row();
                ui.label("Data scope");
                egui::ComboBox::from_id_salt("scope")
                    .selected_text(format!("{} · {}", self.b_scope, wnf::scope_name(self.b_scope)))
                    .show_ui(ui, |ui| {
                        for i in 0..6u8 {
                            ui.selectable_value(&mut self.b_scope, i, format!("{} · {}", i, wnf::scope_name(i)));
                        }
                    });
                ui.end_row();
                ui.label("Permanent data");
                ui.checkbox(&mut self.b_perm, "");
                ui.end_row();
                ui.label("Unique (hex)");
                ui.add(egui::TextEdit::singleline(&mut self.b_unique).font(egui::FontId::monospace(16.0)));
                ui.end_row();
            });
            ui.add_space(8.0);
            if ui.button("Random unique").clicked() {
                let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| (d.subsec_nanos() as u64) ^ d.as_secs()).unwrap_or(0);
                let mut x = t.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(0x6A09E667F3BCC909);
                x ^= x >> 29;
                x = x.wrapping_mul(0xBF58476D1CE4E5B9);
                x ^= x >> 32;
                self.b_unique = format!("{:X}", x & ((1u64 << 53) - 1));
                self.status = String::from("Random 53-bit unique value filled in.");
            }
            let mut kn_pick = None;
            egui::ComboBox::from_id_salt("knload")
                .selected_text("Load fields from a known name")
                .show_ui(ui, |ui| {
                    for k in known::KNOWN {
                        if ui.button(k.name).clicked() {
                            kn_pick = Some(k.value);
                        }
                    }
                });
            if let Some(x) = kn_pick {
                let d = wnf::decode(x);
                self.b_version = d.version;
                self.b_life = d.lifetime;
                self.b_scope = d.scope;
                self.b_perm = d.permanent;
                self.b_unique = format!("{:X}", d.unique);
                self.status = String::from("Builder fields loaded from the known name.");
            }
        });
        ui.add_space(12.0);
        let u = wnf::parse_hex(&self.b_unique);
        card(ui, |ui| {
            title(ui, "Result");
            match u {
                Some(u) if u < (1u64 << 53) => {
                    let raw = wnf::encode(self.b_version, self.b_life, self.b_scope, self.b_perm, u);
                    let s = format!("0x{:016X}", raw);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(s.clone()).monospace().size(28.0).color(ACC));
                        copy_button(ui, &s);
                    });
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("Before XOR: 0x{:016X}", raw ^ wnf::STATE_KEY)).monospace().color(DIM));
                    ui.add_space(8.0);
                    bits_view(ui, raw ^ wnf::STATE_KEY);
                    ui.add_space(8.0);
                    if ui.button("Open in Decoder").clicked() {
                        self.input = s;
                        self.tab = Tab::Decoder;
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Make a series:").size(12.0).color(DIM));
                        ui.add(egui::DragValue::new(&mut self.b_series).range(1..=64));
                        if ui.button("Add to Batch").clicked() {
                            let n = self.b_series as u64;
                            if u + n <= (1u64 << 53) {
                                for i in 0..n {
                                    let raw = wnf::encode(self.b_version, self.b_life, self.b_scope, self.b_perm, u + i);
                                    if !self.batch.is_empty() {
                                        self.batch.push('\n');
                                    }
                                    self.batch.push_str(&format!("0x{:016X}", raw));
                                }
                                self.status = format!("Added {} value(s) to Batch.", n);
                            } else {
                                self.status = String::from("The series would exceed the 53-bit unique field.");
                            }
                        }
                    });
                }
                _ => {
                    ui.label(RichText::new("Unique must be hex and fit in 53 bits.").color(RED));
                }
            }
        });
    }
}

fn pattern_hits(data: &[u8], pat: &str) -> Vec<usize> {
    let mut p: Vec<Option<u8>> = Vec::new();
    for t in pat.split(|c: char| c.is_whitespace() || c == ',') {
        if t.is_empty() {
            continue;
        }
        if t == "??" || t == "?" {
            p.push(None);
        } else if t.len() == 2 {
            match u8::from_str_radix(t, 16) {
                Ok(b) => p.push(Some(b)),
                Err(_) => return Vec::new(),
            }
        } else {
            return Vec::new();
        }
    }
    if p.is_empty() || data.len() < p.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    'outer: for i in 0..=data.len() - p.len() {
        for (j, w) in p.iter().enumerate() {
            if let Some(b) = w {
                if data[i + j] != *b {
                    continue 'outer;
                }
            }
        }
        out.push(i);
        if out.len() >= 200 {
            break;
        }
    }
    out
}

fn hex_view_ui(ui: &mut egui::Ui, data: &[u8], off: usize) {
    let start = off.saturating_sub(64) & !15;
    let end = (off + 72).min(data.len());
    let hl = Color32::from_rgb(40, 110, 90);
    let mut i = start;
    while i < end {
        let e = (i + 16).min(end);
        let mut hx = String::new();
        let mut asc = String::new();
        for j in i..e {
            hx.push_str(&format!("{:02x} ", data[j]));
            asc.push(if data[j].is_ascii_graphic() || data[j] == b' ' { data[j] as char } else { '.' });
        }
        let j0 = off.max(i);
        let j1 = (off + 8).min(e);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(RichText::new(format!("{:08x}  ", i)).monospace().size(12.0).color(DIM));
            if j0 < j1 {
                let a = (j0 - i) * 3;
                let b = (j1 - i) * 3;
                ui.label(RichText::new(&hx[..a]).monospace().size(12.0));
                ui.label(RichText::new(&hx[a..b]).monospace().size(12.0).background_color(hl).color(Color32::WHITE));
                ui.label(RichText::new(format!("{:<width$}", &hx[b..], width = 48 - b)).monospace().size(12.0));
                ui.label(RichText::new("  ").monospace().size(12.0));
                ui.label(RichText::new(&asc[..j0 - i]).monospace().size(12.0));
                ui.label(RichText::new(&asc[j0 - i..j1 - i]).monospace().size(12.0).background_color(hl).color(Color32::WHITE));
                ui.label(RichText::new(&asc[j1 - i..]).monospace().size(12.0));
            } else {
                ui.label(RichText::new(format!("{:<48}  {}", hx, asc)).monospace().size(12.0));
            }
        });
        i += 16;
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let dropped: Vec<String> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.as_ref().map(|p| p.to_string_lossy().to_string()))
                .collect()
        });
        if let Some(p) = dropped.first() {
            if self.tab == Tab::Scan {
                self.scan_path = p.clone();
                self.run_scan();
            } else {
                self.handle_path(p);
            }
        }
        let tab_pick = ctx.input(|i| {
            if !i.modifiers.ctrl {
                return None;
            }
            let keys = [
                (egui::Key::Num1, 0usize),
                (egui::Key::Num2, 1),
                (egui::Key::Num3, 2),
                (egui::Key::Num4, 3),
                (egui::Key::Num5, 4),
                (egui::Key::Num6, 5),
                (egui::Key::Num7, 6),
                (egui::Key::Num8, 7),
                (egui::Key::Num9, 8),
                (egui::Key::Num0, 9),
            ];
            keys.iter().find(|(k, _)| i.key_pressed(*k)).map(|(_, n)| *n)
        });
        if let Some(n) = tab_pick {
            let tabs = [Tab::Decoder, Tab::Builder, Tab::Batch, Tab::Names, Tab::Hive, Tab::Browse, Tab::Compare, Tab::Data, Tab::Guide, Tab::Online];
            if let Some(t) = tabs.get(n) {
                self.tab = t.clone();
            }
        }
        let now = self.settings_text();
        if now != self.saved {
            let _ = std::fs::write("wnflens_settings.txt", &now);
            self.saved = now;
        }
        let rect = ctx.screen_rect();
        let t_now = ctx.input(|i| i.time);
        let bg_p = ctx.layer_painter(egui::LayerId::background());
        bg_p.rect_filled(rect, 0.0, BG);
        for i in 0..70u64 {
            let sx = (i.wrapping_mul(2654435761) % 1000) as f32 / 1000.0;
            let sy = (i.wrapping_mul(40503) % 1000) as f32 / 1000.0;
            let spd = 6.0 + (i % 5) as f64 * 4.0;
            let sway = ((t_now * 0.4 + i as f64).sin() * 8.0) as f32;
            let x = (sx * rect.width() + sway).rem_euclid(rect.width().max(1.0));
            let y = (sy * rect.height() - (t_now * spd) as f32).rem_euclid(rect.height().max(1.0));
            let tw = 0.35 + 0.65 * (t_now * 0.9 + i as f64 * 1.7).sin().abs() as f32;
            let r = 1.0 + (i % 3) as f32 * 0.6;
            let c = if i % 4 == 0 {
                Color32::from_rgba_unmultiplied(255, 107, 74, (100.0 * tw) as u8)
            } else {
                Color32::from_rgba_unmultiplied(150, 110, 190, (70.0 * tw) as u8)
            };
            bg_p.circle_filled(egui::pos2(rect.left() + x, rect.top() + y), r, c);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        egui::TopBottomPanel::bottom("foot").frame(egui::Frame::new().fill(Color32::from_rgba_unmultiplied(14, 8, 22, 220))).show(ctx, |ui| {
            ui.label(RichText::new("● offline · static · nothing is executed · drop a file on the window").size(12.0).color(ACC));
        });
        egui::SidePanel::left("rail")
            .exact_width(158.0)
            .frame(egui::Frame::new().fill(Color32::from_rgba_unmultiplied(19, 11, 29, 240)).inner_margin(14.0))
            .show(ctx, |ui| {
                ui.label(RichText::new("WNF").size(22.0).strong().color(ACC));
                ui.label(RichText::new("lens").size(22.0).strong().color(INK));
                ui.label(RichText::new("v1").size(12.0).color(ACC));
                ui.add_space(16.0);
                let items: [(Tab, &str, &str); 11] = [
                    (Tab::Decoder, "\u{25C6}", "Decoder"),
                    (Tab::Builder, "\u{25B2}", "Builder"),
                    (Tab::Batch, "\u{25A0}", "Batch"),
                    (Tab::Names, "\u{2605}", "Names"),
                    (Tab::Hive, "\u{25BC}", "Hive"),
                    (Tab::Browse, "\u{25B6}", "Browser"),
                    (Tab::Scan, "\u{25C7}", "Scan"),
                    (Tab::Compare, "\u{25C0}", "Compare"),
                    (Tab::Data, "\u{25CF}", "Data"),
                    (Tab::Guide, "\u{25CB}", "Guide"),
                    (Tab::Online, "\u{25AA}", "Online"),
                ];
                for (t, g, n) in items {
                    let on = self.tab == t;
                    let _ = g;
                    let txt = format!("  {}", n);
                    let b = egui::Button::new(RichText::new(txt).size(14.5).color(if on { INK } else { DIM }))
                        .fill(if on { Color32::from_rgba_unmultiplied(255, 107, 74, 38) } else { Color32::TRANSPARENT })
                        .corner_radius(10.0);
                    if ui.add_sized([ui.available_width(), 32.0], b).clicked() {
                        self.tab = t;
                    }
                    ui.add_space(2.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        if ui.small_button("A-").clicked() {
                            self.zoom = (self.zoom - 0.1).max(0.7);
                            ctx.set_zoom_factor(self.zoom);
                        }
                        if ui.small_button("A+").clicked() {
                            self.zoom = (self.zoom + 0.1).min(2.0);
                            ctx.set_zoom_factor(self.zoom);
                        }
                    });
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(16.0)).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                Tab::Decoder => self.decoder_ui(ui),
                Tab::Builder => self.builder_ui(ui),
                Tab::Batch => self.batch_ui(ui),
                Tab::Names => self.names_ui(ui),
                Tab::Hive => self.hive_ui(ui),
                Tab::Browse => self.browse_ui(ui),
                Tab::Scan => self.scan_ui(ui),
                Tab::Online => self.online_ui(ui),
                Tab::Compare => self.compare_ui(ui),
                Tab::Data => self.data_ui(ui),
                Tab::Guide => guide_ui(ui, &mut self.guide_q),
            });
        });
    }
}

fn interpretation_rows(ui: &mut egui::Ui, b: &[u8]) {
    for (k, v) in inspect::interpret(b) {
        ui.horizontal(|ui| {
            ui.add_sized([150.0, 18.0], egui::Label::new(RichText::new(k).color(DIM)));
            let shown: String = if v.chars().count() > 120 { v.chars().take(120).collect::<String>() + "..." } else { v };
            ui.add(egui::Label::new(RichText::new(shown).monospace()).truncate());
        });
    }
}

fn guide_ui(ui: &mut egui::Ui, q: &mut String) {
    card(ui, |ui| {
        title(ui, "Search the guide");
        ui.add(egui::TextEdit::singleline(q).hint_text("for example registry, scope, lifetime").desired_width(f32::INFINITY));
    });
    ui.add_space(10.0);
    let query = q.trim().to_lowercase();
    let items: [(&str, &str); 13] = [
        ("What is WNF", "Windows Notification Facility is a publish and subscribe channel inside Windows. A state name identifies a channel, and each channel can hold a small block of state data."),
        ("The number is encoded", "A state name is a 64-bit number. XOR it with 0x41C64E6DA3BC0074 and it becomes a bit field: Version 4 bits, Lifetime 2 bits, Data scope 4 bits, Permanent data 1 bit, Unique 53 bits."),
        ("Lifetime", "Well-Known: predefined by Windows. Permanent: survives reboot, stored in the registry. Persistent: lives until reboot. Temporary: lives as long as the creating process."),
        ("Scope", "System, Session, User, Process, Machine, Physical Machine. Session, User and Process scopes keep separate data per session ID, user SID or process."),
        ("Well-known tags", "Well-known names carry a 4-character ASCII tag in the high bytes, for example BOOT in WNF_BOOT_DIRTY_SHUTDOWN."),
        ("Limits of this tool", "WNFlens decodes structure and shows names that public research documents. It does not guess what unknown names or their data mean."),
        ("Where Windows stores WNF in the registry", "Under HKLM\\SYSTEM: ControlSet001 and ControlSet002\\Control\\Notifications, and Control\\Notifications. Under HKLM\\SOFTWARE: Microsoft\\Windows NT\\CurrentVersion\\Notifications and VolatileNotifications. These paths come from the open source wnf crate documentation on docs.rs."),
        ("The data next to a name", "Each state name can hold a small block of bytes, the state data. Public research documents the meaning of that data for only a few names. The Data page shows every plain reading of the bytes, numbers, dates, text, without guessing what they mean."),
        ("Scanning a file", "The Scan page reads a file and looks for byte patterns that could be encoded state names. A candidate is only a guess: a file can contain the same bytes by chance. Values matching documented names are marked as known; everything else is labeled a candidate."),
        ("Reading a hive offline", "The Registry hive page opens a hive file copied from a Windows machine and reads it as data. Nothing is written back and Windows is never needed. The browser walks keys and values; the scan lists the values stored under the documented WNF keys."),
        ("The sources behind this tool", "The bit layout and the XOR key come from the Black Hat USA 2018 talk by Viala and Ionescu, the Trail of Bits blog (Yarden Shafir, 2023), the pwnedcoffee WNF Chronicles, the Quarkslab blog, and the open source wnf crate documentation on docs.rs. Every known name in the list cites its source next to it."),
        ("About WNFlens", "WNFlens is a small offline viewer for Windows Notification Facility state names. It decodes their documented structure, shows names from public research, reads registry hive files as plain data, and scans files for byte patterns. It never executes anything, never writes to a hive, and never uploads what you analyze. Its version number is shown at the top left of the window."),
        ("Keyboard shortcuts", "Hold Ctrl and press a number to jump between tabs: 1 Decoder, 2 Builder, 3 Batch, 4 Known names, 5 Hive, 6 Hive browser, 7 Compare, 8 Data, 9 Guide, 0 Online."),
    ];
    let mut shown = 0usize;
    for (t, d) in items {
        if !query.is_empty() && !t.to_lowercase().contains(&query) && !d.to_lowercase().contains(&query) {
            continue;
        }
        shown += 1;
        card(ui, |ui| {
            ui.label(RichText::new(t).strong().color(ACC));
            ui.add_space(4.0);
            ui.label(d);
        });
        ui.add_space(10.0);
    }
    if !query.is_empty() {
        ui.label(RichText::new(format!("{} of {} topics match", shown, items.len())).size(12.0).color(DIM));
    }
}

fn main() -> eframe::Result {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 900.0]).with_min_inner_size([520.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native("WNFlens", opts, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
