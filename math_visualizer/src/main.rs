use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};
use std::time::{Duration, Instant};

const SHADES: &[u8] = b" .:-=+*#%@";

type EvalFn = Box<dyn Fn(f64, f64, f64, f64) -> f64>;

fn compile_formula(expr_str: &str) -> Result<EvalFn, String> {
    let expr: meval::Expr = expr_str
        .parse()
        .map_err(|e: meval::Error| format!("Syntax error: {}", e))?;

    let func = expr
        .bind4("x", "y", "r", "t")
        .map_err(|e: meval::Error| format!("Variable error (use x, y, r, t): {}", e))?;

    Ok(Box::new(func))
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    let start = Instant::now();
    let mut current_eq = String::from("sin(r * 2.5 - t * 3) / (1 + r * 0.6) * 1.4");
    let mut eval_fn = compile_formula(&current_eq).expect("Default formula must compile");

    let mut editing = false;
    let mut input_buffer = String::new();
    let mut status_msg = String::from("Ready! Press [e] to type your own equation.");

    let mut yaw: f32 = 0.6;
    let mut pitch: f32 = 0.55;
    let mut zoom: f32 = 1.0;
    let mut auto_spin = true;

    loop {
        let frame_start = Instant::now();

        // Drain all pending key events per frame, ignoring KeyRelease events on Windows
        while event::poll(Duration::from_millis(0))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    execute!(stdout, Show, LeaveAlternateScreen, MoveTo(0, 0))?;
                    terminal::disable_raw_mode()?;
                    return Ok(());
                }

                if editing {
                    match key.code {
                        KeyCode::Enter => {
                            let trimmed = input_buffer.trim();
                            if !trimmed.is_empty() {
                                match compile_formula(trimmed) {
                                    Ok(new_fn) => {
                                        current_eq = trimmed.to_string();
                                        eval_fn = new_fn;
                                        status_msg = format!("Plotted: z = {}", current_eq);
                                    }
                                    Err(err) => {
                                        status_msg = err;
                                    }
                                }
                            }
                            editing = false;
                        }
                        KeyCode::Esc => {
                            editing = false;
                            status_msg = String::from("Cancelled edit.");
                        }
                        KeyCode::Backspace => {
                            input_buffer.pop();
                        }
                        KeyCode::Char(c) => {
                            input_buffer.push(c);
                        }
                        _ => {}
                    }
                } else {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            execute!(stdout, Show, LeaveAlternateScreen, MoveTo(0, 0))?;
                            terminal::disable_raw_mode()?;
                            return Ok(());
                        }
                        KeyCode::Char('e') | KeyCode::Char('/') => {
                            editing = true;
                            input_buffer = current_eq.clone();
                            status_msg = String::from(
                                "Type formula with x, y, r, t (e.g. sin(x*2 + t) * cos(y*2)) -> Enter",
                            );
                        }
                        KeyCode::Char('1') => {
                            current_eq = "sin(r * 2.5 - t * 3) / (1 + r * 0.6) * 1.4".into();
                            eval_fn = compile_formula(&current_eq).unwrap();
                            status_msg = "Preset 1: Animated Ripple".into();
                        }
                        KeyCode::Char('2') => {
                            current_eq = "sin(x * 1.5 + t * 2) * cos(y * 1.5 - t * 1.5) * 0.9".into();
                            eval_fn = compile_formula(&current_eq).unwrap();
                            status_msg = "Preset 2: Wave Interference".into();
                        }
                        KeyCode::Char('3') => {
                            current_eq = "(x^2 - y^2) * 0.22".into();
                            eval_fn = compile_formula(&current_eq).unwrap();
                            status_msg = "Preset 3: Hyperbolic Saddle".into();
                        }
                        KeyCode::Char('4') => {
                            current_eq = "exp(-r^2 * 0.5) * cos(r * 5 - t * 4) * 1.6".into();
                            eval_fn = compile_formula(&current_eq).unwrap();
                            status_msg = "Preset 4: Quantum Wave Packet".into();
                        }
                        KeyCode::Char(' ') => auto_spin = !auto_spin,
                        KeyCode::Left => {
                            auto_spin = false;
                            yaw -= 0.12;
                        }
                        KeyCode::Right => {
                            auto_spin = false;
                            yaw += 0.12;
                        }
                        KeyCode::Up => pitch = (pitch + 0.08).min(1.4),
                        KeyCode::Down => pitch = (pitch - 0.08).max(0.1),
                        KeyCode::Char('+') | KeyCode::Char('=') => zoom = (zoom + 0.1).min(2.5),
                        KeyCode::Char('-') => zoom = (zoom - 0.1).max(0.4),
                        _ => {}
                    }
                }
            }
        }

        if auto_spin && !editing {
            yaw += 0.022;
        }

        let (cols, rows) = terminal::size()?;
        let width = cols as usize;
        let height = (rows as usize).saturating_sub(3);

        let mut z_buffer = vec![f32::NEG_INFINITY; width * height];
        let mut char_buffer = vec![' '; width * height];
        let mut color_buffer = vec![(0u8, 0u8, 0u8); width * height];

        let t = start.elapsed().as_secs_f64();
        let (cos_y, sin_y) = (yaw.cos(), yaw.sin());
        let (cos_p, sin_p) = (pitch.cos(), pitch.sin());

        let range = 2.6_f64;
        let step = 0.075_f64;
        let mut x = -range;
        while x <= range {
            let mut y = -range;
            while y <= range {
                let r = (x * x + y * y).sqrt();
                let z_val = eval_fn(x, y, r, t);

                if z_val.is_finite() {
                    let xf = x as f32;
                    let yf = y as f32;
                    let zf = (z_val as f32).clamp(-3.0, 3.0);

                    let rx = xf * cos_y - yf * sin_y;
                    let ry = xf * sin_y + yf * cos_y;

                    let ty = ry * cos_p - zf * sin_p;
                    let tz = ry * sin_p + zf * cos_p;

                    let depth = ty + 6.5;
                    if depth > 0.5 {
                        let scale = (height as f32 * 0.85 * zoom) / depth;
                        let screen_x = (width as f32 * 0.5 + rx * scale * 2.0) as isize;
                        let screen_y = (height as f32 * 0.52 - tz * scale) as isize;

                        if screen_x >= 0
                            && screen_x < width as isize
                            && screen_y >= 0
                            && screen_y < height as isize
                        {
                            let idx = screen_y as usize * width + screen_x as usize;
                            let inv_depth = -depth;

                            if inv_depth > z_buffer[idx] {
                                z_buffer[idx] = inv_depth;

                                let norm_z = ((zf + 1.2) / 2.4).clamp(0.0, 1.0);
                                let shade_idx = (norm_z * (SHADES.len() - 1) as f32) as usize;
                                char_buffer[idx] = SHADES[shade_idx] as char;

                                let red = (norm_z * 255.0) as u8;
                                let green =
                                    ((1.0 - (norm_z - 0.5).abs() * 2.0) * 220.0 + 35.0) as u8;
                                let blue = ((1.0 - norm_z) * 255.0) as u8;
                                color_buffer[idx] = (red, green, blue);
                            }
                        }
                    }
                }
                y += step;
            }
            x += step;
        }

        let mut frame = String::with_capacity((width + 22) * (height + 3));
        for row in 0..height {
            frame.push_str(&format!("\x1b[{};1H", row + 1));
            for col in 0..width {
                let idx = row * width + col;
                let ch = char_buffer[idx];
                if ch == ' ' {
                    frame.push(' ');
                } else {
                    let (r, g, b) = color_buffer[idx];
                    frame.push_str(&format!("\x1b[38;2;{};{};{}m{}", r, g, b, ch));
                }
            }
            frame.push_str("\x1b[0m");
        }

        let fps = 1.0 / frame_start.elapsed().as_secs_f32().max(0.001);
        if editing {
            frame.push_str(&format!(
                "\x1b[{};1H\x1b[2K\x1b[33m EDIT FORMULA > z = {}█\x1b[0m",
                rows - 2,
                input_buffer
            ));
        } else {
            frame.push_str(&format!(
"\x1b[{};1H\x1b[2K\x1b[36m z = {}  |  {:.0} FPS\x1b[0m",
rows - 2,
current_eq,
fps.min(60.0)
));
}
frame.push_str(&format!(
"\x1b[{};1H\x1b[2K\x1b[32m {}\x1b[0m",
rows - 1,
status_msg
));
frame.push_str(&format!(
"\x1b[{};1H\x1b[2K\x1b[90m [e] Custom Equation | [1-4] Presets | [Arrows] Orbit | [+/-] Zoom | [Space] Pause | [q] Quit\x1b[0m",
rows
));
stdout.write_all(frame.as_bytes())?;
stdout.flush()?;
let elapsed = frame_start.elapsed();
if elapsed < Duration::from_millis(16) {
std::thread::sleep(Duration::from_millis(16) - elapsed);
}
}
execute!(stdout, Show, LeaveAlternateScreen, MoveTo(0, 0))?;
terminal::disable_raw_mode()?;
Ok(())
}