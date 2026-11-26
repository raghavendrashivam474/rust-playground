pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[90m";
pub const CYAN: &str = "\x1b[1;36m";
pub const BLUE: &str = "\x1b[1;34m";
pub const YELLOW: &str = "\x1b[33m";

pub fn usage_color(percent: f32) -> &'static str {
    if percent > 80.0 {
        "\x1b[38;2;245;85;85m" // Coral Red
    } else if percent > 50.0 {
        "\x1b[38;2;245;195;65m" // Amber Gold
    } else {
        "\x1b[38;2;80;225;135m" // Emerald Green
    }
}

pub fn bar_empty_color() -> &'static str {
    "\x1b[38;2;55;60;70m"
}
