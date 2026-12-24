use ratatui::style::Color;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug)]
pub enum LogoSource {
    BuiltIn {
        #[allow(dead_code)]
        name: String,
        color: Color,
        art: &'static str,
    },
    TextFile(PathBuf),
    ImageFile(PathBuf),
    VideoFrames {
        frames: Vec<PathBuf>,
        #[allow(dead_code)]
        fps: u64,
    },
}

pub fn distro_logo(distro_id: &str) -> LogoSource {
    let (name, color, art) = match distro_id.to_lowercase().as_str() {
        "arch" => ("Arch Linux", Color::Cyan, ARCH_ART),
        "endeavouros" => ("EndeavourOS", Color::Magenta, ARCH_ART),
        "cachyos" => ("CachyOS", Color::Cyan, ARCH_ART),
        "manjaro" => ("Manjaro", Color::Green, MANJARO_ART),
        "debian" => ("Debian", Color::Red, DEBIAN_ART),
        "ubuntu" => ("Ubuntu", Color::LightRed, UBUNTU_ART),
        "linuxmint" | "mint" => ("Linux Mint", Color::Green, MINT_ART),
        "pop" => ("Pop!_OS", Color::LightCyan, POP_ART),
        "fedora" => ("Fedora", Color::Blue, FEDORA_ART),
        "nixos" => ("NixOS", Color::LightBlue, NIX_ART),
        "gentoo" => ("Gentoo", Color::Magenta, GENTOO_ART),
        "opensuse-tumbleweed" | "opensuse-leap" | "opensuse" => ("openSUSE", Color::Green, SUSE_ART),
        "void" => ("Void Linux", Color::Green, VOID_ART),
        "alpine" => ("Alpine Linux", Color::Blue, ALPINE_ART),
        _ => ("Linux", Color::Yellow, GENERIC_ART),
    };
    LogoSource::BuiltIn {
        name: name.into(),
        color,
        art,
    }
}

pub fn resolve_logo(override_arg: Option<&str>, distro_id: &str) -> LogoSource {
    let Some(spec) = override_arg else {
        return distro_logo(distro_id);
    };
    let path = Path::new(spec);
    if !path.exists() {
        return distro_logo(spec);
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "txt" | "ans" | "ascii" => LogoSource::TextFile(path.to_path_buf()),
        "png" | "jpg" | "jpeg" | "webp" | "gif" => LogoSource::ImageFile(path.to_path_buf()),
        "mp4" | "mkv" | "webm" | "mov" => load_video_frames(path),
        _ => distro_logo(distro_id),
    }
}

fn load_video_frames(video: &Path) -> LogoSource {
    let cache_dir = PathBuf::from("/tmp/hyprtop/video_frames");
    let _ = fs::create_dir_all(&cache_dir);
    let pattern = cache_dir.join("frame_%04d.png");

    let _ = Command::new("ffmpeg")
        .args(["-y", "-i"])
        .arg(video)
        .args(["-vf", "fps=12,scale=320:-1"])
        .arg(&pattern)
        .output();

    let mut frames: Vec<PathBuf> = fs::read_dir(&cache_dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("png"))
        .collect();
    frames.sort();

    if frames.is_empty() {
        return LogoSource::BuiltIn {
            name: "VideoFallback".into(),
            color: Color::Yellow,
            art: GENERIC_ART,
        };
    }
    LogoSource::VideoFrames { frames, fps: 12 }
}

pub fn render_image_ansi(path: &Path, width: u16, height: u16) -> Option<String> {
    let size = format!("{}x{}", width.max(8), height.max(4));
    let out = Command::new("chafa")
        .args(["--format=symbols", "--size", &size])
        .arg(path)
        .output()
        .ok()?;
    if out.status.success() {
        String::from_utf8(out.stdout).ok()
    } else {
        None
    }
}

const ARCH_ART: &str = "      /\\        \n     /  \\       \n    /\\   \\      \n   /      \\     \n  /   ,,   \\    \n /   |  |   \\   \n/_-''    ''-_\\  ";
const DEBIAN_ART: &str = "  _____  \n /  __ \\ \n|  /    |\n|  \\___- \n \\--_    \n         ";
const UBUNTU_ART: &str = "   _     \n  ( )    \n  / \\    \n |   |   \n  \\_/    ";
const FEDORA_ART: &str = "   _____ \n  /   __)\\\n  |  /  \\|\n  |  \\__/ \n  \\_____/ ";
const NIX_ART: &str = "  \\\\  \\\\  // \n ==\\\\__\\\\//==\n   //  //\\\\  \n==//  //  \\\\==";
const GENTOO_ART: &str = " _----_  \n(      ) \n \\    /  \n  `--'   ";
const MANJARO_ART: &str = "||||||||| |||\n||||||||| |||\n|||| |||| |||\n|||| |||| |||";
const MINT_ART: &str = " ___________ \n|_  ___|  __|\n  | |  | |   \n  |_|  |_|   ";
const POP_ART: &str = "  ___  ___ \n | _ \\/ _ \\\n |  _/ (_) |\n |_|  \\___/ ";
const SUSE_ART: &str = "  _______ \n /  ___  \\\n|  /   \\  |\n \\ \\___/ / \n  '-----'  ";
const VOID_ART: &str = "    ____   \n _ / __ \\_ \n| | /  \\ | \n| | \\__/ | \n \\_\\____/  ";
const ALPINE_ART: &str = "   /\\ /\\   \n  //\\\\//\\  \n //  \\/  \\ \n/         \\";
const GENERIC_ART: &str = "   .---.   \n  /     \\  \n  | ()  |  \n  \\  ^  /  \n   '---'   ";