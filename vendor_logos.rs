use ratatui::style::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vendor {
    Intel,
    Amd,
    Nvidia,
    Unknown,
}

impl Vendor {
    pub fn from_text(s: &str) -> Self {
        let lower = s.to_lowercase();
        if lower.contains("intel") || lower.contains("8086") {
            Self::Intel
        } else if lower.contains("amd") || lower.contains("advanced micro") || lower.contains("radeon") || lower.contains("1002") {
            Self::Amd
        } else if lower.contains("nvidia") || lower.contains("geforce") || lower.contains("10de") {
            Self::Nvidia
        } else {
            Self::Unknown
        }
    }

    pub fn badge(self) -> (&'static str, Color) {
        match self {
            Self::Intel => ("[INTEL]", Color::LightBlue),
            Self::Amd => ("[AMD]", Color::LightRed),
            Self::Nvidia => ("[NV]", Color::Green),
            Self::Unknown => ("[GPU/CPU]", Color::DarkGray),
        }
    }

    pub fn mini_art(self) -> (&'static str, Color) {
        match self {
            Self::Intel => ("(intel)", Color::LightBlue),
            Self::Amd => ("/\\AMD", Color::LightRed),
            Self::Nvidia => ("[]NV", Color::Green),
            Self::Unknown => ("---", Color::DarkGray),
        }
    }
}