use crate::data::{AppConfig, Content};
use crate::llm::{self, LlmEvent};
use crate::setup;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind};
use ratatui::style::Color;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Home,
    Manual,
    Guides,
    Terms,
    Llm,
    Setup,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Home,
        Tab::Manual,
        Tab::Guides,
        Tab::Terms,
        Tab::Llm,
        Tab::Setup,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tab::Home => "HOME",
            Tab::Manual => "MANUAL",
            Tab::Guides => "GUIDES",
            Tab::Terms => "TERMS",
            Tab::Llm => "LLM",
            Tab::Setup => "SETUP",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Busy {
    Chat,
    Pull,
    Create,
    Serve,
}

pub struct Message {
    pub role: &'static str,
    pub text: String,
}

pub struct LlmState {
    pub base_url: String,
    pub model: String,
    pub custom_model: String,
    pub alive: bool,
    pub models: Vec<String>,
    pub sel: usize,
    pub sel_offset: usize,
    pub current_model: Option<String>,
    pub input: String,
    pub input_focus: bool,
    pub messages: Vec<Message>,
    /// Chat scroll position. `None` means "follow the newest message".
    pub chat_scroll: Option<usize>,
}

/// A single row of the LLM side panel: a model to select, an action to run,
/// or a thin separator.
#[derive(Clone, PartialEq)]
pub enum RowKind {
    Model,
    Action,
    Separator,
}

impl LlmState {
    pub fn selected_model(&self) -> Option<String> {
        self.current_model
            .clone()
            .or_else(|| self.models.first().cloned())
    }

    fn has(&self, name: &str) -> bool {
        self.models.iter().any(|m| m == name)
    }

    pub fn rows(&self) -> Vec<(RowKind, String)> {
        let mut rows = Vec::new();
        for m in &self.models {
            rows.push((RowKind::Model, m.clone()));
        }
        rows.push((RowKind::Separator, String::new()));
        rows.push((RowKind::Action, "Refresh models".to_string()));
        if !self.alive {
            rows.push((RowKind::Action, "Start Ollama server".to_string()));
        } else {
            if !self.has(&self.custom_model) {
                rows.push((
                    RowKind::Action,
                    format!("Create '{}' model with sys prompt", self.custom_model),
                ));
            }
            if !self.has(&self.model) {
                rows.push((
                    RowKind::Action,
                    format!("Install small model ({})", self.model),
                ));
            }
        }
        rows
    }

    fn rows_len(&self) -> usize {
        self.rows().len()
    }
}

/// The emergency content modules offered by the setup page.
/// (name, one-line description, on-disk size in bytes, recommended?, bar color)
pub const EMERGENCY_OPTIONS: [(&str, &str, u64, bool, Color); 5] = [
    (
        "basic electronics",
        "wiring, batteries, solar, fuses",
        50_000_000, // ~50 MB
        true,
        Color::LightCyan,
    ),
    (
        "linux commands",
        "the most useful commands, cheatsheet style",
        20_000_000, // ~20 MB
        true,
        Color::LightMagenta,
    ),
    (
        "nature survival",
        "water, fire, shelter, food",
        80_000_000, // ~80 MB
        false,
        Color::LightGreen,
    ),
    (
        "books",
        "classics to read offline",
        2_000_000_000, // ~2 GB
        false,
        Color::LightYellow,
    ),
    (
        "wikipedia (via kiwix)",
        "the whole encyclopedia, offline. coming soon",
        100_000_000_000, // ~100 GB
        false,
        Color::Blue,
    ),
];

/// The next step in the automatic "install everything" chain that runs after
/// finishing the wizard.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SetupPhase {
    Install,
    Serve,
    Pull,
}

pub struct SetupState {
    pub step: usize,
    pub sel: usize,
    pub zip: bool,
    pub ollama: bool,
    /// "auto" | "low" | "medium" | "high"
    pub model_choice: String,
    pub emergency: Vec<bool>,
    pub perf: setup::Hardware,
    pub disks: Vec<setup::Disk>,
    pub main_mount: String,
    pub ollama_bin: bool,
    pub pm: &'static str,
    pub msg: String,
    pub done: bool,
    /// Non-None while the post-finish install chain is running.
    pub phase: Option<SetupPhase>,
}

pub struct App {
    pub content: Content,
    pub cfg: AppConfig,
    pub tab: usize,
    pub tagline: String,
    pub setup: SetupState,

    pub manual_sel: usize,
    pub manual_offset: usize,
    pub manual_scroll: usize,

    pub guides_sel: usize,
    pub guides_offset: usize,
    pub guides_scroll: usize,

    pub terms_sel: usize,
    pub terms_offset: usize,
    pub terms_scroll: usize,

    pub llm: LlmState,
    pub busy: Option<(Busy, String)>,
    pub busy_lines: Vec<String>,
    pub status: Option<String>,
    pub width: u16,

    pub tx: Sender<LlmEvent>,
    rx: Receiver<LlmEvent>,
    pub quit: bool,

    /// Command the run loop should run interactively (terminal suspended)
    /// before the next frame is drawn.
    pending_install: Option<String>,
}

impl App {
    pub fn new(content: Content, cfg: AppConfig) -> Self {
        let (tx, rx) = channel();
        let tagline = content.tagline();
        let configured = crate::data::config_dir().join("config.json").exists();
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("apocalypse"));
        let disks = setup::disks();
        let main_mount = home
            .as_deref()
            .and_then(|h| setup::pick_main(&disks, h))
            .or_else(|| setup::pick_main(&disks, &exe))
            .map(|d| d.mount.clone())
            .unwrap_or_default();
        App {
            content,
            cfg,
            tab: if configured {
                0
            } else {
                Tab::ALL.iter().position(|t| *t == Tab::Setup).unwrap_or(0)
            },
            tagline,
            setup: SetupState {
                step: 0,
                sel: 0,
                zip: true,
                ollama: true,
                model_choice: "auto".to_string(),
                emergency: vec![true, true, false, false, false],
                perf: setup::detect_hardware(),
                disks,
                main_mount,
                ollama_bin: setup::ollama_installed(),
                pm: setup::package_manager(),
                msg: String::new(),
                done: false,
                phase: None,
            },
            manual_sel: 0,
            manual_offset: 0,
            manual_scroll: 0,
            guides_sel: 0,
            guides_offset: 0,
            guides_scroll: 0,
            terms_sel: 0,
            terms_offset: 0,
            terms_scroll: 0,
            llm: LlmState {
                base_url: String::new(),
                model: String::new(),
                custom_model: String::new(),
                alive: false,
                models: Vec::new(),
                sel: 0,
                sel_offset: 0,
                current_model: None,
                input: String::new(),
                input_focus: false,
                messages: Vec::new(),
                chat_scroll: None,
            },
            busy: None,
            busy_lines: Vec::new(),
            status: None,
            width: 80,
            tx,
            rx,
            quit: false,
            pending_install: None,
        }
    }

    pub fn setup_llm(&mut self) {
        self.llm.base_url = self.cfg.base_url.clone();
        self.llm.model = self.cfg.model.clone();
        self.llm.custom_model = self.cfg.custom_model.clone();
        self.refresh_llm();
    }

    pub fn refresh_llm(&mut self) {
        self.llm.alive = llm::alive(&self.llm.base_url);
        self.llm.models = llm::fetch_models(&self.llm.base_url).unwrap_or_default();
        if self.llm.current_model.is_none() {
            let preferred = self
                .llm
                .models
                .iter()
                .find(|m| *m == &self.llm.custom_model)
                .or_else(|| self.llm.models.first());
            self.llm.current_model = preferred.cloned();
        }
        let n = self.llm.rows_len();
        if self.llm.sel >= n && n > 0 {
            self.llm.sel = n - 1;
        } else if n == 0 {
            self.llm.sel = 0;
        }
    }

    /// Take the install command the run loop should run interactively, if any.
    pub fn take_pending_install(&mut self) -> Option<String> {
        self.pending_install.take()
    }

    /// Report the result of an interactive install through the normal event
    /// path, so `pump()` drives phase advancement and status exactly as before.
    pub fn on_install_finished(&mut self, ok: bool, msg: String) {
        let _ = self.tx.send(LlmEvent::Done(ok, msg));
    }

    /// Drain messages coming back from background workers.
    pub fn pump(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                LlmEvent::Line(l) => {
                    self.busy_lines.push(l);
                    if self.busy_lines.len() > 100 {
                        self.busy_lines.remove(0);
                    }
                }
                LlmEvent::Done(ok, msg) => {
                    if self.setup.phase.is_some() && self.page() == Tab::Setup {
                        let ph = self.setup.phase.take().unwrap();
                        self.advance_setup_phase(ph, ok, msg);
                        continue;
                    }
                    match self.busy.take() {
                        Some((Busy::Chat, _)) => {
                            let text = if ok {
                                msg
                            } else {
                                format!("(error) {}", msg)
                            };
                            self.llm.messages.push(Message {
                                role: "assistant",
                                text,
                            });
                            self.llm.chat_scroll = None;
                        }
                        Some((Busy::Pull, _)) | Some((Busy::Create, _)) | Some((Busy::Serve, _)) => {
                            self.status = Some(msg);
                            self.refresh_llm();
                        }
                        None => {
                            self.status = Some(msg);
                        }
                    }
                }
            }
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        let KeyEvent { code, modifiers, .. } = key;
        match code {
            KeyCode::Char('q') if !self.llm.input_focus && modifiers.is_empty() => {
                self.quit = true
            }
            KeyCode::Esc => {
                if self.llm.input_focus {
                    self.llm.input_focus = false;
                } else {
                    self.quit = true;
                }
            }
            KeyCode::Left => self.prev_tab(),
            KeyCode::Right => self.next_tab(),
            KeyCode::Tab => {
                if self.page() == Tab::Llm {
                    self.llm.input_focus = !self.llm.input_focus;
                }
            }
            KeyCode::Up => self.move_sel(-1),
            KeyCode::Down => self.move_sel(1),
            KeyCode::Enter => self.activate(),
            KeyCode::Backspace => {
                if self.page() == Tab::Setup {
                    self.setup_back();
                } else if self.llm.input_focus && self.page() == Tab::Llm {
                    self.llm.input.pop();
                }
            }
            KeyCode::PageUp => self.scroll_text(-25),
            KeyCode::PageDown => self.scroll_text(25),
            KeyCode::Char(' ') if self.page() == Tab::Setup => self.setup_toggle(),
            KeyCode::Char('i') if self.page() == Tab::Setup => self.setup_run(),
            KeyCode::Char(c)
                if self.llm.input_focus && self.page() == Tab::Llm && modifiers.is_empty() =>
            {
                self.llm.input.push(c);
            }
            _ => {}
        }
    }

    fn prev_tab(&mut self) {
        self.llm.input_focus = false;
        self.tab = if self.tab == 0 {
            Tab::ALL.len() - 1
        } else {
            self.tab - 1
        };
    }

    fn next_tab(&mut self) {
        self.llm.input_focus = false;
        self.tab = (self.tab + 1) % Tab::ALL.len();
    }

    fn move_sel(&mut self, d: isize) {
        if self.busy.is_some() {
            return;
        }
        match self.page() {
            Tab::Manual => {
                self.manual_sel = clamp(self.manual_sel, d, self.content.manual.len());
                self.manual_scroll = 0;
            }
            Tab::Guides => {
                self.guides_sel = clamp(self.guides_sel, d, self.content.guides.len());
                self.guides_scroll = 0;
            }
            Tab::Terms => {
                self.terms_sel = clamp(self.terms_sel, d, self.content.terms.len());
                self.terms_scroll = 0;
            }
            Tab::Llm if !self.llm.input_focus => {
                let n = self.llm.rows_len();
                self.llm.sel = clamp(self.llm.sel, d, n);
            }
            Tab::Setup => {
                let n = self.setup_options_len();
                self.setup.sel = wrap(self.setup.sel, d, n);
            }
            _ => {}
        }
    }

    fn scroll_text(&mut self, d: i32) {
        let tab = self.page();
        let body = match tab {
            Tab::Manual => Some(&self.content.manual[self.manual_sel].body),
            Tab::Guides => Some(&self.content.guides[self.guides_sel].body()),
            Tab::Terms => Some(&self.content.terms[self.terms_sel].def),
            Tab::Llm => None,
            Tab::Home | Tab::Setup => return,
        };
        let width = self.width.saturating_sub(4).max(1) as usize;
        match tab {
            Tab::Manual => {
                self.manual_scroll = clamp_scroll(self.manual_scroll, d, body.unwrap(), width)
            }
            Tab::Guides => {
                self.guides_scroll = clamp_scroll(self.guides_scroll, d, body.unwrap(), width)
            }
            Tab::Terms => {
                self.terms_scroll = clamp_scroll(self.terms_scroll, d, body.unwrap(), width)
            }
            Tab::Llm => {
                let total = wrap_estimate(&self.chat_text(), width).len().max(1);
                let cur = self.llm.chat_scroll.unwrap_or(total);
                let next = cur.saturating_add_signed(d as isize).min(total);
                self.llm.chat_scroll = Some(next);
            }
            Tab::Home | Tab::Setup => {}
        }
    }

    fn activate(&mut self) {
        if self.busy.is_some() {
            return;
        }
        match self.page() {
            Tab::Llm => {
                if self.llm.input_focus {
                    self.send_message();
                } else {
                    self.llm_action();
                }
            }
            Tab::Setup => self.setup_next(),
            _ => {}
        }
    }

    // ------------------------------------------------------------------
    // Setup wizard
    // ------------------------------------------------------------------

    fn setup_options_len(&self) -> usize {
        match self.setup.step {
            0 => 1,
            1 | 2 => 2,
            3 => 4,
            4 => EMERGENCY_OPTIONS.len(),
            5 => 1,
            _ => 1,
        }
    }

    fn setup_next(&mut self) {
        match self.setup.step {
            0 => {
                self.setup.step = 1;
                self.setup.sel = 1; // default: yes, zip
            }
            1 => {
                self.setup.zip = self.setup.sel == 1;
                self.setup.step = 2;
                self.setup.sel = if self.setup.ollama { 1 } else { 0 };
            }
            2 => {
                self.setup.ollama = self.setup.sel == 1;
                self.setup.step = 3;
                self.setup.sel = 0; // default: auto
            }
            3 => {
                self.setup.model_choice =
                    ["auto", "low", "medium", "high"][self.setup.sel].to_string();
                self.setup.step = 4;
                self.setup.sel = 0;
            }
            4 => {
                self.setup.step = 5;
                self.setup.sel = 0;
            }
            5 => self.finish_setup(),
            _ => {}
        }
    }

    fn setup_back(&mut self) {
        if self.setup.step > 0 {
            self.setup.step -= 1;
            self.setup.sel = 0;
        }
    }

    fn setup_toggle(&mut self) {
        if self.setup.step == 4
            && let Some(b) = self.setup.emergency.get_mut(self.setup.sel)
        {
            *b = !*b;
        }
    }

    fn setup_run(&mut self) {
        if self.busy.is_some() {
            return;
        }
        match self.setup.step {
            2 if self.setup.sel == 1 && !self.setup.ollama_bin => self.run_ollama_install(),
            3 => self.pull_chosen_model(),
            _ => {}
        }
    }

    fn run_ollama_install(&mut self) {
        let cmd = setup::install_command(self.setup.pm);
        self.busy_lines.clear();
        self.busy = Some((Busy::Serve, "Installing Ollama...".to_string()));
        self.pending_install = Some(cmd.to_string());
    }

    fn pull_chosen_model(&mut self) {
        let model = setup::model_for(&self.setup.model_choice, &self.setup.perf);
        if !self.llm.alive {
            self.setup.msg = "Ollama is not running. Start it from the LLM page first.".to_string();
            return;
        }
        self.busy_lines.clear();
        self.busy = Some((Busy::Pull, format!("Downloading {model}...")));
        llm::pull_async(model, self.tx.clone());
    }

    fn finish_setup(&mut self) {
        self.setup.done = true;
        self.setup.msg.clear();

        self.cfg.model_choice = self.setup.model_choice.clone();
        self.cfg.install_ollama = self.setup.ollama;
        self.cfg.zip_package = self.setup.zip;
        self.cfg.emergency_modules = self
            .setup
            .emergency
            .iter()
            .enumerate()
            .filter_map(|(i, on)| {
                if *on {
                    Some(EMERGENCY_OPTIONS[i].0.to_string())
                } else {
                    None
                }
            })
            .collect();
        self.cfg.model = setup::model_for(&self.cfg.model_choice, &self.setup.perf).to_string();
        self.llm.model = self.cfg.model.clone();

        match self.cfg.save() {
            Ok(()) => self.setup.msg.push_str("Settings saved. "),
            Err(e) => self.setup.msg.push_str(&format!("Could not save settings: {e}. ")),
        }

        if self.setup.zip {
            let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("apocalypse"));
            match setup::make_self_extracting(&exe) {
                Ok(p) => self.setup.msg.push_str(&format!(
                    "Made '{}' - one file that unpacks and runs itself.",
                    p.display()
                )),
                Err(e) => self.setup
                    .msg
                    .push_str(&format!("Could not make the package: {e}. ")),
            }
        }

        // Install the AI along with everything else.
        if self.cfg.install_ollama && !self.setup.ollama_bin {
            self.setup.phase = Some(SetupPhase::Install);
            self.busy_lines.clear();
            self.busy = Some((Busy::Serve, "Installing Ollama...".to_string()));
            self.pending_install = Some(setup::install_command(self.setup.pm).to_string());
        } else if self.cfg.install_ollama && !self.llm.alive {
            self.setup.phase = Some(SetupPhase::Serve);
            self.busy = Some((Busy::Serve, "Starting Ollama server...".to_string()));
            llm::serve_async(self.tx.clone());
        } else if self.cfg.install_ollama {
            self.start_pull();
        }
    }

    /// Advance the automatic install chain after a background step finishes.
    fn advance_setup_phase(&mut self, ph: SetupPhase, ok: bool, msg: String) {
        if !ok {
            self.busy = None;
            self.setup.msg.push_str(&format!("  ⚠ {msg}"));
            return;
        }
        match ph {
            SetupPhase::Install => {
                self.setup.ollama_bin = setup::ollama_installed();
                if self.llm.alive {
                    self.start_pull();
                } else {
                    self.setup.phase = Some(SetupPhase::Serve);
                    self.busy = Some((Busy::Serve, "Starting Ollama server...".to_string()));
                    llm::serve_async(self.tx.clone());
                }
            }
            SetupPhase::Serve => self.start_pull(),
            SetupPhase::Pull => {
                self.busy = None;
                self.setup.msg.push_str(" AI installed and ready.");
                self.refresh_llm();
            }
        }
    }

    fn start_pull(&mut self) {
        let model = setup::model_for(&self.cfg.model_choice, &self.setup.perf).to_string();
        self.setup.phase = Some(SetupPhase::Pull);
        self.busy_lines.clear();
        self.busy = Some((Busy::Pull, format!("Downloading {model}...")));
        llm::pull_async(&model, self.tx.clone());
    }

    fn send_message(&mut self) {
        let text = self.llm.input.trim().to_string();
        if text.is_empty() {
            return;
        }
        let model = match self.llm.selected_model() {
            Some(m) => m,
            None => {
                self.status = Some(
                    "No model available. Install one from the left panel first.".to_string(),
                );
                return;
            }
        };
        self.llm.input.clear();
        self.llm.messages.push(Message {
            role: "user",
            text: text.clone(),
        });
        self.llm.chat_scroll = None;
        let history: Vec<(String, String)> = self
            .llm
            .messages
            .iter()
            .map(|m| (m.role.to_string(), m.text.clone()))
            .collect();
        self.busy = Some((Busy::Chat, format!("{} is thinking...", model)));
        self.busy_lines.clear();
        llm::chat_async(
            &self.llm.base_url,
            &model,
            &self.cfg.system_prompt,
            &history,
            self.tx.clone(),
        );
    }

    fn llm_action(&mut self) {
        let rows = self.llm.rows();
        if self.llm.sel >= rows.len() {
            return;
        }
        match &rows[self.llm.sel] {
            (RowKind::Model, name) => {
                self.llm.current_model = Some(name.clone());
                self.status = Some(format!("Using model '{}'.", name));
            }
            (RowKind::Separator, _) => {}
            (RowKind::Action, label) => {
                self.busy_lines.clear();
                if label == "Refresh models" {
                    self.refresh_llm();
                    self.status = Some(if self.llm.alive {
                        "Ollama detected."
                    } else {
                        "No Ollama server found."
                    }
                    .to_string());
                } else if label == "Start Ollama server" {
                    self.busy = Some((Busy::Serve, "Starting Ollama server...".to_string()));
                    llm::serve_async(self.tx.clone());
                } else if label.starts_with("Create '") {
                    let base = match self.llm.selected_model() {
                        Some(b) => b,
                        None => {
                            self.status = Some(
                                "Install a base model first, then create the custom one."
                                    .to_string(),
                            );
                            return;
                        }
                    };
                    self.busy = Some((
                        Busy::Create,
                        format!("Creating '{}'...", self.llm.custom_model),
                    ));
                    llm::create_model_async(
                        &self.llm.base_url,
                        &base,
                        &self.llm.custom_model,
                        &self.cfg.system_prompt,
                        self.tx.clone(),
                    );
                } else if label.starts_with("Install ") {
                    self.busy = Some((Busy::Pull, "Downloading model...".to_string()));
                    llm::pull_async(&self.llm.model, self.tx.clone());
                }
            }
        }
    }

    pub fn chat_text(&self) -> String {        let mut out = String::new();
        for m in &self.llm.messages {
            out.push_str(&format!("{}: {}\n\n", m.role, m.text));
        }
        if out.is_empty() {
            out.push_str(
                "No conversation yet. Press Tab, type a question, press Enter.\n",
            );
        }
        out
    }

    pub fn page(&self) -> Tab {
        Tab::ALL[self.tab]
    }

    pub fn footer_hint(&self) -> &'static str {
        match self.page() {
            Tab::Home => "← → pages · q quit",
            Tab::Manual | Tab::Guides | Tab::Terms => {
                "← → pages · ↑ ↓ pick · PgUp/PgDn scroll · q quit"
            }
            Tab::Llm => {
                "← → pages · ↑ ↓ pick · Tab type · Enter send · PgUp/PgDn scroll · q quit"
            }
            Tab::Setup => {
                "← → pages · ↑ ↓ choose · Enter next · Backspace back · Space tick · i run · q quit"
            }
        }
    }
}

fn clamp(cur: usize, d: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let next = if d < 0 {
        cur.saturating_sub(d.unsigned_abs())
    } else {
        cur.saturating_add(d as usize)
    };
    next.min(len - 1)
}

/// Move a selection by `d`, wrapping around the ends so lists loop.
fn wrap(cur: usize, d: isize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let n = len as isize;
    (((cur as isize + d) % n) + n) as usize % len
}

/// Move a scroll position by `d`, clamped to the number of wrapped lines.
fn clamp_scroll(cur: usize, d: i32, text: &str, width: usize) -> usize {
    let total = wrap_estimate(text, width).len().max(1);
    cur.saturating_add_signed(d as isize).min(total)
}

/// Greedy word-free wrap used to estimate how many lines a wrapped paragraph
/// will occupy at a given width. Mirrors ratatui's default wrap closely enough
/// for scrolling purposes.
pub fn wrap_estimate(text: &str, width: usize) -> Vec<String> {
    use unicode_width::UnicodeWidthChar;
    let width = width.max(1);
    let mut out = Vec::new();
    for para in text.split('\n') {
        if para.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut cur = String::new();
        let mut cur_w = 0usize;
        for ch in para.chars() {
            let w = UnicodeWidthChar::width(ch).unwrap_or(1).max(1);
            if cur_w + w > width && cur_w > 0 {
                out.push(std::mem::take(&mut cur));
                cur_w = 0;
            }
            cur.push(ch);
            cur_w += w;
        }
        out.push(cur);
    }
    out
}
