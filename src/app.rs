use crate::db;
use crate::logic::{self, Game, Player};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Galley, Mesh, Pos2, Rect, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, ViewportCommand, pos2, text::LayoutJob, text::TextFormat, vec2,
};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

// Palette from the original stylesheet.
const BG_BODY: Color32 = Color32::from_rgb(0x06, 0x04, 0x02);
const BG_GLOW: Color32 = Color32::from_rgb(0x1c, 0x14, 0x08);
const BG_PANEL: Color32 = Color32::from_rgb(0x04, 0x06, 0x0a);
const BG_BTN: Color32 = Color32::from_rgb(0x13, 0x10, 0x08);
const BG_BTN_HOVER: Color32 = Color32::from_rgb(0x1e, 0x1a, 0x0c);
const BG_TOPBAR: Color32 = Color32::from_rgb(0x18, 0x12, 0x07);
const BG_INPUT: Color32 = Color32::from_rgb(0x02, 0x03, 0x04);
const RED: Color32 = Color32::from_rgb(0x8a, 0x1e, 0x0a);
const RED_BRIGHT: Color32 = Color32::from_rgb(0xb8, 0x2e, 0x14);
const RED_DIM: Color32 = Color32::from_rgb(0x3a, 0x10, 0x06);
const OLIVE: Color32 = Color32::from_rgb(0x48, 0x48, 0x20);
const OLIVE_BRIGHT: Color32 = Color32::from_rgb(0x68, 0x68, 0x30);
const OLIVE_TEXT: Color32 = Color32::from_rgb(0xac, 0xa8, 0x38);
const OLIVE_HI: Color32 = Color32::from_rgb(0xcc, 0xc0, 0x50);
const OLIVE_DIM: Color32 = Color32::from_rgb(0x2c, 0x2c, 0x12);
const GREEN: Color32 = Color32::from_rgb(0x3e, 0xb8, 0x2e);
const GREEN_DIM: Color32 = Color32::from_rgb(0x1e, 0x60, 0x14);
const FRAME: Color32 = Color32::from_rgb(0x1e, 0x16, 0x08);
const COMPUTER_C: Color32 = Color32::from_rgb(0x4e, 0x60, 0x58);

const TEAM_NAMES: [&str; 2] = ["Alpha", "Bravo"];

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Form,
    Display,
    Result,
    History,
}

enum Action {
    Spin,
    ReSpin,
    Confirm,
    Record(Option<u8>),
    ShowHistory,
    Back,
}

pub struct BarabanApp {
    conn: Result<Connection, String>,
    screen: Screen,
    /// Screen to return to when leaving History.
    back_to: Screen,
    players_text: String,
    maps_text: String,
    /// Computers to add, 0 to 3.
    computers: usize,
    error: String,
    current: Option<Game>,
    players: Vec<String>,
    pool: Vec<String>,
    prev_teams: Vec<Vec<String>>,
    winner: Option<u8>,
    history: Vec<Game>,
    shot: Option<PathBuf>,
    frames: u32,
    shot_done: Arc<AtomicBool>,
}

impl BarabanApp {
    pub fn new(ctx: &egui::Context, db_path: &Path, shot: Option<PathBuf>) -> Self {
        style(ctx);
        let conn = db_path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .map_err(|e| e.to_string())
            .and_then(|_| db::open(db_path).map_err(|e| e.to_string()))
            .map_err(|e| format!("Can't open {}: {e}", db_path.display()));
        let setting = |k| conn.as_ref().ok().and_then(|c| db::get_setting(c, k)).unwrap_or_default();
        let mut app = Self {
            players_text: setting("players"),
            maps_text: setting("maps"),
            computers: setting("computers").parse().unwrap_or(0).min(3),
            conn,
            screen: Screen::Form,
            back_to: Screen::Form,
            error: String::new(),
            current: None,
            players: Vec::new(),
            pool: Vec::new(),
            prev_teams: Vec::new(),
            winner: None,
            history: Vec::new(),
            shot,
            frames: 0,
            shot_done: Arc::new(AtomicBool::new(false)),
        };
        app.refresh_history();
        if let Err(e) = &app.conn {
            app.error = e.clone();
        }
        app
    }

    fn refresh_history(&mut self) {
        if let Ok(c) = &self.conn {
            match db::list_games(c) {
                Ok(h) => self.history = h,
                Err(e) => self.error = format!("Loading history failed: {e}"),
            }
        }
    }

    fn save_setting(&mut self, key: &str, value: &str) {
        if let Ok(c) = &self.conn
            && let Err(e) = db::set_setting(c, key, value)
        {
            self.error = format!("Saving failed: {e}");
        }
    }

    /// Generates and stores a draft game, avoiding the previous spin's map and
    /// the last played one unless nothing else is left.
    fn spin(&mut self, prev_map: Option<String>) -> Result<Game, String> {
        let conn = self.conn.as_mut().map_err(|e| e.clone())?;
        let last = db::last_played_map(conn).map_err(|e| e.to_string())?;
        let maps = logic::fresh_maps(
            &self.pool,
            &[prev_map.as_deref().unwrap_or(""), last.as_deref().unwrap_or("")],
        );
        let (teams, map) = logic::generate(&self.players, &maps, &self.prev_teams);
        let game = Game {
            id: uuid::Uuid::new_v4().to_string(),
            map,
            teams,
            created_at: db::now(),
            winning_team: None,
        };
        db::create_game(conn, &game).map_err(|e| format!("Spin failed: {e}"))?;
        self.prev_teams = game.teams.iter().map(|t| t.iter().map(|p| p.name.clone()).collect()).collect();
        Ok(game)
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Spin => {
                self.error.clear();
                let players = logic::parse_players(&self.players_text);
                let maps = logic::parse_maps(&self.maps_text);
                if players.is_empty() || maps.is_empty() {
                    self.error = "Enter at least one operative and one battleground".into();
                    return;
                }
                let mut seen = std::collections::HashSet::new();
                if let Some(dup) = players.iter().find(|p| !seen.insert(p.as_str())) {
                    self.error = format!("{dup} is listed twice");
                    return;
                }
                let players = logic::with_computers(&players, self.computers);
                if players.len() < 2 || players.iter().all(|p| logic::is_computer(p)) {
                    self.error = "Not enough players for two teams".into();
                    return;
                }
                let (slots, has_computer) = logic::slots_for(&players);
                let mut pool: Vec<String> = Vec::new();
                for m in maps.iter().filter(|m| logic::map_fits(m, slots, has_computer)) {
                    let name = logic::map_name(m);
                    if !name.is_empty() && !pool.contains(&name) {
                        pool.push(name);
                    }
                }
                if pool.is_empty() {
                    self.error = format!(
                        "No battleground fits {slots} slots{}",
                        if has_computer { " with a Computer — (t) maps excluded" } else { "" }
                    );
                    return;
                }
                self.players = players;
                self.pool = pool;
                let prev_map = self.current.as_ref().map(|g| g.map.clone());
                match self.spin(prev_map) {
                    Ok(g) => {
                        self.current = Some(g);
                        self.screen = Screen::Display;
                    }
                    Err(e) => self.error = e,
                }
            }
            Action::ReSpin => {
                let prev_map = self.current.as_ref().map(|g| g.map.clone());
                match self.spin(prev_map) {
                    Ok(g) => {
                        self.error.clear();
                        self.current = Some(g);
                    }
                    Err(e) => self.error = e,
                }
            }
            Action::Confirm => {
                self.error.clear();
                self.winner = None;
                self.screen = Screen::Result;
            }
            Action::Record(winner) => {
                self.error.clear();
                if let (Some(g), Ok(c)) = (&self.current, &self.conn)
                    && let Err(e) = db::record_result(c, &g.id, winner)
                {
                    self.error = format!("Recording result failed: {e}");
                    return;
                }
                self.refresh_history();
                self.current = None;
                self.screen = Screen::Form;
            }
            Action::ShowHistory => {
                self.refresh_history();
                if self.screen != Screen::History {
                    self.back_to = self.screen;
                }
                self.screen = Screen::History;
            }
            Action::Back => {
                self.error.clear();
                self.screen = self.back_to;
            }
        }
    }

    fn screenshot_tick(&mut self, ctx: &egui::Context) {
        let Some(path) = self.shot.clone() else { return };
        ctx.request_repaint();
        self.frames += 1;
        if self.shot_done.load(Ordering::SeqCst) || self.frames > 1200 {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if self.frames == 120 {
            let done = self.shot_done.clone();
            ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                let bytes: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = image::save_buffer(
                    &path,
                    &bytes,
                    img.width() as u32,
                    img.height() as u32,
                    image::ColorType::Rgba8,
                ) {
                    eprintln!("screenshot: {e}");
                }
                done.store(true, Ordering::SeqCst);
            })));
        }
    }
}

impl eframe::App for BarabanApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.screenshot_tick(&ctx);
        paint_background(ui);
        let mut action = None;

        // Top bar (the original's whole window sits inside a 2px frame)
        let top = egui::Panel::top("top")
            .exact_size(102.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_TOPBAR)
                    .inner_margin(egui::Margin { left: 14, right: 14, top: 0, bottom: 2 })
                    .outer_margin(egui::Margin { left: 2, right: 2, top: 2, bottom: 0 }),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 14.0;
                    let (logo, _) = ui.allocate_exact_size(vec2(68.0, 68.0), Sense::hover());
                    let p = ui.painter();
                    p.circle(logo.center(), 34.0, Color32::from_rgb(0x0a, 0x08, 0x06), Stroke::new(1.0, OLIVE));
                    for (line, dy) in [("SC", -9.0), ("BW", 9.0)] {
                        p.text(logo.center() + vec2(0.0, dy), Align2::CENTER_CENTER, line, FontId::proportional(16.6), OLIVE_TEXT);
                    }
                    label_glow(ui, "BARABAN", 43.0, OLIVE_HI, 9.5);
                    label(ui, "TEAM GENERATOR", 18.5, GREEN_DIM, true, 4.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if button(ui, "History", false, true, 24.0).clicked() {
                            action = Some(Action::ShowHistory);
                        }
                        let state = match self.screen {
                            Screen::Form => "CONFIGURE MATCH",
                            Screen::Display => "REVIEW TEAMS",
                            Screen::Result => "RECORD RESULT",
                            Screen::History => "MATCH HISTORY",
                        };
                        label(ui, state, 19.2, GREEN_DIM, true, 2.9);
                    });
                });
            })
            .response
            .rect;
        let p = ui.painter();
        gradient_v(p, Rect::from_min_size(top.left_bottom(), vec2(top.width(), 24.0)), RED.gamma_multiply(0.3), Color32::TRANSPARENT);
        p.hline(top.x_range(), top.bottom() - 1.0, Stroke::new(2.0, RED));

        // Action bar: inside the content padding, like the original.
        let bar = egui::Panel::bottom("actions")
            .exact_size(78.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(0x16, 0x11, 0x07))
                    .inner_margin(egui::Margin { left: 10, right: 10, top: 2, bottom: 0 })
                    .outer_margin(egui::Margin { left: 12, right: 12, top: 0, bottom: 2 }),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (status, color, spacing) = if !self.error.is_empty() {
                        (format!("⚠ {}", self.error), RED_BRIGHT, 1.0)
                    } else {
                        let status = match self.screen {
                            Screen::Form => "Ready — configure operatives and battlegrounds".to_string(),
                            Screen::Display => "Teams generated — re-spin or confirm to proceed".to_string(),
                            Screen::Result => "Select the victorious team and record result".to_string(),
                            Screen::History => {
                                let n = self.history.len();
                                format!("{n} game{} recorded", if n == 1 { "" } else { "s" })
                            }
                        };
                        (status, GREEN_DIM, 2.9)
                    };
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        match self.screen {
                            Screen::Form => {
                                if button(ui, "Spin", true, true, 27.0).clicked() {
                                    action = Some(Action::Spin);
                                }
                                ui.add_space(12.0);
                                self.computers_dropdown(ui);
                            }
                            Screen::Display => {
                                if button(ui, "Confirm & Play", true, true, 27.0).clicked() {
                                    action = Some(Action::Confirm);
                                }
                                if button(ui, "Re-Spin", false, true, 27.0).clicked() {
                                    action = Some(Action::ReSpin);
                                }
                            }
                            Screen::Result => {
                                if button(ui, "Record Result", true, self.winner.is_some(), 27.0).clicked() {
                                    action = Some(Action::Record(self.winner));
                                }
                                if button(ui, "Skip", false, true, 27.0).clicked() {
                                    action = Some(Action::Record(None));
                                }
                            }
                            Screen::History => {
                                if button(ui, "Back", true, true, 27.0).clicked() {
                                    action = Some(Action::Back);
                                }
                            }
                        }
                        // The status takes what the controls leave and is cut with "…" in a narrow window.
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            let mut job = LayoutJob::default();
                            job.append(&status, 0.0, fmt(19.2, color, true, spacing));
                            job.wrap = egui::text::TextWrapping::truncate_at_width((ui.available_width() - 12.0).max(0.0));
                            let g = ui.fonts_mut(|f| f.layout_job(job));
                            ui.add(egui::Label::new(g).selectable(false));
                        });
                    });
                });
            })
            .response
            .rect;
        let p = ui.painter();
        gradient_v(p, Rect::from_min_max(pos2(bar.left(), bar.top() - 24.0), bar.left_top() + vec2(bar.width(), 0.0)), Color32::TRANSPARENT, RED.gamma_multiply(0.3));
        p.hline(bar.x_range(), bar.top() + 1.0, Stroke::new(2.0, RED));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 8 }))
            .show(ui, |ui| match self.screen {
                Screen::Form => self.form_ui(ui),
                Screen::Display => self.display_ui(ui),
                Screen::Result => self.result_ui(ui),
                Screen::History => self.history_ui(ui),
            });

        // Window frame
        let r = ui.ctx().content_rect();
        ui.painter().rect_stroke(r.shrink(1.0), 0.0, Stroke::new(2.0, FRAME), StrokeKind::Inside);

        if let Some(a) = action {
            self.act(a);
        }
    }
}

// ---------------------------------------------------------------- screens

impl BarabanApp {
    fn form_ui(&mut self, ui: &mut Ui) {
        let players = logic::parse_players(&self.players_text);
        let maps = logic::parse_maps(&self.maps_text);
        let (slots, has_computer) = logic::slots_for(&logic::with_computers(&players, self.computers));
        let fitting = maps.iter().filter(|m| logic::map_fits(m, slots, has_computer)).count();
        let (left, right) = two_columns(ui.available_rect_before_wrap());
        ui.allocate_rect(ui.available_rect_before_wrap(), Sense::hover());

        let body = panel(ui, left, false, "Operatives", &format!("{} listed", players.len()));
        if editor(ui, body, "players", &mut self.players_text, "Alpha\nBravo\nCharlie\nDelta", None) {
            let t = self.players_text.clone();
            self.save_setting("players", &t);
        }
        let body = panel(ui, right, false, "Battlegrounds", &format!("{fitting} of {} playable", maps.len()));
        let fits = move |line: &str| line.trim().is_empty() || logic::is_map_line(line) && logic::map_fits(line.trim(), slots, has_computer);
        if editor(ui, body, "maps", &mut self.maps_text, "Lost Temple\nBloodBath (4)\nDestination (t)", Some(&fits)) {
            let t = self.maps_text.clone();
            self.save_setting("maps", &t);
        }
    }

    /// "Computers" label and dropdown, styled like the buttons; for a right-to-left layout.
    fn computers_dropdown(&mut self, ui: &mut Ui) {
        let item = |n: usize| {
            egui::RichText::new(n.to_string()).font(FontId::new(27.0, FontFamily::Name("semibold".into()))).color(OLIVE_TEXT)
        };
        let before = self.computers;
        ui.scope(|ui| {
            ui.spacing_mut().interact_size.y = 56.0;
            ui.spacing_mut().button_padding = vec2(16.0, 0.0);
            egui::ComboBox::from_id_salt("computers").width(84.0).selected_text(item(before)).show_ui(ui, |ui| {
                ui.spacing_mut().interact_size.y = 40.0;
                ui.spacing_mut().button_padding = vec2(12.0, 0.0);
                for n in 0..=3 {
                    ui.selectable_value(&mut self.computers, n, item(n));
                }
            });
        });
        ui.add_space(6.0);
        label(ui, "COMPUTERS", 19.2, GREEN_DIM, true, 2.9);
        if self.computers != before {
            self.save_setting("computers", &self.computers.to_string());
        }
    }

    fn display_ui(&mut self, ui: &mut Ui) {
        let Some(game) = &self.current else { return };
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        let banner = Rect::from_min_size(full.min, vec2(full.width(), 52.0));
        let p = ui.painter();
        gradient_v(p, banner, Color32::from_rgb(0x0e, 0x0c, 0x08), BG_BODY);
        p.hline(banner.x_range(), banner.bottom(), Stroke::new(1.0, RED_DIM));
        // Label and map name on one line.
        let l = text(ui, "THEATER OF OPERATIONS", 17.6, GREEN_DIM, true, 3.9);
        let v = text(ui, &game.map.to_uppercase(), 30.4, OLIVE_HI, false, 2.4);
        let (lw, cy) = (l.size().x, banner.center().y);
        ui.painter().galley(pos2(banner.left() + 12.0, cy - l.size().y / 2.0), l, GREEN_DIM);
        ui.painter().galley(pos2(banner.left() + 24.0 + lw, cy - v.size().y / 2.0), v, OLIVE_HI);

        let rest = Rect::from_min_max(pos2(full.left(), banner.bottom() + 8.0), full.max);
        let (l, r) = two_columns(rest);
        for (i, rect) in [l, r].into_iter().enumerate() {
            let team = &game.teams[i];
            let body = panel(ui, rect, false, &format!("Team {}", TEAM_NAMES[i]), &format!("{} players", team.len()));
            player_rows(ui, body, team, &format!("disp{i}"));
        }
    }

    fn result_ui(&mut self, ui: &mut Ui) {
        let Some(game) = &self.current else { return };
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        let g = text(ui, "CHOOSE WINNER", 51.0, OLIVE_HI, false, 12.8);
        let title_h = g.size().y + 16.0;
        let at = pos2(full.center().x - g.size().x / 2.0, full.top() + 10.0);
        glow(ui.painter(), at, &g, OLIVE_HI, 0.6);
        ui.painter().galley(at, g, OLIVE_HI);

        let rest = Rect::from_min_max(pos2(full.left(), full.top() + title_h), full.max);
        let (l, r) = two_columns(rest);
        let mut clicked = None;
        for (i, rect) in [l, r].into_iter().enumerate() {
            let selected = self.winner == Some(i as u8 + 1);
            let resp = ui.interact(rect, ui.scope_id().with(("team", i)), Sense::click());
            if resp.clicked() {
                clicked = Some(i as u8 + 1);
            }
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            // Victory strip above the header, lit only for the chosen team.
            let strip = Rect::from_min_size(rect.min, vec2(rect.width(), 34.0));
            let inner = Rect::from_min_max(pos2(rect.left(), strip.bottom()), rect.max);
            let team = &game.teams[i];
            let body = panel(ui, inner, selected, &format!("Team {}", TEAM_NAMES[i]), &format!("{} players", team.len()));
            let p = ui.painter();
            p.rect_filled(strip, 0.0, BG_PANEL);
            if selected {
                gradient_h(p, strip, RED.gamma_multiply(0.35), Color32::TRANSPARENT);
                let g = text(ui, "▶ VICTORY", 18.6, RED_BRIGHT, true, 4.6);
                ui.painter().galley(pos2(strip.left() + 12.0, strip.center().y - g.size().y / 2.0), g, RED_BRIGHT);
            }
            let p = ui.painter();
            p.hline(strip.x_range(), strip.bottom(), Stroke::new(1.0, RED_DIM));
            p.vline(rect.left() + 1.0, rect.y_range(), Stroke::new(2.0, if selected { RED_BRIGHT } else { RED_DIM }));
            if selected {
                p.rect_stroke(rect.expand(2.0), 0.0, Stroke::new(2.0, RED.gamma_multiply(0.5)), StrokeKind::Outside);
            } else if resp.hovered() {
                p.rect_stroke(rect, 0.0, Stroke::new(1.0, OLIVE_DIM), StrokeKind::Inside);
            }
            // Map row, then players.
            let map_row = Rect::from_min_size(body.min, vec2(body.width(), 84.0));
            map_caption(ui, map_row.left_top() + vec2(12.0, 8.0), &game.map);
            ui.painter().hline(map_row.x_range(), map_row.bottom(), Stroke::new(1.0, Color32::from_black_alpha(90)));
            let players = Rect::from_min_max(pos2(body.left(), map_row.bottom()), body.max);
            player_rows(ui, players, team, &format!("res{i}"));
        }
        if let Some(w) = clicked {
            self.winner = Some(w);
        }
    }

    fn history_ui(&mut self, ui: &mut Ui) {
        if self.history.is_empty() {
            let full = ui.available_rect_before_wrap();
            ui.allocate_rect(full, Sense::hover());
            let g = text(ui, "NO GAMES RECORDED YET", 22.4, GREEN_DIM, true, 4.5);
            let c = full.center();
            ui.painter().galley(c - g.size() / 2.0, g, GREEN_DIM);
            return;
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            for game in &self.history {
                history_entry(ui, game);
            }
        });
    }
}

// ---------------------------------------------------------------- drawing helpers

fn style(ctx: &egui::Context) {
    // The original's fonts (SIL OFL, see assets/); egui's own fonts stay as fallback for symbols.
    let mut fonts = egui::FontDefinitions::default();
    for (name, data, family) in [
        ("rajdhani", &include_bytes!("../assets/Rajdhani-Bold.ttf")[..], FontFamily::Proportional),
        ("sharetech", &include_bytes!("../assets/ShareTechMono-Regular.ttf")[..], FontFamily::Monospace),
        ("rajdhani-semibold", &include_bytes!("../assets/Rajdhani-SemiBold.ttf")[..], FontFamily::Name("semibold".into())),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(data)));
        fonts.families.entry(family).or_default().insert(0, name.into());
    }
    // Symbols missing from the semibold face fall back to the regular stack.
    let prop = fonts.families[&FontFamily::Proportional].clone();
    fonts.families.entry(FontFamily::Name("semibold".into())).or_default().extend(prop);
    ctx.set_fonts(fonts);
    // The original's race icons, kept in egui's memory under the race name for `race_icon`.
    for (race, png) in [
        ("Terran", &include_bytes!("../assets/race-terran.png")[..]),
        ("Protoss", &include_bytes!("../assets/race-protoss.png")[..]),
        ("Zerg", &include_bytes!("../assets/race-zerg.png")[..]),
        ("Random", &include_bytes!("../assets/race-random.png")[..]),
    ] {
        let img = image::load_from_memory(png).expect("bundled icon").to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let img = egui::ColorImage::from_rgba_unmultiplied(size, &img);
        let tex = ctx.load_texture(race, img, egui::TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(race), tex));
    }
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.visuals = egui::Visuals::dark();
        let v = &mut s.visuals;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, FRAME);
        v.panel_fill = Color32::TRANSPARENT;
        v.extreme_bg_color = BG_INPUT;
        v.override_text_color = None;
        v.selection.bg_fill = Color32::from_rgb(0x30, 0x40, 0x18);
        v.selection.stroke = Stroke::new(1.0, OLIVE_BRIGHT);
        v.text_cursor.stroke = Stroke::new(2.0, GREEN);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
            w.corner_radius = CornerRadius::ZERO;
            w.expansion = 0.0;
        }
        v.widgets.inactive.weak_bg_fill = BG_BTN;
        v.widgets.hovered.weak_bg_fill = BG_BTN_HOVER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, OLIVE_BRIGHT);
        v.widgets.active.weak_bg_fill = Color32::from_rgb(0x24, 0x1e, 0x0c);
        v.widgets.active.bg_stroke = Stroke::new(1.0, OLIVE_HI);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.fg_stroke.color = OLIVE_TEXT;
        }
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, OLIVE);
        v.widgets.open.weak_bg_fill = BG_BTN_HOVER;
        v.widgets.open.bg_stroke = Stroke::new(1.0, OLIVE_BRIGHT);
        v.menu_corner_radius = CornerRadius::ZERO;
        v.window_fill = BG_BTN;
        v.window_stroke = Stroke::new(1.0, OLIVE_BRIGHT);
        s.spacing.scroll.bar_width = 5.0;
        s.spacing.scroll.floating = false;
    });
}

fn font(size: f32, mono: bool) -> FontId {
    FontId::new(size, if mono { FontFamily::Monospace } else { FontFamily::Proportional })
}

fn fmt(size: f32, color: Color32, mono: bool, spacing: f32) -> TextFormat {
    TextFormat { font_id: font(size, mono), color, extra_letter_spacing: spacing, ..Default::default() }
}

fn text(ui: &Ui, s: &str, size: f32, color: Color32, mono: bool, spacing: f32) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.append(s, 0.0, fmt(size, color, mono, spacing));
    ui.fonts_mut(|f| f.layout_job(job))
}

fn label(ui: &mut Ui, s: &str, size: f32, color: Color32, mono: bool, spacing: f32) {
    let g = text(ui, s, size, color, mono, spacing);
    ui.add(egui::Label::new(g).selectable(false));
}

/// Soft halo like the original's CSS text-shadow: the text repeated faintly around itself.
fn glow(p: &egui::Painter, pos: Pos2, g: &Arc<Galley>, color: Color32, strength: f32) {
    for r in [2.0_f32, 4.0, 7.0] {
        for i in 0..12 {
            let a = i as f32 * std::f32::consts::TAU / 12.0;
            let c = color.gamma_multiply(strength / (r * 3.0));
            p.galley_with_override_text_color(pos + vec2(a.cos(), a.sin()) * r, g.clone(), c);
        }
    }
}

fn label_glow(ui: &mut Ui, s: &str, size: f32, color: Color32, spacing: f32) {
    let g = text(ui, s, size, color, false, spacing);
    let (r, _) = ui.allocate_exact_size(g.size(), Sense::hover());
    glow(ui.painter(), r.min, &g, color, 0.3);
    ui.painter().galley(r.min, g, color);
}

fn button(ui: &mut Ui, s: &str, primary: bool, enabled: bool, size: f32) -> egui::Response {
    let color = if primary { OLIVE_HI } else { OLIVE_TEXT };
    let mut job = LayoutJob::default();
    let mut f = fmt(size, color, false, size * 0.14);
    f.font_id.family = FontFamily::Name("semibold".into());
    job.append(&s.to_uppercase(), 0.0, f);
    let g = ui.fonts_mut(|fo| fo.layout_job(job));
    let w = g.size().x + 64.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, 56.0), if enabled { Sense::click() } else { Sense::hover() });
    let resp = if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
    let hot = enabled && resp.hovered();
    let fade = if enabled { 1.0 } else { 0.38 };
    let p = ui.painter();
    p.rect_filled(r, 0.0, if hot { BG_BTN_HOVER } else { BG_BTN });
    let border = if hot || primary { OLIVE_BRIGHT } else { OLIVE };
    p.rect_stroke(r, 0.0, Stroke::new(1.0, border.gamma_multiply(fade)), StrokeKind::Inside);
    let pos = r.center() - g.size() / 2.0;
    let tc = if hot { OLIVE_HI } else { color }.gamma_multiply(fade);
    glow(p, pos, &g, tc, if primary { 0.25 } else { 0.15 });
    p.galley_with_override_text_color(pos, g, tc);
    resp
}

fn paint_background(ui: &Ui) {
    let r = ui.ctx().content_rect();
    let p = ui.painter();
    p.rect_filled(r, 0.0, BG_BODY);
    // Warm glow from the top-left, like the original radial gradient.
    let mut mesh = Mesh::default();
    mesh.colored_vertex(r.left_top(), BG_GLOW);
    mesh.colored_vertex(r.right_top(), Color32::from_rgb(0x0c, 0x08, 0x04));
    mesh.colored_vertex(r.right_bottom(), BG_BODY);
    mesh.colored_vertex(r.left_bottom(), Color32::from_rgb(0x0c, 0x08, 0x04));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(mesh);
}

fn gradient(p: &egui::Painter, r: Rect, a: Color32, b: Color32, vertical: bool) {
    let mut mesh = Mesh::default();
    let (c1, c2) = if vertical { (a, a) } else { (a, b) };
    let (c3, c4) = if vertical { (b, b) } else { (b, a) };
    mesh.colored_vertex(r.left_top(), c1);
    mesh.colored_vertex(r.right_top(), c2);
    mesh.colored_vertex(r.right_bottom(), c3);
    mesh.colored_vertex(r.left_bottom(), c4);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(mesh);
}

fn gradient_v(p: &egui::Painter, r: Rect, top: Color32, bottom: Color32) {
    gradient(p, r, top, bottom, true);
}

fn gradient_h(p: &egui::Painter, r: Rect, left: Color32, right: Color32) {
    gradient(p, r, left, right, false);
}

fn two_columns(r: Rect) -> (Rect, Rect) {
    let w = (r.width() - 8.0) / 2.0;
    (
        Rect::from_min_size(r.min, vec2(w, r.height())),
        Rect::from_min_max(pos2(r.left() + w + 8.0, r.top()), r.max),
    )
}

/// Dark panel with a header (title left, meta right); returns the body rect.
fn panel(ui: &Ui, r: Rect, selected: bool, title: &str, meta: &str) -> Rect {
    let p = ui.painter();
    p.rect_filled(r, 0.0, BG_PANEL);
    p.hline(r.x_range(), r.top(), Stroke::new(1.0, OLIVE_DIM));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_rgb(0x0c, 0x0a, 0x06)), StrokeKind::Inside);
    p.vline(r.left() + 1.0, r.y_range(), Stroke::new(2.0, if selected { RED_BRIGHT } else { RED_DIM }));
    let hd = Rect::from_min_size(r.min, vec2(r.width(), 49.0));
    gradient_v(p, hd.shrink2(vec2(2.0, 1.0)), Color32::from_rgb(0x1a, 0x16, 0x08), Color32::from_rgb(0x0e, 0x0c, 0x08));
    p.hline(hd.x_range(), hd.bottom(), Stroke::new(1.0, RED_DIM));
    let t = text(ui, &title.to_uppercase(), 28.0, OLIVE_HI, false, 4.5);
    glow(p, pos2(hd.left() + 12.0, hd.center().y - t.size().y / 2.0), &t, OLIVE_HI, 0.2);
    p.galley(pos2(hd.left() + 12.0, hd.center().y - t.size().y / 2.0), t, OLIVE_HI);
    let m = text(ui, meta, 19.2, GREEN_DIM, true, 2.3);
    p.galley(pos2(hd.right() - 12.0 - m.size().x, hd.center().y - m.size().y / 2.0), m, GREEN_DIM);
    Rect::from_min_max(pos2(r.left() + 2.0, hd.bottom() + 1.0), r.max)
}

fn map_caption(ui: &Ui, at: Pos2, map: &str) {
    let l = text(ui, "THEATER OF OPERATIONS", 17.6, GREEN_DIM, true, 3.9);
    let h = l.size().y;
    ui.painter().galley(at, l, GREEN_DIM);
    let v = text(ui, &map.to_uppercase(), 30.4, OLIVE_HI, false, 2.4);
    ui.painter().galley(at + vec2(0.0, h + 3.0), v, OLIVE_HI);
}

fn race_color(race: &str) -> Color32 {
    match race {
        "Terran" => Color32::from_rgb(0xcc, 0x38, 0x20),
        "Protoss" => Color32::from_rgb(0xcc, 0xbc, 0x20),
        "Zerg" => Color32::from_rgb(0x8e, 0x30, 0xbc),
        "Random" => GREEN,
        _ => COMPUTER_C,
    }
}

/// Round race badge: tinted circle with the race's icon.
fn race_icon(p: &egui::Painter, c: Pos2, race: &str, fade: f32) {
    let col = race_color(race).gamma_multiply(fade);
    p.circle(c, 22.0, col.gamma_multiply(0.14), Stroke::new(1.0, col));
    if let Some(tex) = p.ctx().data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::unique(race))) {
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        p.image(tex.id(), Rect::from_center_size(c, vec2(28.0, 28.0)), uv, Color32::WHITE.gamma_multiply(fade));
    }
}

/// One player line: badge, name, race label at the right.
fn player_line(ui: &Ui, r: Rect, pl: &Player, fade: f32) {
    let p = ui.painter();
    race_icon(p, pos2(r.left() + 12.0 + 22.0, r.center().y), &pl.race, fade);
    let computer = logic::is_computer(&pl.name);
    let mut f = fmt(25.0, if computer { COMPUTER_C } else { GREEN }.gamma_multiply(fade), true, 0.0);
    f.italics = computer;
    let mut job = LayoutJob::default();
    job.append(&pl.name, 0.0, f);
    let name = ui.fonts_mut(|fo| fo.layout_job(job));
    p.galley(pos2(r.left() + 12.0 + 44.0 + 9.0, r.center().y - name.size().y / 2.0), name, GREEN);
    let rl = text(ui, &pl.race, 19.2, GREEN_DIM.gamma_multiply(fade), true, 1.0);
    p.galley(pos2(r.right() - 12.0 - rl.size().x, r.center().y - rl.size().y / 2.0), rl, GREEN_DIM);
}

fn player_rows(ui: &mut Ui, body: Rect, team: &[Player], id: &str) {
    let mut child = ui.new_child(UiBuilder::new().max_rect(body).id_salt(id));
    egui::ScrollArea::vertical().id_salt(id).auto_shrink(false).show(&mut child, |ui| {
        for (i, pl) in team.iter().enumerate() {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
            if resp.hovered() {
                ui.painter().rect_filled(r, 0.0, Color32::from_rgb(0x09, 0x0c, 0x10));
            }
            player_line(ui, r, pl, 1.0);
            if i + 1 < team.len() {
                ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, Color32::from_black_alpha(90)));
            }
        }
    });
}

/// Multiline input inside a panel body; maps get unplayable and "#" commented lines struck out.
/// Returns true when the text changed.
fn editor(ui: &mut Ui, body: Rect, id: &str, text_buf: &mut String, hint: &str, fits: Option<&dyn Fn(&str) -> bool>) -> bool {
    let area = body.shrink(8.0);
    let mut child = ui.new_child(UiBuilder::new().max_rect(area).id_salt(id));
    let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap: f32| {
        let mut job = LayoutJob::default();
        let s = buf.as_str();
        let lines: Vec<&str> = s.split('\n').collect();
        for (i, line) in lines.iter().enumerate() {
            let mut f = fmt(25.6, GREEN, true, 0.0);
            f.line_height = Some(44.8);
            if fits.is_some_and(|ok| !ok(line)) {
                f.color = GREEN.gamma_multiply(0.35);
                f.strikethrough = Stroke::new(1.5, GREEN.gamma_multiply(0.35));
            }
            let piece = if i + 1 < lines.len() { format!("{line}\n") } else { line.to_string() };
            job.append(&piece, 0.0, f);
        }
        job.wrap.max_width = wrap;
        ui.fonts_mut(|f| f.layout_job(job))
    };
    let p = child.painter();
    p.rect_filled(area, 0.0, BG_INPUT);
    let mut changed = false;
    egui::ScrollArea::vertical().id_salt(id).auto_shrink(false).show(&mut child, |ui| {
        let edit = egui::TextEdit::multiline(text_buf)
            .id_salt(id)
            .font(font(25.6, true))
            .text_color(GREEN)
            .hint_text(egui::RichText::new(hint).font(font(25.6, true)).color(GREEN_DIM.gamma_multiply(0.55)))
            .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 8)))
            .desired_width(f32::INFINITY)
            .min_size(vec2(area.width() - 8.0, area.height()))
            .layouter(&mut layouter);
        let resp = ui.add(edit);
        changed = resp.changed();
        let focused = resp.has_focus();
        ui.painter().rect_stroke(
            area,
            0.0,
            Stroke::new(1.0, if focused { OLIVE_BRIGHT } else { OLIVE_DIM }),
            StrokeKind::Inside,
        );
    });
    changed
}

fn fmt_date(utc: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(utc)
        .map(|d| d.with_timezone(&chrono::Local).format("%-d %b %Y  %H:%M").to_string())
        .unwrap_or_else(|_| utc.to_string())
}

fn history_entry(ui: &mut Ui, g: &Game) {
    const META: f32 = 42.0;
    const TEAM_HD: f32 = 42.0;
    const ROW: f32 = 50.0;
    let rows = g.teams.iter().map(Vec::len).max().unwrap_or(0) as f32;
    let h = META + 6.0 + TEAM_HD + rows * ROW + 8.0;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 0.0, BG_PANEL);
    p.hline(r.x_range(), r.top(), Stroke::new(1.0, OLIVE_DIM));
    p.vline(r.left() + 1.0, r.y_range(), Stroke::new(2.0, RED_DIM));

    // Meta line: date, SKIPPED badge, map at the right.
    let meta = Rect::from_min_size(r.min + vec2(2.0, 1.0), vec2(r.width() - 2.0, META));
    gradient_v(p, meta, Color32::from_rgb(0x1a, 0x16, 0x08), Color32::from_rgb(0x0e, 0x0c, 0x08));
    p.hline(meta.x_range(), meta.bottom(), Stroke::new(1.0, RED_DIM));
    let d = text(ui, &fmt_date(&g.created_at), 19.2, GREEN_DIM, true, 1.5);
    let mut x = meta.left() + 12.0;
    let cy = meta.center().y;
    let dw = d.size().x;
    p.galley(pos2(x, cy - d.size().y / 2.0), d, GREEN_DIM);
    x += dw + 12.0;
    if g.winning_team.is_none() {
        let s = text(ui, "SKIPPED", 17.6, COMPUTER_C, true, 3.2);
        let br = Rect::from_min_size(pos2(x, cy - s.size().y / 2.0 - 2.0), s.size() + vec2(10.0, 4.0));
        p.rect_stroke(br, 0.0, Stroke::new(1.0, COMPUTER_C), StrokeKind::Inside);
        p.galley(br.min + vec2(5.0, 2.0), s, COMPUTER_C);
    }
    let m = text(ui, &g.map.to_uppercase(), 25.6, OLIVE_HI, false, 2.6);
    p.galley(pos2(meta.right() - 12.0 - m.size().x, cy - m.size().y / 2.0), m, OLIVE_HI);

    // Two team columns.
    let teams = Rect::from_min_max(pos2(r.left() + 2.0, meta.bottom() + 6.0), r.max);
    let w = teams.width() / 2.0;
    for (i, team) in g.teams.iter().enumerate() {
        let col = Rect::from_min_size(pos2(teams.left() + w * i as f32, teams.top() - 6.0), vec2(w, teams.height() + 6.0));
        let winner = g.winning_team == Some(i as u8 + 1);
        let loser = g.winning_team.is_some() && !winner;
        let fade = if loser { 0.38 } else { 1.0 };
        if winner {
            gradient_h(p, col, Color32::from_rgba_unmultiplied(200, 192, 80, 15), Color32::TRANSPARENT);
        }
        if i == 0 {
            p.vline(col.right(), col.y_range(), Stroke::new(1.0, Color32::from_black_alpha(100)));
        }
        let hd = Rect::from_min_size(pos2(col.left(), teams.top()), vec2(w, TEAM_HD));
        let mut hx = hd.left() + 12.0;
        if winner {
            let c = text(ui, "★", 27.0, OLIVE_HI, false, 0.0);
            let cw = c.size().x;
            p.galley(pos2(hx, hd.center().y - c.size().y / 2.0), c, OLIVE_HI);
            hx += cw + 6.0;
        }
        let name_c = if loser { OLIVE_TEXT } else { OLIVE_HI }.gamma_multiply(fade);
        let t = text(ui, &format!("TEAM {}", TEAM_NAMES[i].to_uppercase()), 24.0, name_c, false, 3.4);
        p.galley(pos2(hx, hd.center().y - t.size().y / 2.0), t, name_c);
        p.hline(hd.x_range(), hd.bottom(), Stroke::new(1.0, Color32::from_black_alpha(80)));
        for (j, pl) in team.iter().enumerate() {
            let row = Rect::from_min_size(pos2(col.left(), hd.bottom() + 2.0 + ROW * j as f32), vec2(w, ROW));
            player_line(ui, row, pl, fade);
        }
    }
}
