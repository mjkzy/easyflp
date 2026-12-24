use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use easyflp::{info, ops, presets};
use mike_ui::canvas;
use mike_ui::clip;
use mike_ui::color::{accent, amber, green, ink, red, set_accent};
use mike_ui::icons::{draw_icon, Icon};
use mike_ui::identity::Identity;
use mike_ui::motion::mix;
use mike_ui::settings::{Appearance, ZoomChange};
use mike_ui::shell::{self, App, Shell, WindowOptions};
use mike_ui::storage;
use mike_ui::text::{Align, Weight};
use mike_ui::ui::{Area, Placement, Scroll, Ui, PAGE_TITLE, PILL_HEIGHT, SECONDARY, SECONDARY_TEXT, WINDOW_TITLE};
use mike_ui::widgets::{Pill, SEGMENT_HEIGHT, WINDOW_BUTTON_HEIGHT};
use tiny_skia::Pixmap;
use winit::event::{KeyEvent, MouseButton};
use winit::event_loop::EventLoopProxy;
use winit::keyboard::{Key, NamedKey};

const ACCENT: [u8; 3] = [0xE8, 0x6A, 0xC4];
const CONTENT_WIDTH: f32 = 860.0;
const LABEL_WIDTH: f32 = 150.0;
const BODY_TEXT: f32 = 15.0;
const LINE: f32 = 24.0;
const GROUP_LABEL: f32 = 0.38;
const STAGE_BASE: (f32, f32) = (1020.0, 680.0);
const STAGE_MOST: f32 = 1.5;
const TARGETS: [(ops::Target, &str); 4] = [(ops::Target::Fl20, "v20"), (ops::Target::Fl21, "v21"), (ops::Target::Fl24, "v24"), (ops::Target::Fl10, "v10")];
const FL10_NOTE: &str = "experimental, loses inserts above 99, slots 9 and 10, send levels, clip fades and newer plugin states";

const EXPORT_LABEL: &str = "export .fst";

const REVEAL_LABEL: &str = if cfg!(target_os = "macos") {
    "show in finder"
} else if cfg!(windows) {
    "show in explorer"
} else {
    "show in folder"
};

#[derive(Clone, Copy, PartialEq)]
pub enum Control {
    Minimize,
    Maximize,
    Close,
    Home,
    Open,
    Target(usize),
    Convert,
    Export,
    Clean,
    Reveal,
    Changes,
    PageScroll,
}

pub enum Event {
    Loaded(u64, Result<ops::LoadedProject, String>),
    Wrote(u64, Result<ops::ConvertDone, String>),
    Exported(u64, Result<Option<ops::Presets>, String>),
}

struct Line {
    name: String,
    detail: String,
}

struct Group {
    title: String,
    lines: Vec<Line>,
}

struct Project {
    name: String,
    subtitle: String,
    targets: Vec<usize>,
    hostile: usize,
    readable: bool,
    exports: bool,
    facts: Vec<(&'static str, String)>,
    groups: Vec<Group>,
}

enum Outcome {
    Saved { name: String, path: PathBuf, presets: Option<String>, cleaned: bool, notes: Vec<String>, warnings: Vec<String> },
    Failed(String),
}

pub struct Application {
    ui: Ui<Control>,
    identity: Identity,
    appearance: Appearance,
    proxy: EventLoopProxy<Event>,
    maximized: bool,
    chrome_scale: f32,
    started: Instant,
    loaded: Option<Arc<ops::LoadedProject>>,
    project: Option<Project>,
    loading: Option<String>,
    open_error: Option<String>,
    target: usize,
    working: bool,
    outcome: Option<Outcome>,
    changes_open: bool,
    page: Scroll,
    grab: f32,
    generation: u64,
}

fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

fn tempo(bpm: f64) -> String {
    let text = format!("{bpm:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    format!("{text} bpm")
}

fn project_from(loaded: &ops::LoadedProject) -> Project {
    let i = &loaded.info;
    let mut subtitle = format!("fl studio {}", i.version);
    if !loaded.flp.is_project() {
        subtitle.push_str(&format!(", {}", loaded.flp.kind_name()));
    }
    let targets = (0..TARGETS.len()).filter(|&index| TARGETS[index].0.applicable(i.major, i.minor)).collect();

    let mut facts = vec![("tempo", tempo(i.tempo)), ("time signature", format!("{}/{}", i.timesig.0, i.timesig.1))];
    let mut clips = Vec::new();
    if i.audio_clips > 0 {
        clips.push(count(i.audio_clips, "audio clip", "audio clips"));
    }
    if i.pattern_clips > 0 {
        clips.push(count(i.pattern_clips, "pattern clip", "pattern clips"));
    }
    if !clips.is_empty() {
        facts.push(("playlist", format!("{} on {}", clips.join(", "), count(i.lanes_used, "track", "tracks"))));
    }
    if !i.title.is_empty() {
        facts.insert(0, ("title", i.title.clone()));
    }

    let mut groups = Vec::new();
    if !i.channels.is_empty() {
        let lines = i
            .channels
            .iter()
            .map(|c| {
                let kind = info::kind_name(c.kind);
                let plugin = c.kind == 2 && !c.detail.is_empty() && c.detail != c.name;
                let detail = if plugin { format!("{kind} ({})", c.detail) } else { kind.to_string() };
                Line { name: c.name.clone(), detail }
            })
            .collect();
        groups.push(Group { title: format!("channels ({})", i.channels.len()), lines });
    }
    let used: Vec<_> = i.patterns.iter().filter(|p| p.notes > 0 || p.name.is_some()).collect();
    if !used.is_empty() {
        let lines = used
            .iter()
            .map(|p| Line { name: p.name.clone().unwrap_or_else(|| format!("pattern {}", p.id)), detail: count(p.notes, "note", "notes") })
            .collect();
        groups.push(Group { title: format!("patterns ({})", used.len()), lines });
    }
    if !i.effects.is_empty() {
        let lines = i.effects.iter().map(|e| Line { name: e.name.clone(), detail: format!("insert {}, slot {}", e.insert, e.slot) }).collect();
        groups.push(Group { title: format!("mixer effects ({})", i.effects.len()), lines });
    }

    Project {
        name: file_name(&loaded.path),
        subtitle,
        targets,
        hostile: loaded.hostile_bitmaps,
        readable: loaded.roundtrip_ok,
        exports: loaded.roundtrip_ok && !presets::mixer_presets(&loaded.flp).is_empty(),
        facts,
        groups,
    }
}

fn presets_text(presets: &ops::Presets) -> String {
    format!("{} in {}", count(presets.count, "mixer preset", "mixer presets"), file_name(&presets.folder))
}

fn show_in_file_manager(path: &Path) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(format!("/select,{}", path.display().to_string().replace('/', "\\"))).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg("-R").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(path.parent().unwrap_or(Path::new("."))).spawn();
}

impl Application {
    pub fn new(proxy: EventLoopProxy<Event>, initial: Option<PathBuf>) -> Application {
        let identity = identity();
        let appearance: Appearance = storage::load(&identity.data_folder().join("appearance.json"));
        set_accent(ACCENT);
        appearance.apply();
        let mut application = Application {
            ui: Ui::new(),
            identity,
            appearance,
            proxy,
            maximized: false,
            chrome_scale: 1.0,
            started: Instant::now(),
            loaded: None,
            project: None,
            loading: None,
            open_error: None,
            target: 0,
            working: false,
            outcome: None,
            changes_open: false,
            page: Scroll::default(),
            grab: 0.0,
            generation: 0,
        };
        if let Some(path) = initial {
            application.open(path);
        }
        application
    }

    fn open(&mut self, path: PathBuf) {
        self.generation += 1;
        self.loading = Some(file_name(&path));
        self.open_error = None;
        let (generation, proxy) = (self.generation, self.proxy.clone());
        std::thread::spawn(move || {
            let _ = proxy.send_event(Event::Loaded(generation, ops::load(&path)));
        });
    }

    fn go_home(&mut self) {
        self.generation += 1;
        self.loaded = None;
        self.project = None;
        self.loading = None;
        self.open_error = None;
        self.outcome = None;
        self.working = false;
        self.changes_open = false;
        self.page.reset();
    }

    fn browse(&mut self) {
        let picked = rfd::FileDialog::new().add_filter("project or preset", &["flp", "fst", "zip"]).pick_file();
        if let Some(path) = picked {
            self.open(path);
        }
    }

    fn write(&mut self, target: ops::Target) {
        let Some(loaded) = self.loaded.clone() else { return };
        if self.working {
            return;
        }
        self.working = true;
        let (generation, proxy) = (self.generation, self.proxy.clone());
        std::thread::spawn(move || {
            let _ = proxy.send_event(Event::Wrote(generation, ops::convert_and_write(&loaded, target)));
        });
    }

    fn convert(&mut self) {
        let Some(project) = &self.project else { return };
        if project.readable && project.targets.contains(&self.target) {
            self.write(TARGETS[self.target].0);
        }
    }

    fn export(&mut self) {
        let Some(loaded) = self.loaded.clone() else { return };
        if self.working || !self.project.as_ref().is_some_and(|project| project.exports) {
            return;
        }
        self.working = true;
        let (generation, proxy) = (self.generation, self.proxy.clone());
        std::thread::spawn(move || {
            let _ = proxy.send_event(Event::Exported(generation, ops::write_presets(&loaded, None)));
        });
    }

    fn save(&self) {
        storage::write_json_soon(&self.identity.data_folder().join("appearance.json"), &self.appearance);
    }

    fn drag_scroll(&mut self) {
        let Some(track) = self.ui.scroll_track(Control::PageScroll) else { return };
        self.page.drag(&track, self.ui.cursor.1, self.grab);
    }

    fn grab_scroll(&mut self) {
        let Some(track) = self.ui.scroll_track(Control::PageScroll) else { return };
        let cursor = self.ui.cursor.1;
        let on_thumb = cursor >= track.thumb_y && cursor < track.thumb_y + track.thumb_h;
        self.grab = if on_thumb { cursor - track.thumb_y } else { track.thumb_h / 2.0 };
        self.ui.dragging = Some(Control::PageScroll);
        self.drag_scroll();
    }

    fn draw_bar(&mut self, frame: &mut Pixmap) {
        let ui = &mut self.ui;
        let s = ui.scale;
        let buttons = ui.window_buttons(frame, self.maximized, Control::Minimize, Control::Maximize, Control::Close);
        let size = 16.0 * s;
        let middle = WINDOW_BUTTON_HEIGHT * s / 2.0;
        let top = ui.text.top_for_middle(middle, size, Weight::Bold);
        let hovered = ui.hover_amount(Control::Home);
        let name_w = ui.text.draw(frame, self.identity.name, 16.0 * s, top, size, Weight::Bold, accent(mix(0.88, 1.0, hovered)), buttons - 32.0 * s, Align::Left);
        if hovered > 0.0 {
            let line_y = (middle + size * 0.62).round();
            canvas::fill_rect(frame, (16.0 * s).round(), line_y, name_w.round(), (1.5 * s).round().max(1.0), accent(hovered));
        }
        ui.push(Area::new(8.0 * s, 0.0, name_w + 16.0 * s, WINDOW_BUTTON_HEIGHT * s), Control::Home);
    }

    fn draw_home(&mut self, frame: &mut Pixmap) {
        let ui = &mut self.ui;
        let s = ui.scale;
        let (width, height) = (ui.width as f32, ui.height as f32);
        let block = 22.0 * s + 12.0 * s + BODY_TEXT * s + 28.0 * s + PILL_HEIGHT * s;
        let mut y = ((WINDOW_BUTTON_HEIGHT * s + height - block) / 2.0).round();
        let wide = width - 64.0 * s;
        ui.text.draw(frame, "drop a project here", 32.0 * s, y, WINDOW_TITLE * s, Weight::Bold, ink(1.0), wide, Align::Center);
        y += 34.0 * s;
        ui.text.draw(frame, ".flp, .fst or .zip", 32.0 * s, y, BODY_TEXT * s, Weight::Regular, ink(SECONDARY), wide, Align::Center);
        y += BODY_TEXT * s + 28.0 * s;
        let label = "open file";
        let button_w = ui.pill_width(label);
        ui.pill(frame, ((width - button_w) / 2.0).round(), y, label, Pill::Filled, true, Control::Open);
        if let Some(error) = &self.open_error {
            y += PILL_HEIGHT * s + 24.0 * s;
            for line in ui.wrap_lines(error, BODY_TEXT * s, (wide).min(560.0 * s), Weight::Regular) {
                ui.text.draw(frame, &line, 32.0 * s, y, BODY_TEXT * s, Weight::Regular, red(1.0), wide, Align::Center);
                y += LINE * s;
            }
        }
    }

    fn draw_page(&mut self, frame: &mut Pixmap) {
        let s = self.ui.scale;
        let width = (self.ui.width as f32 - 64.0 * s).min(CONTENT_WIDTH * s).round();
        let x = ((self.ui.width as f32 - width) / 2.0).round();
        let view = Area::new(0.0, (WINDOW_BUTTON_HEIGHT * s).round(), self.ui.width as f32, self.ui.height as f32 - (WINDOW_BUTTON_HEIGHT * s).round());
        let offset = self.page.value();
        clip::push_clip_faded(frame, view.x, view.y, view.w, view.h, 14.0 * s);
        self.ui.layer = Some(Placement { x: 0.0, y: 0.0, clip: view });
        let top = view.y + 20.0 * s - offset;
        let end = self.draw_content(frame, x, top, width);
        self.ui.layer = None;
        clip::pop_clip();
        let content = end - top + 40.0 * s;
        self.page.limit(content - view.h);
        let stage = self.ui.scale;
        self.ui.scale = self.chrome_scale;
        let right = self.ui.width as f32 - 6.0 * self.chrome_scale;
        self.ui.scrollbar(frame, right, view.y, view.h - 6.0 * self.chrome_scale, content, &self.page, Control::PageScroll);
        self.ui.scale = stage;
    }

    fn draw_content(&mut self, frame: &mut Pixmap, x: f32, mut y: f32, width: f32) -> f32 {
        let s = self.ui.scale;
        let open_w = self.ui.pill_width("open");
        let (name, subtitle) = match (&self.project, &self.loading) {
            (_, Some(name)) => (name.clone(), String::new()),
            (Some(project), None) => (project.name.clone(), project.subtitle.clone()),
            (None, None) => return y,
        };
        let ui = &mut self.ui;
        let fitted = ui.text.fit(&name, PAGE_TITLE * s, Weight::Bold, width - open_w - 24.0 * s).into_owned();
        ui.text.draw(frame, &fitted, x, y, PAGE_TITLE * s, Weight::Bold, ink(1.0), width - open_w - 24.0 * s, Align::Left);
        ui.pill(frame, x + width - open_w, y + 2.0 * s, "open", Pill::Outlined, true, Control::Open);
        y += 44.0 * s;
        if !subtitle.is_empty() {
            ui.text.draw(frame, &subtitle, x, y, BODY_TEXT * s, Weight::Regular, ink(SECONDARY), width, Align::Left);
        }
        y += 40.0 * s;

        if let Some(error) = &self.open_error {
            for line in ui.wrap_lines(error, BODY_TEXT * s, width, Weight::Regular) {
                ui.text.draw(frame, &line, x, y, BODY_TEXT * s, Weight::Regular, red(1.0), width, Align::Left);
                y += LINE * s;
            }
            y += 12.0 * s;
        }

        if self.loading.is_some() {
            let seconds = if mike_ui::motion::still() { 0.0 } else { self.started.elapsed().as_secs_f32() };
            for row in 0..6 {
                let phase = (seconds * 1.6 - row as f32 * 0.35).sin() * 0.5 + 0.5;
                let alpha = mix(0.05, 0.11, phase);
                let top = y + row as f32 * (LINE + 2.0) * s + 6.0 * s;
                canvas::fill_rounded_rect(frame, x, top, 96.0 * s, 12.0 * s, 6.0 * s, ink(alpha));
                let value_w = (width - LABEL_WIDTH * s).min([220.0, 160.0, 300.0, 200.0, 260.0, 180.0][row] * s);
                canvas::fill_rounded_rect(frame, x + LABEL_WIDTH * s, top, value_w, 12.0 * s, 6.0 * s, ink(alpha));
            }
            return y + 6.0 * (LINE + 2.0) * s;
        }
        let Some(project) = &self.project else { return y };

        if project.hostile > 0 {
            let warning = format!("{} (FL 12.5 to 26.1 palette overflow)", count(project.hostile, "hostile bitmap", "hostile bitmaps"));
            let clean_w = ui.pill_width("clean");
            let text_w = ui.text.measure(&warning, BODY_TEXT * s, Weight::Bold).min(width - clean_w - 16.0 * s);
            let middle = y + PILL_HEIGHT * s / 2.0;
            let top = ui.text.top_for_middle(middle, BODY_TEXT * s, Weight::Bold);
            ui.text.draw(frame, &warning, x, top, BODY_TEXT * s, Weight::Bold, red(1.0), text_w, Align::Left);
            ui.pill(frame, x + text_w + 16.0 * s, y, "clean", Pill::Outlined, !self.working, Control::Clean);
            y += PILL_HEIGHT * s + 20.0 * s;
        }

        if !project.readable {
            ui.text.draw(frame, "file not read byte-exact, conversion off", x, y, BODY_TEXT * s, Weight::Regular, red(1.0), width, Align::Left);
            y += LINE * s + 16.0 * s;
        } else if project.targets.is_empty() {
            ui.text.draw(frame, "no older version to convert to", x, y, BODY_TEXT * s, Weight::Regular, ink(SECONDARY), width, Align::Left);
            y += LINE * s + 16.0 * s;
            if project.exports {
                ui.pill(frame, x, y, EXPORT_LABEL, Pill::Outlined, !self.working, Control::Export);
                y += PILL_HEIGHT * s + 16.0 * s;
            }
        } else {
            let labels: Vec<&str> = project.targets.iter().map(|&index| TARGETS[index].1).collect();
            let selected = project.targets.iter().position(|&index| index == self.target);
            let cell = (68.0 * s).round();
            let row_h = SEGMENT_HEIGHT * s;
            let targets = project.targets.clone();
            let picker = ui.segmented(frame, x, y, cell, &labels, selected, move |position| Control::Target(targets[position]));
            let label = if self.working { "converting" } else { "convert" };
            let pill_y = y + (row_h - PILL_HEIGHT * s) / 2.0;
            let convert_x = picker.right() + 12.0 * s;
            let convert_w = ui.pill_width(label);
            ui.pill(frame, convert_x, pill_y, label, Pill::Filled, !self.working, Control::Convert);
            if project.exports {
                ui.pill(frame, convert_x + convert_w + 8.0 * s, pill_y, EXPORT_LABEL, Pill::Outlined, !self.working, Control::Export);
            }
            y += row_h + 10.0 * s;
            if TARGETS[self.target].0 == ops::Target::Fl10 {
                for line in ui.wrap_lines(FL10_NOTE, SECONDARY_TEXT * s, width, Weight::Regular) {
                    ui.text.draw(frame, &line, x, y, SECONDARY_TEXT * s, Weight::Regular, ink(SECONDARY), width, Align::Left);
                    y += 20.0 * s;
                }
            }
            y += 14.0 * s;
        }

        match &self.outcome {
            Some(Outcome::Saved { name, presets, cleaned, notes, warnings, .. }) => {
                let line = format!("saved {name}");
                let reveal_w = ui.pill_width(REVEAL_LABEL);
                let text_w = ui.text.measure(&line, BODY_TEXT * s, Weight::Bold).min(width - reveal_w - 16.0 * s);
                let top = ui.text.top_for_middle(y + PILL_HEIGHT * s / 2.0, BODY_TEXT * s, Weight::Bold);
                ui.text.draw(frame, &line, x, top, BODY_TEXT * s, Weight::Bold, green(1.0), text_w, Align::Left);
                ui.pill(frame, x + text_w + 16.0 * s, y, REVEAL_LABEL, Pill::Outlined, true, Control::Reveal);
                y += PILL_HEIGHT * s + 12.0 * s;
                if let Some(presets) = presets {
                    for line in ui.wrap_lines(presets, BODY_TEXT * s, width, Weight::Regular) {
                        ui.text.draw(frame, &line, x, y, BODY_TEXT * s, Weight::Regular, ink(1.0), width, Align::Left);
                        y += LINE * s;
                    }
                    y += 4.0 * s;
                }
                for warning in warnings {
                    for line in ui.wrap_lines(warning, BODY_TEXT * s, width, Weight::Regular) {
                        ui.text.draw(frame, &line, x, y, BODY_TEXT * s, Weight::Regular, amber(1.0), width, Align::Left);
                        y += LINE * s;
                    }
                    y += 4.0 * s;
                }
                if !notes.is_empty() && !*cleaned {
                    let label = format!("changes ({})", notes.len());
                    let hovered = ui.hover_amount(Control::Changes);
                    let color = ink(mix(SECONDARY, 1.0, hovered));
                    let icon = if self.changes_open { Icon::ChevronDown } else { Icon::ChevronRight };
                    draw_icon(frame, icon, x + 7.0 * s, y + LINE * s / 2.0, 14.0 * s, color);
                    let top = ui.text.top_for_middle(y + LINE * s / 2.0, BODY_TEXT * s, Weight::Regular);
                    let label_w = ui.text.draw(frame, &label, x + 22.0 * s, top, BODY_TEXT * s, Weight::Regular, color, width, Align::Left);
                    ui.push_local(Area::new(x, y, label_w + 22.0 * s, LINE * s), Control::Changes);
                    y += LINE * s + 4.0 * s;
                    if self.changes_open {
                        for note in notes {
                            for line in ui.wrap_lines(note, SECONDARY_TEXT * s, width - 22.0 * s, Weight::Regular) {
                                ui.text.draw(frame, &line, x + 22.0 * s, y, SECONDARY_TEXT * s, Weight::Regular, ink(SECONDARY), width - 22.0 * s, Align::Left);
                                y += 20.0 * s;
                            }
                        }
                        y += 4.0 * s;
                    }
                }
                y += 16.0 * s;
            }
            Some(Outcome::Failed(reason)) => {
                for line in ui.wrap_lines(reason, BODY_TEXT * s, width, Weight::Regular) {
                    ui.text.draw(frame, &line, x, y, BODY_TEXT * s, Weight::Regular, red(1.0), width, Align::Left);
                    y += LINE * s;
                }
                y += 16.0 * s;
            }
            None => {}
        }

        canvas::fill_rect(frame, x, y.round(), width, s.round().max(1.0), ink(0.08));
        y += 20.0 * s;
        let value_x = x + LABEL_WIDTH * s;
        for (label, value) in &project.facts {
            ui.text.draw(frame, label, x, y, BODY_TEXT * s, Weight::Regular, ink(SECONDARY), LABEL_WIDTH * s - 12.0 * s, Align::Left);
            ui.text.draw(frame, value, value_x, y, BODY_TEXT * s, Weight::Regular, ink(1.0), width - LABEL_WIDTH * s, Align::Left);
            y += LINE * s + 2.0 * s;
        }

        let bottom = ui.height as f32;
        for group in &project.groups {
            y += 22.0 * s;
            ui.text.draw(frame, &group.title, x, y, SECONDARY_TEXT * s, Weight::Bold, ink(GROUP_LABEL), width, Align::Left);
            y += 28.0 * s;
            let detail_x = (width * 0.45).max(LABEL_WIDTH * s);
            for line in &group.lines {
                if y > -LINE * s && y < bottom {
                    let name = ui.text.fit(&line.name, BODY_TEXT * s, Weight::Regular, detail_x - 24.0 * s).into_owned();
                    ui.text.draw(frame, &name, x, y, BODY_TEXT * s, Weight::Regular, ink(1.0), detail_x - 24.0 * s, Align::Left);
                    let detail = ui.text.fit(&line.detail, BODY_TEXT * s, Weight::Regular, width - detail_x).into_owned();
                    ui.text.draw(frame, &detail, x + detail_x, y, BODY_TEXT * s, Weight::Regular, ink(SECONDARY), width - detail_x, Align::Left);
                }
                y += LINE * s;
            }
        }
        y
    }
}

impl App for Application {
    type Control = Control;
    type Event = Event;

    fn ui(&mut self) -> &mut Ui<Control> {
        &mut self.ui
    }

    fn draw(&mut self, frame: &mut Pixmap) {
        self.draw_bar(frame);
        let base = self.ui.scale;
        self.chrome_scale = base;
        let room = (self.ui.width as f32 / (STAGE_BASE.0 * base)).min(self.ui.height as f32 / (STAGE_BASE.1 * base));
        self.ui.scale = base * room.clamp(1.0, STAGE_MOST);
        if self.project.is_none() && self.loading.is_none() {
            self.draw_home(frame);
        } else {
            self.draw_page(frame);
        }
        self.ui.scale = base;
    }

    fn press(&mut self, control: Option<Control>, button: MouseButton, shell: &mut Shell<Event>) {
        if button != MouseButton::Left {
            return;
        }
        let Some(control) = control else { return };
        match control {
            Control::Minimize => shell.minimize(),
            Control::Maximize => shell.toggle_maximized(),
            Control::Close => shell.exit(),
            Control::Home => self.go_home(),
            Control::Open => self.browse(),
            Control::Target(index) => self.target = index,
            Control::Convert => self.convert(),
            Control::Export => self.export(),
            Control::Clean => self.write(ops::Target::Clean),
            Control::Reveal => {
                if let Some(Outcome::Saved { path, .. }) = &self.outcome {
                    show_in_file_manager(path);
                }
            }
            Control::Changes => self.changes_open = !self.changes_open,
            Control::PageScroll => self.grab_scroll(),
        }
    }

    fn drag(&mut self, control: Control, _shell: &mut Shell<Event>) {
        if control == Control::PageScroll {
            self.drag_scroll();
        }
    }

    fn wheel(&mut self, pixels: f32, _shell: &mut Shell<Event>) {
        self.page.wheel(pixels);
    }

    fn key(&mut self, event: &KeyEvent, shell: &mut Shell<Event>) {
        if shell.modifiers.control_key() && event.logical_key == Key::Character("o".into()) {
            self.browse();
        } else if event.logical_key == Key::Named(NamedKey::Enter) {
            self.convert();
        }
    }

    fn event(&mut self, event: Event, _shell: &mut Shell<Event>) {
        match event {
            Event::Loaded(generation, result) if generation == self.generation => {
                self.loading = None;
                match result {
                    Ok(loaded) => {
                        let project = project_from(&loaded);
                        self.target = project.targets.first().copied().unwrap_or(0);
                        self.project = Some(project);
                        self.loaded = Some(Arc::new(loaded));
                        self.outcome = None;
                        self.changes_open = false;
                        self.page.reset();
                    }
                    Err(error) => self.open_error = Some(error),
                }
            }
            Event::Wrote(generation, result) if generation == self.generation => {
                self.working = false;
                self.changes_open = false;
                let cleaned = matches!(&result, Ok(done) if done.target == ops::Target::Clean);
                if let (true, Some(project)) = (cleaned, &mut self.project) {
                    project.hostile = 0;
                }
                self.outcome = Some(match result {
                    Ok(done) => Outcome::Saved {
                        name: file_name(&done.out),
                        presets: done.presets.as_ref().map(presets_text),
                        cleaned: done.target == ops::Target::Clean,
                        path: done.out,
                        notes: done.notes,
                        warnings: done.warnings,
                    },
                    Err(error) => Outcome::Failed(error),
                });
            }
            Event::Exported(generation, result) if generation == self.generation => {
                self.working = false;
                self.changes_open = false;
                self.outcome = Some(match result {
                    Ok(Some(presets)) => Outcome::Saved {
                        name: presets_text(&presets),
                        path: presets.folder,
                        presets: None,
                        cleaned: false,
                        notes: Vec::new(),
                        warnings: Vec::new(),
                    },
                    Ok(None) => Outcome::Failed("no mixer track with effects".into()),
                    Err(error) => Outcome::Failed(error),
                });
            }
            _ => {}
        }
    }

    fn dropped(&mut self, path: PathBuf, _shell: &mut Shell<Event>) {
        self.open(path);
    }

    fn tick(&mut self, shell: &mut Shell<Event>) -> Option<Instant> {
        self.maximized = shell.maximized();
        None
    }

    fn animating(&self) -> bool {
        self.page.running() || self.loading.is_some()
    }

    fn zoom(&self) -> f32 {
        self.appearance.scale(1.0)
    }

    fn zooms(&self) -> bool {
        true
    }

    fn zoom_change(&mut self, change: ZoomChange, _shell: &mut Shell<Event>) {
        if self.appearance.zoom_change(change) {
            self.save();
        }
    }
}

pub fn identity() -> Identity {
    mike_ui::identity!("easyflp")
}

pub fn window_options() -> WindowOptions {
    WindowOptions { size: (1020.0, 680.0), least: (720.0, 480.0), ..WindowOptions::default() }
}

pub fn run() {
    let initial = std::env::args().nth(1).map(PathBuf::from).filter(|path| path.exists());
    shell::run(identity(), window_options(), move |proxy| Application::new(proxy, initial));
}
