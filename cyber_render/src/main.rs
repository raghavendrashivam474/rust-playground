use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};
use std::time::{Duration, Instant};

const SHADES: &[u8] = b" .:-=+*#%@";

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    fn normalize(self) -> Self {
        let len = self.length().max(1e-6);
        Self::new(self.x / len, self.y / len, self.z / len)
    }
    fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
    fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
    fn rotate_xy(self, a: f32) -> Self {
        Self::new(
            self.x * a.cos() - self.y * a.sin(),
            self.x * a.sin() + self.y * a.cos(),
            self.z,
        )
    }
    fn rotate_xz(self, a: f32) -> Self {
        Self::new(
            self.x * a.cos() - self.z * a.sin(),
            self.y,
            self.x * a.sin() + self.z * a.cos(),
        )
    }
}

fn hash_u32(mut x: u32) -> u32 {
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    x
}

fn scene_sdf(p: Vec3, t: f32) -> f32 {
    let q = p.rotate_xz(t * 0.9).rotate_xy(t * 0.6);

    let twist = (q.y * 2.5 + t * 2.0).sin() * 0.18;
    let q = q.rotate_xz(twist);

    let major_r = 1.15;
    let minor_r = 0.42 + 0.08 * (t * 3.0 + q.x * 4.0).sin();
    let ring_x = (q.x * q.x + q.z * q.z).sqrt() - major_r;
    let torus_dist = (ring_x * ring_x + q.y * q.y).sqrt() - minor_r;

    let moon_pos = Vec3::new(
        (t * 1.8).cos() * 1.9,
        (t * 2.4).sin() * 0.7,
        (t * 1.8).sin() * 1.9,
    );
    let sphere_dist = p.sub(moon_pos).length() - 0.35;

    let k = 0.45;
    let h = (0.5 + 0.5 * (sphere_dist - torus_dist) / k).clamp(0.0, 1.0);
    sphere_dist * (1.0 - h) + torus_dist * h - k * h * (1.0 - h)
}

fn calc_normal(p: Vec3, t: f32) -> Vec3 {
    let e = 0.002;
    Vec3::new(
        scene_sdf(Vec3::new(p.x + e, p.y, p.z), t) - scene_sdf(Vec3::new(p.x - e, p.y, p.z), t),
        scene_sdf(Vec3::new(p.x, p.y + e, p.z), t) - scene_sdf(Vec3::new(p.x, p.y - e, p.z), t),
        scene_sdf(Vec3::new(p.x, p.y, p.z + e), t) - scene_sdf(Vec3::new(p.x, p.y, p.z - e), t),
    )
    .normalize()
}

fn main() -> io::Result<()> {
    let mut stdout = io::stdout();

    // Switch to Alternate Screen (no scrollbar, renders cleanly in place)
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    let start = Instant::now();
    let light_dir = Vec3::new(0.6, 0.8, -0.7).normalize();
    let cam_pos = Vec3::new(0.0, 0.0, -3.4);

    loop {
        let frame_start = Instant::now();

        // Exit cleanly on 'q', 'Esc', or 'Ctrl+C'
        if event::poll(Duration::from_millis(1))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q')
                    || key.code == KeyCode::Esc
                    || (key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL))
                {
                    break;
                }
            }
        }

        // Read live terminal dimensions so it NEVER overflows or scrolls
        let (cols, rows) = terminal::size()?;
        let width = cols as usize;
        let height = (rows as usize).saturating_sub(1); // Reserve 1 bottom row for status bar
        let aspect = (width as f32 / height.max(1) as f32) * 0.48;

        let t = start.elapsed().as_secs_f32();
        let mut frame = String::with_capacity((width + 24) * height);

        for y in 0..height {
            // Jump directly to row (y + 1), column 1 — zero '\n' scrolling!
            frame.push_str(&format!("\x1b[{};1H", y + 1));

            for x in 0..width {
                let u = ((x as f32 / width.max(1) as f32) * 2.0 - 1.0) * aspect;
                let v = -((y as f32 / height.max(1) as f32) * 2.0 - 1.0);

                let ray_dir = Vec3::new(u, v, 1.4).normalize();
                let mut dist_traveled = 0.0;
                let mut hit = false;

                for _ in 0..44 {
                    let pos = cam_pos.add(ray_dir.mul(dist_traveled));
                    let d = scene_sdf(pos, t);
                    if d < 0.006 {
                        hit = true;
                        break;
                    }
                    dist_traveled += d;
                    if dist_traveled > 8.0 {
                        break;
                    }
                }

                if hit {
                    let hit_pos = cam_pos.add(ray_dir.mul(dist_traveled));
                    let normal = calc_normal(hit_pos, t);

                    let diff = normal.dot(light_dir).max(0.05);
                    let rim = (1.0 - normal.dot(ray_dir.mul(-1.0)).max(0.0)).powf(2.0) * 0.5;
                    let brightness = (diff + rim).clamp(0.0, 1.0);

                    let shade_idx = (brightness * (SHADES.len() - 1) as f32) as usize;
                    let ch = SHADES[shade_idx] as char;

                    let r = ((normal.x * 0.5 + 0.5) * 255.0) as u8;
                    let g = ((normal.y * 0.5 + 0.5) * 255.0) as u8;
                    let b = (((t * 1.5).sin() * 0.5 + 0.5) * 200.0 + 55.0) as u8;

                    frame.push_str(&format!("\x1b[38;2;{};{};{}m{}", r, g, b, ch));
                } else {
                    // Matrix Binary Rain Background
                    let h = hash_u32((x as u32 + 1).wrapping_mul(747796405));
                    let speed = 10.0 + (h % 18) as f32;
                    let offset = ((h >> 8) % 100) as f32;
                    let trail_len = 8.0 + ((h >> 16) % 14) as f32;

                    let cycle = height as f32 + trail_len;
                    let head_y = (t * speed + offset) % cycle;
                    let dist_behind_head = head_y - (y as f32);

                    if dist_behind_head >= 0.0 && dist_behind_head < trail_len {
                        let bit_seed = (x as u32)
                            .wrapping_mul(374761393)
                            .wrapping_add((y as u32).wrapping_mul(668265263))
                            .wrapping_add((t * 12.0) as u32);
                        let bit = if hash_u32(bit_seed) & 1 == 0 {
                            '0'
                        } else {
                            '1'
                        };

                        if dist_behind_head < 1.2 {
                            frame.push_str(&format!("\x1b[38;2;200;255;210m{}", bit));
                        } else {
                            let fade = 1.0 - (dist_behind_head / trail_len);
                            let g = (fade * 190.0 + 30.0) as u8;
                            let r = (fade * 35.0) as u8;
                            frame.push_str(&format!("\x1b[38;2;{};{};20m{}", r, g, bit));
                        }
                    } else {
                        frame.push(' ');
                    }
                }
            }
            frame.push_str("\x1b[0m");
        }

        // Pin status bar to the exact bottom row without printing a trailing newline
        let fps = 1.0 / frame_start.elapsed().as_secs_f32().max(0.001);
        frame.push_str(&format!(
            "\x1b[{};1H\x1b[2K\x1b[32m MATRIX 3D RAYMARCHER | {}x{} | {:.0} FPS | Press 'q' or Esc to exit\x1b[0m",
            rows,
            width,
            height,
            fps.min(60.0)
        ));

        stdout.write_all(frame.as_bytes())?;
        stdout.flush()?;

        let elapsed = frame_start.elapsed();
        if elapsed < Duration::from_millis(16) {
            std::thread::sleep(Duration::from_millis(16) - elapsed);
        }
    }

    // Restore original terminal screen and cursor cleanly
    execute!(stdout, Show, LeaveAlternateScreen, MoveTo(0, 0))?;
    terminal::disable_raw_mode()?;
    Ok(())
}
