use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Deserialize, Clone)]
pub struct ManualSection {
    pub title: String,
    pub body: String,
}

#[derive(Deserialize, Clone)]
pub struct Guide {
    pub title: String,
    pub summary: String,
    pub steps: Vec<String>,
    pub verify: Vec<String>,
    pub commands: Vec<String>,
}

impl Guide {
    pub fn body(&self) -> String {
        let mut out = String::new();
        out.push_str(&self.summary);
        out.push_str("\n\nSTEPS\n");
        for (i, s) in self.steps.iter().enumerate() {
            out.push_str(&format!("  {}. {}\n", i + 1, s));
        }
        if !self.verify.is_empty() {
            out.push_str("\nHOW TO VERIFY IT WORKED\n");
            for s in &self.verify {
                out.push_str(&format!("  - {}\n", s));
            }
        }
        if !self.commands.is_empty() {
            out.push_str("\nUSEFUL COMMANDS\n");
            for s in &self.commands {
                out.push_str(&format!("  $ {}\n", s));
            }
        }
        out
    }
}

#[derive(Deserialize, Clone)]
pub struct Term {
    pub term: String,
    pub def: String,
}

pub struct Content {
    pub taglines: Vec<String>,
    pub manual: Vec<ManualSection>,
    pub guides: Vec<Guide>,
    pub terms: Vec<Term>,
}

impl Content {
    pub fn load() -> Self {
        let dir = config_dir();
        Content {
            taglines: load_json("taglines.json", include_str!("../data/taglines.json"), &dir),
            manual: load_json("manual.json", include_str!("../data/manual.json"), &dir),
            guides: load_json("guides.json", include_str!("../data/guides.json"), &dir),
            terms: load_json("terminology.json", include_str!("../data/terminology.json"), &dir),
        }
    }

    pub fn tagline(&self) -> String {
        if self.taglines.is_empty() {
            return String::new();
        }
        let i = (prng() as usize) % self.taglines.len();
        self.taglines[i].clone()
    }
}

pub struct AppConfig {
    pub base_url: String,
    pub model: String,
    pub custom_model: String,
    pub system_prompt: String,
    /// Setup answer: "auto" | "low" | "medium" | "high"
    pub model_choice: String,
    /// Setup answer: build a self-extracting package on finish.
    pub zip_package: bool,
    /// Setup answer: user wants Ollama installed.
    pub install_ollama: bool,
    /// Setup answer: emergency content modules the user asked to keep.
    pub emergency_modules: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            base_url: "http://localhost:11434".to_string(),
            model: crate::setup::LOW_MODEL.to_string(),
            custom_model: "apocalypse-troubleshooter".to_string(),
            system_prompt: DEFAULT_SYSTEM_PROMPT.to_string(),
            model_choice: "auto".to_string(),
            zip_package: true,
            install_ollama: true,
            emergency_modules: vec!["linux commands".to_string()],
        }
    }
}

const DEFAULT_SYSTEM_PROMPT: &str = "You are a patient, practical offline system administrator \
and computer repair expert. You are the user's ONLY source of help: there is no internet, no \
other devices, and no one to call. The user is on a Linux computer and may be scared or in a \
hurry. Always follow these rules:\n\
1. Answer in plain, friendly language. Avoid jargon, or explain it when you must use it.\n\
2. Give exact commands to type, each on its own line, prefixed with $. Explain each command in \
one short sentence.\n\
3. Prefer the simplest fix first. Warn clearly before anything destructive.\n\
4. If you are not sure something works, say so honestly and suggest reading the man page or \
checking the logs instead of guessing.\n\
5. Never invent commands, flags, paths, or output that you are not confident exist. If unsure, \
say you are unsure.\n\
6. Keep answers as short as possible while staying complete and correct.";

impl AppConfig {
    pub fn load() -> Self {
        let dir = config_dir();
        let mut cfg = AppConfig::default();
        let path = dir.join("config.json");
        if let Ok(s) = std::fs::read_to_string(&path)
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&s)
        {
            if let Some(x) = v.get("base_url").and_then(|x| x.as_str()) {
                cfg.base_url = x.to_string();
            }
            if let Some(x) = v.get("model").and_then(|x| x.as_str()) {
                cfg.model = x.to_string();
            }
            if let Some(x) = v.get("custom_model").and_then(|x| x.as_str()) {
                cfg.custom_model = x.to_string();
            }
            if let Some(x) = v.get("system_prompt").and_then(|x| x.as_str()) {
                cfg.system_prompt = x.to_string();
            }
            if let Some(x) = v.get("model_choice").and_then(|x| x.as_str()) {
                cfg.model_choice = x.to_string();
            }
            if let Some(x) = v.get("zip_package").and_then(|x| x.as_bool()) {
                cfg.zip_package = x;
            }
            if let Some(x) = v.get("install_ollama").and_then(|x| x.as_bool()) {
                cfg.install_ollama = x;
            }
            if let Some(x) = v.get("emergency_modules").and_then(|x| x.as_array()) {
                cfg.emergency_modules = x
                    .iter()
                    .filter_map(|m| m.as_str().map(|s| s.to_string()))
                    .collect();
            }
        }
        cfg
    }

    pub fn save(&self) -> std::io::Result<()> {
        let dir = config_dir();
        std::fs::create_dir_all(&dir)?;
        let v = serde_json::json!({
            "base_url": self.base_url,
            "model": self.model,
            "custom_model": self.custom_model,
            "system_prompt": self.system_prompt,
            "model_choice": self.model_choice,
            "zip_package": self.zip_package,
            "install_ollama": self.install_ollama,
            "emergency_modules": self.emergency_modules,
        });
        std::fs::write(dir.join("config.json"), serde_json::to_string_pretty(&v)?)
    }
}
pub fn config_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("apocalypse");
    }
    if let Some(home) = home_dir() {
        return home.join(".config").join("apocalypse");
    }
    PathBuf::from(".apocalypse")
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

fn load_json<T: for<'de> Deserialize<'de>>(
    name: &str,
    embedded: &str,
    dir: &Path,
) -> Vec<T> {
    let path = dir.join(name);
    if let Ok(s) = std::fs::read_to_string(&path)
        && let Ok(v) = serde_json::from_str::<Vec<T>>(&s)
    {
        return v;
    }
    serde_json::from_str(embedded).unwrap_or_default()
}

fn prng() -> u64 {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let mut x = t.as_secs()
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(t.subsec_nanos() as u64)
        | 1;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}
