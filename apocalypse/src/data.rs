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
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            base_url: "http://localhost:11434".to_string(),
            model: "qwen2.5:0.5b".to_string(),
            custom_model: "apocalypse-troubleshooter".to_string(),
            system_prompt: DEFAULT_SYSTEM_PROMPT.to_string(),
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
        }
        cfg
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
