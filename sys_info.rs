use crate::vendor_logos::Vendor;
use std::collections::VecDeque;
use std::fs;
use std::process::Command;
use sysinfo::{CpuRefreshKind, Gpus, MemoryRefreshKind, RefreshKind, System};

pub struct FastfetchData {
    pub user_host: String,
    pub distro_id: String,
    pub wm: String,
    pub shell: String,
    pub terminal: String,
    pub kernel: String,
    pub uptime: String,
    pub cpu_model: String,
    pub cpu_vendor: Vendor,
    pub gpu_model: String,
    pub gpu_vendor: Vendor,
}

pub struct MemoryDetails {
    pub ram_used_gib: f64,
    pub ram_total_gib: f64,
    pub ram_available_gib: f64,
    pub swap_used_gib: f64,
    pub swap_total_gib: f64,
    pub mem_type: String,
    pub mem_speed_mts: String,
}

pub struct BtopData {
    pub cpu_total: f32,
    pub cpu_cores: Vec<f32>,
    pub cpu_history: VecDeque<u64>,
    pub load_1m: f64,
    pub load_5m: f64,
    pub load_15m: f64,
    pub mem: MemoryDetails,
}

pub struct Telemetry {
    pub sys: System,
    pub fastfetch: FastfetchData,
    pub btop: BtopData,
}

impl Telemetry {
    pub fn new() -> Self {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        )
        .or_else(|_| System::new())
        .expect("failed to initialize sysinfo System");

        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let username = std::env::var("USER").unwrap_or_else(|_| "unknown".into());
        let hostname = std::env::var("HOSTNAME")
            .or_else(|_| std::env::var("HOST"))
            .unwrap_or_else(|_| System::host_name().unwrap_or_else(|_| "unknown".into()));
        let wm = if std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() {
            "Hyprland".into()
        } else {
            std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_else(|_| "Other".into())
        };
        let shell = std::env::var("SHELL")
            .unwrap_or_else(|_| "unknown".into())
            .split('/')
            .next_back()
            .unwrap_or("unknown")
            .to_string();
        let terminal = std::env::var("TERM_PROGRAM")
            .or_else(|_| std::env::var("TERM"))
            .unwrap_or_else(|_| "unknown".into());

        let distro_id = detect_distro_id();
        let kernel = System::kernel_version().unwrap_or_else(|_| "unknown".into());
        let cpu_model = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown CPU".into());
        let cpu_vendor = Vendor::from_text(&cpu_model);

        let (gpu_model, gpu_vendor) = detect_gpu();
        let (mem_type, mem_speed_mts) = detect_memory_hardware();
        let uptime_secs = System::uptime().unwrap_or(0);

        let mut t = Self {
            sys,
            fastfetch: FastfetchData {
                user_host: format!("{username}@{hostname}"),
                distro_id,
                wm,
                shell,
                terminal,
                kernel,
                uptime: format_uptime(uptime_secs),
                cpu_model,
                cpu_vendor,
                gpu_model,
                gpu_vendor,
            },
            btop: BtopData {
                cpu_total: 0.0,
                cpu_cores: Vec::new(),
                cpu_history: VecDeque::from(vec![0; 60]),
                load_1m: 0.0,
                load_5m: 0.0,
                load_15m: 0.0,
                mem: MemoryDetails {
                    ram_used_gib: 0.0,
                    ram_total_gib: 1.0,
                    ram_available_gib: 0.0,
                    swap_used_gib: 0.0,
                    swap_total_gib: 0.0,
                    mem_type,
                    mem_speed_mts,
                },
            },
        };
        t.refresh();
        t
    }

    pub fn refresh(&mut self) {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();

        let cores: Vec<f32> = self.sys.cpus().iter().map(|c| c.usage()).collect();
        let cpu_total = if cores.is_empty() {
            0.0
        } else {
            cores.iter().sum::<f32>() / cores.len() as f32
        };

        if self.btop.cpu_history.len() >= 60 {
            self.btop.cpu_history.pop_front();
        }
        self.btop.cpu_history.push_back(cpu_total.round() as u64);

        let (load_1m, load_5m, load_15m) = match System::load_average() {
            Ok(load) => (load.one, load.five, load.fifteen),
            Err(_) => (0.0, 0.0, 0.0),
        };

        let gib = 1024.0 * 1024.0 * 1024.0;
        let prev_type = self.btop.mem.mem_type.clone();
        let prev_speed = self.btop.mem.mem_speed_mts.clone();

        let uptime_secs = System::uptime().unwrap_or(0);
        self.fastfetch.uptime = format_uptime(uptime_secs);
        self.btop.cpu_total = cpu_total;
        self.btop.cpu_cores = cores;
        self.btop.load_1m = load_1m;
        self.btop.load_5m = load_5m;
        self.btop.load_15m = load_15m;
        self.btop.mem = MemoryDetails {
            ram_used_gib: self.sys.used_memory() as f64 / gib,
            ram_total_gib: self.sys.total_memory().max(1) as f64 / gib,
            ram_available_gib: self.sys.available_memory() as f64 / gib,
            swap_used_gib: self.sys.used_swap() as f64 / gib,
            swap_total_gib: self.sys.total_swap() as f64 / gib,
            mem_type: prev_type,
            mem_speed_mts: prev_speed,
        };
    }
}

fn detect_distro_id() -> String {
    let Ok(content) = fs::read_to_string("/etc/os-release") else {
        return "linux".into();
    };
    for line in content.lines() {
        if let Some(val) = line.strip_prefix("ID=") {
            return val.trim_matches('"').to_string();
        }
    }
    "linux".into()
}

fn detect_gpu() -> (String, Vendor) {
    if let Ok(gpus) = Gpus::new_with_refreshed_list() {
        if let Some(gpu) = gpus.iter().next() {
            let vendor_str = gpu.vendor().unwrap_or("");
            let model_str = gpu.model().unwrap_or("Unknown GPU");
            let combined = format!("{vendor_str} {model_str}");
            return (model_str.to_string(), Vendor::from_text(&combined));
        }
    }

    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let uevent = entry.path().join("device/uevent");
            if let Ok(txt) = fs::read_to_string(uevent) {
                for line in txt.lines() {
                    if let Some(id) = line.strip_prefix("PCI_ID=") {
                        let vendor = Vendor::from_text(id);
                        if vendor != Vendor::Unknown {
                            return (format!("DRM ({id})"), vendor);
                        }
                    }
                }
            }
        }
    }
    ("Unknown GPU".into(), Vendor::Unknown)
}

fn detect_memory_hardware() -> (String, String) {
    let Ok(out) = Command::new("dmidecode").args(["-t", "memory"]).output() else {
        return ("Unknown".into(), "N/A".into());
    };
    if !out.status.success() {
        return ("Unknown".into(), "N/A".into());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut mem_type = "Unknown".to_string();
    let mut speed = "N/A".to_string();

    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(v) = trimmed.strip_prefix("Type:") {
            let v = v.trim();
            if !v.is_empty() && v != "Unknown" {
                mem_type = v.to_string();
            }
        } else if let Some(v) = trimmed.strip_prefix("Configured Memory Speed:") {
            let v = v.trim();
            if !v.is_empty() && !v.starts_with("Unknown") {
                speed = v.to_string();
            }
        }
    }
    (mem_type, speed)
}

fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else {
        format!("{hours}h {mins}m")
    }
}