use ratatui::style::Color;

pub const BG_BASE: Color = Color::Rgb(24, 24, 37);       // #181825 Mantle
pub const BG_SURFACE: Color = Color::Rgb(30, 30, 46);    // #1e1e2e Base
pub const FG_TEXT: Color = Color::Rgb(205, 214, 244);    // #cdd6f4 Text
pub const FG_SUBTEXT: Color = Color::Rgb(166, 173, 200); // #a6adc8 Subtext0
pub const BORDER_DIM: Color = Color::Rgb(88, 91, 112);   // #585b70 Overlay0

pub const ROSEWATER: Color = Color::Rgb(245, 224, 220);
pub const RED: Color = Color::Rgb(243, 139, 168);
pub const PEACH: Color = Color::Rgb(250, 179, 135);
pub const YELLOW: Color = Color::Rgb(249, 226, 175);
pub const GREEN: Color = Color::Rgb(166, 227, 161);
pub const TEAL: Color = Color::Rgb(148, 226, 213);
pub const BLUE: Color = Color::Rgb(137, 180, 250);
pub const LAVENDER: Color = Color::Rgb(180, 190, 254);
pub const MAUVE: Color = Color::Rgb(203, 166, 247);

pub const PALETTE_SWATCHES: [Color; 8] = [
    LAVENDER, RED, YELLOW, GREEN, TEAL, BLUE, ROSEWATER, BORDER_DIM,
];