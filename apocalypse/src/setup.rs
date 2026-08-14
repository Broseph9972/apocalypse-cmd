use std::path::Path;

// ---------------------------------------------------------------------------
// Model tiers and approximate on-disk sizes (used for storage projections).
// ---------------------------------------------------------------------------

pub const LOW_MODEL: &str = "qwen2.5:0.5b";
pub const MEDIUM_MODEL: &str = "qwen2.5:3b";
pub const HIGH_MODEL: &str = "qwen2.5:7b";
pub const LOW_MODEL_BYTES: u64 = 400_000_000; // ~0.4 GB
pub const MEDIUM_MODEL_BYTES: u64 = 2_000_000_000; // ~2 GB
pub const HIGH_MODEL_BYTES: u64 = 4_700_000_000; // ~4.7 GB
pub const OLLAMA_RUNTIME_BYTES: u64 = 2_500_000_000; // ~2.5 GB unpacked

/// The human label shown for a model tier. "low" | "medium" | "high".
pub fn tier_label(t: &str) -> &'static str {
    match t {
        "medium" => "Medium",
        "high" => "High",
        _ => "Low",
    }
}

/// The actual Ollama model name for a tier.
pub fn tier_model(t: &str) -> &'static str {
    match t {
        "medium" => MEDIUM_MODEL,
        "high" => HIGH_MODEL,
        _ => LOW_MODEL,
    }
}

/// Approximate on-disk size in bytes of a tier's model.
pub fn tier_bytes(t: &str) -> u64 {
    match t {
        "medium" => MEDIUM_MODEL_BYTES,
        "high" => HIGH_MODEL_BYTES,
        _ => LOW_MODEL_BYTES,
    }
}

/// Map a config `model_choice` ("auto"|"low"|"medium"|"high") to a tier.
/// "auto" runs the hardware test.
pub fn model_for(choice: &str, perf: &Hardware) -> &'static str {
    match choice {
        "low" => LOW_MODEL,
        "medium" => MEDIUM_MODEL,
        "high" => HIGH_MODEL,
        _ => tier_model(tier(perf)),
    }
}

// ---------------------------------------------------------------------------
// A quick look at the machine + a short CPU performance test.
// ---------------------------------------------------------------------------

pub struct Hardware {
    pub cpus: usize,
    pub ram_mb: u64,
    pub gpu: bool,
    /// Ops/sec measured by a short multi-threaded CPU test (higher = faster).
    pub score: u64,
}

pub fn detect_hardware() -> Hardware {
    Hardware {
        cpus: cpu_count(),
        ram_mb: mem_mb(),
        gpu: gpu_present(),
        score: cpu_score(),
    }
}

/// Placeholder benchmark thresholds. The exact numbers come later.
pub const BENCH_MEDIUM: u64 = 1_000_000_000_000;
pub const BENCH_HIGH: u64 = 3_000_000_000_000;

/// Decide which model tier this machine can handle. "low" | "medium" | "high".
pub fn tier(hw: &Hardware) -> &'static str {
    if hw.score >= BENCH_HIGH || (hw.ram_mb >= 16_384 && hw.gpu) {
        "high"
    } else if hw.score >= BENCH_MEDIUM || (hw.ram_mb >= 8192 && (hw.gpu || hw.cpus >= 8)) {
        "medium"
    } else {
        "low"
    }
}

/// Run a short (~120ms) multi-threaded CPU test and return ops/sec.
fn cpu_score() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, Instant};

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2)
        .min(16);
    let start = Instant::now();
    let deadline = start + Duration::from_millis(120);
    let total_ops = AtomicU64::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut x: u64 = 0x9E37_79B9;
                let mut local: u64 = 0;
                loop {
                    for _ in 0..20_000 {
                        x = x.wrapping_mul(1_000_003).wrapping_add(12345);
                        x ^= x >> 17;
                        x ^= x << 31;
                    }
                    local += 20_000;
                    if Instant::now() >= deadline {
                        break;
                    }
                }
                total_ops.fetch_add(local, Ordering::Relaxed);
            });
        }
    });
    let secs = Instant::now().duration_since(start).as_secs_f64().max(0.001);
    (total_ops.load(Ordering::Relaxed) as f64 / secs) as u64
}

fn cpu_count() -> usize {
    std::fs::read_to_string("/proc/cpuinfo")
        .map(|s| s.lines().filter(|l| l.starts_with("processor")).count())
        .ok()
        .filter(|n| *n > 0)
        .or_else(|| std::thread::available_parallelism().ok().map(|n| n.get()))
        .unwrap_or(2)
}

fn mem_mb() -> u64 {
    std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| {
            s.lines().find(|l| l.starts_with("MemTotal")).and_then(|l| {
                l.split_whitespace()
                    .nth(1)
                    .and_then(|kb| kb.parse::<u64>().ok())
            })
        })
        .map(|kb| kb / 1024)
        .unwrap_or(0)
}

fn gpu_present() -> bool {
    if std::process::Command::new("nvidia-smi")
        .arg("-L")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        return true;
    }
    if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
        for e in entries.flatten() {
            if let Ok(v) = std::fs::read_to_string(e.path().join("device").join("vendor")) {
                let v = v.trim().to_ascii_lowercase();
                // nvidia / amd / intel gpu vendors
                if v == "0x10de" || v == "0x1002" || v == "0x8086" {
                    return true;
                }
            }
        }
    }
    std::process::Command::new("lspci")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("VGA"))
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Disk space
// ---------------------------------------------------------------------------

pub struct Disk {
    pub mount: String,
    pub total: u64,
    pub used: u64,
    pub free: u64,
}

/// List real block-device partitions using `df -P -B1` (byte units, no wrap).
pub fn disks() -> Vec<Disk> {
    let out = match std::process::Command::new("df").args(["-P", "-B1"]).output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut disks = Vec::new();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() < 6 || !f[0].starts_with("/dev/") {
            continue;
        }
        let (Ok(total), Ok(used), Ok(free)) =
            (f[1].parse::<u64>(), f[2].parse::<u64>(), f[3].parse::<u64>())
        else {
            continue;
        };
        let mount = f[5..].join(" ").replace("\\040", " ");
        disks.push(Disk { mount, total, used, free });
    }
    disks
}

/// Pick the disk that holds `path` (longest matching mount point), or the
/// biggest disk as a fallback.
pub fn pick_main<'a>(disks: &'a [Disk], path: &Path) -> Option<&'a Disk> {
    let p = path.to_string_lossy();
    disks
        .iter()
        .filter(|d| p.starts_with(&d.mount))
        .max_by_key(|d| d.mount.len())
        .or_else(|| disks.iter().max_by_key(|d| d.total))
}

// ---------------------------------------------------------------------------
// Package manager detection + install command
// ---------------------------------------------------------------------------

pub fn package_manager() -> &'static str {
    let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let id = os
        .lines()
        .find_map(|l| l.trim().strip_prefix("ID=").map(|v| v.trim_matches('"')))
        .unwrap_or("");
    if id.contains("arch") {
        "arch"
    } else if id.contains("debian") || id.contains("ubuntu") {
        "debian"
    } else if id.contains("fedora")
        || id.contains("rhel")
        || id.contains("centos")
        || id.contains("rocky")
        || id.contains("alma")
    {
        "fedora"
    } else {
        "other"
    }
}

pub fn distro_name(pm: &str) -> &'static str {
    match pm {
        "arch" => "Arch Linux",
        "debian" => "Debian / Ubuntu",
        "fedora" => "Fedora / RHEL",
        _ => "your Linux",
    }
}

pub fn install_command(pm: &str) -> &'static str {
    match pm {
        "arch" => "sudo pacman -S ollama",
        _ => "curl -fsSL https://ollama.com/install.sh | sh",
    }
}

pub fn ollama_installed() -> bool {
    std::process::Command::new("which")
        .arg("ollama")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Self-extracting package: a shell script with the gzip'd binary appended.
// Running it unpacks to a temp dir and execs the app. No zip tools needed.
// ---------------------------------------------------------------------------

const HEADER: &str = "#!/bin/sh\n\
# Self-contained apocalypse. Unpacks itself and runs.\n\
set -e\n\
self=\"$0\"\n\
skip=$(awk '/^__BINARY__$/ { print NR + 1; exit 0 }' \"$self\")\n\
tmp=$(mktemp -d) || tmp=.\n\
trap 'rm -rf \"$tmp\"' EXIT HUP INT TERM\n\
out=\"$tmp/apocalypse\"\n\
tail -n +\"$skip\" \"$self\" | gzip -dc > \"$out\"\n\
chmod +x \"$out\"\n\
exec \"$out\" \"$@\"\n\
__BINARY__\n";

pub fn make_self_extracting(exe: &Path) -> std::io::Result<std::path::PathBuf> {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;

    let gz = std::process::Command::new("gzip")
        .args(["-9", "-c"])
        .arg(exe)
        .output()?;
    if !gz.status.success() {
        return Err(std::io::Error::other("gzip failed"));
    }
    let out = exe
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("apocalypse-package");
    let mut f = std::fs::File::create(&out)?;
    f.write_all(HEADER.as_bytes())?;
    f.write_all(&gz.stdout)?;
    let mut perm = f.metadata()?.permissions();
    perm.set_mode(0o755);
    std::fs::set_permissions(&out, perm)?;
    Ok(out)
}
