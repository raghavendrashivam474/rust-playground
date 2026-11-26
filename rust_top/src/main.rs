mod gui;
mod metrics;
mod theme;
mod widgets;

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use metrics::{Monitor, SortBy};
use std::env;
use std::io::{self, Write};
use std::time::{Duration, Instant};
use theme::{BLUE, BOLD, CYAN, DIM, RESET, YELLOW};

fn main() {
    let use_cli = env::args().any(|arg| arg == "--cli");

    if use_cli {
        if let Err(e) = run_cli() {
            eprintln!("Terminal error: {}", e);
        }
    } else if let Err(e) = gui::run() {
        eprintln!("GUI error: {}", e);
    }
}

fn run_cli() -> io::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    let mut monitor = Monitor::new();
    let mut last_tick = Instant::now();

    loop {
        while event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => {
                        execute!(stdout, Show, LeaveAlternateScreen, MoveTo(0, 0))?;
                        terminal::disable_raw_mode()?;
                        return Ok(());
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        execute!(stdout, Show, LeaveAlternateScreen, MoveTo(0, 0))?;
                        terminal::disable_raw_mode()?;
                        return Ok(());
                    }
                    KeyCode::Char('m') => monitor.sort_by = SortBy::Memory,
                    KeyCode::Char('c') => monitor.sort_by = SortBy::Cpu,
                    _ => {}
                }
            }
        }

        if last_tick.elapsed() >= Duration::from_millis(750) {
            monitor.refresh();
            last_tick = Instant::now();
        }

        let (cols, rows) = terminal::size()?;
        let width = cols as usize;
        let height = rows as usize;

        let core_rows = (monitor.snapshot(0).core_usages.len() + 1) / 2;
        let table_start = (8 + core_rows).min(height.saturating_sub(4));
        let max_procs = height.saturating_sub(table_start + 2);
        let snap = monitor.snapshot(max_procs);

        let mut frame = String::with_capacity(width * height * 2);

        frame.push_str(&format!(
            "\x1b[1;1H\x1b[2K{} RUST_TOP {}│ {}{}{} ({}) │ Cores: {}{}{}",
            CYAN, RESET, BOLD, snap.host, RESET, snap.os, YELLOW, snap.core_usages.len(), RESET
        ));

        let bar_w = width.saturating_sub(36).clamp(10, 42);
        frame.push_str(&format!(
            "\x1b[3;1H\x1b[2K CPU Total : [{}] {}{:5.1}%{}",
            widgets::progress_bar(snap.total_cpu, bar_w),
            BOLD,
            snap.total_cpu,
            RESET
        ));
        frame.push_str(&format!(
            "\x1b[4;1H\x1b[2K RAM Usage : [{}] {}{:4.1}/{:.1} GB ({:.0}%){}",
            widgets::progress_bar(snap.mem_percent, bar_w),
            BOLD,
            snap.used_mem_gb,
            snap.total_mem_gb,
            snap.mem_percent,
            RESET
        ));
        frame.push_str(&format!(
            "\x1b[5;1H\x1b[2K CPU Trend : [{}]",
            widgets::sparkline(&monitor.cpu_history, bar_w)
        ));

        let mini_bar_w = (width / 2).saturating_sub(20).clamp(6, 22);
        for row_idx in 0..core_rows {
            let term_row = 7 + row_idx;
            if term_row + 5 >= height {
                break;
            }
            frame.push_str(&format!("\x1b[{};1H\x1b[2K", term_row));

            let left_i = row_idx * 2;
            if let Some(&usage) = snap.core_usages.get(left_i) {
                frame.push_str(&format!(
                    " Core {:02} [{}] {:4.0}%   ",
                    left_i,
                    widgets::progress_bar(usage, mini_bar_w),
                    usage
                ));
            }

            let right_i = left_i + 1;
            if let Some(&usage) = snap.core_usages.get(right_i) {
                frame.push_str(&format!(
                    "Core {:02} [{}] {:4.0}%",
                    right_i,
                    widgets::progress_bar(usage, mini_bar_w),
                    usage
                ));
            }
        }

        let sort_label = match monitor.sort_by {
            SortBy::Memory => "MEMORY",
            SortBy::Cpu => "CPU",
        };
        frame.push_str(&format!(
            "\x1b[{};1H\x1b[2K{} {:<8} {:<28} {:>9} {:>12}   (Sorted by {}){}",
            table_start, BLUE, "PID", "PROCESS NAME", "CPU %", "RAM (MB)", sort_label, RESET
        ));

        for (i, proc) in snap.processes.iter().enumerate() {
            let r = table_start + 1 + i;
            frame.push_str(&format!(
                "\x1b[{};1H\x1b[2K {:<8} {:<28} {:>8.1}% {:>11.1}",
                r, proc.pid, proc.name, proc.cpu, proc.mem_mb
            ));
        }

        frame.push_str(&format!(
            "\x1b[{};1H\x1b[2K{} Controls: [c] Sort by CPU | [m] Sort by Memory | [q] / [Esc] Quit{}",
            height, DIM, RESET
        ));

        stdout.write_all(frame.as_bytes())?;
        stdout.flush()?;
    }
}
