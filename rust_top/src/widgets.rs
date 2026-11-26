use crate::theme::{self, RESET};
use std::collections::VecDeque;

const SPARK_CHARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

pub fn progress_bar(percent: f32, width: usize) -> String {
    let clamped = percent.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * width as f32).round() as usize;
    let empty = width.saturating_sub(filled);

    format!(
        "{}{}{}{}{}",
        theme::usage_color(clamped),
        "█".repeat(filled),
        theme::bar_empty_color(),
        "░".repeat(empty),
        RESET
    )
}

pub fn sparkline(history: &VecDeque<f32>, max_width: usize) -> String {
    let mut out = String::with_capacity(max_width * 16);
    for &val in history.iter().rev().take(max_width).rev() {
        let clamped = val.clamp(0.0, 100.0);
        let idx = ((clamped / 100.0) * (SPARK_CHARS.len() - 1) as f32).round() as usize;
        out.push_str(theme::usage_color(clamped));
        out.push(SPARK_CHARS[idx]);
    }
    out.push_str(RESET);
    out
}
