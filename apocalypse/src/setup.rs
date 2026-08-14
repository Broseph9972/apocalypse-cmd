use std::path::Path;

// ---------------------------------------------------------------------------
// Model names and approximate on-disk sizes (used for storage projections).
// ---------------------------------------------------------------------------

pub const SMALL_MODEL: &str = "qwen2.5:0.5b";
pub const MEDIUM_MODEL: &str = "qwen2.5:3b";
pub const SMALL_MODEL_BYTES: u64 = 400_000_000; // ~0.4 GB
pub const MEDIUM_MODEL_BYTES: u64 = 2_000_000_000; // ~2 GB
pub const OLLAMA_RUNTIME_BYTES: u64 = 2_500_000_000; // ~2.5 GB unpacked

// ---------------------------------------------------------------------------
// Hardware "stress test" - a quick honest look at the machine.
// ---------------------------------------------------------------------------

pub struct Hardware {
    pub cpus: usize,
    pub ram_mb: u64,
    pub gpu: bool,
}

pub fn detect_hardware() -> Hardware {
    Hardware {
        cpus: cpu_count(),
        ram_mb: mem_mb(),
        gpu: gpu_present(),
    }
}

pub fn recommend(hw: &Hardware) -> &'static str {
    if hw.ram_mb >= 8192 && (hw.gpu || hw.cpus >= 8) {
        "medium"
    } else {
        "small"
    }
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
