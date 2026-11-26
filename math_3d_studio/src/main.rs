use eframe::egui::{self, Color32, Pos2, Shape, Stroke, Vec2};
use std::time::Instant;

type EvalFn = Box<dyn Fn(f64, f64, f64, f64) -> f64>;

fn compile_formula(expr_str: &str) -> Result<EvalFn, String> {
    let expr: meval::Expr = expr_str
        .parse()
        .map_err(|e: meval::Error| format!("Syntax error: {}", e))?;

    let func = expr
        .bind4("x", "y", "r", "t")
        .map_err(|e: meval::Error| format!("Use variables x, y, r, t: {}", e))?;

    Ok(Box::new(func))
}

#[derive(Clone, Copy)]
struct Point3D {
    x: f32,
    y: f32,
    z: f32,
}

struct Quad {
    pts: [Pos2; 4],
    depth: f32,
    fill: Color32,
}

struct Math3DApp {
    formula_input: String,
    active_eq: String,
    eval_fn: EvalFn,
    error_msg: Option<String>,
    start_time: Instant,

    yaw: f32,
    pitch: f32,
    zoom: f32,
    auto_spin: bool,
    show_wireframe: bool,
    show_axes: bool,
    resolution: usize,
}

impl Math3DApp {
    fn new() -> Self {
        let default_eq = "sin(r * 2.5 - t * 3) / (1 + r * 0.6) * 1.4".to_string();
        let eval_fn = compile_formula(&default_eq).unwrap();
        Self {
            formula_input: default_eq.clone(),
            active_eq: default_eq,
            eval_fn,
            error_msg: None,
            start_time: Instant::now(),
            yaw: 0.65,
            pitch: 0.55,
            zoom: 1.0,
            auto_spin: true,
            show_wireframe: true,
            show_axes: true,
            resolution: 48, // 48x48 = 2,304 smooth shaded 3D quads!
        }
    }

    fn apply_formula(&mut self, eq: &str) {
        match compile_formula(eq) {
            Ok(f) => {
                self.eval_fn = f;
                self.active_eq = eq.to_string();
                self.formula_input = eq.to_string();
                self.error_msg = None;
            }
            Err(err) => {
                self.error_msg = Some(err);
            }
        }
    }

    fn project(&self, p: Point3D, center: Pos2, scale_base: f32) -> Option<(Pos2, f32)> {
        let (cos_y, sin_y) = (self.yaw.cos(), self.yaw.sin());
        let (cos_p, sin_p) = (self.pitch.cos(), self.pitch.sin());

        let rx = p.x * cos_y - p.y * sin_y;
        let ry = p.x * sin_y + p.y * cos_y;

        let ty = ry * cos_p - p.z * sin_p;
        let tz = ry * sin_p + p.z * cos_p;

        let depth = ty + 7.5;
        if depth <= 0.5 {
            return None;
        }
        let scale = (scale_base * self.zoom) / depth;
        Some((Pos2::new(center.x + rx * scale, center.y - tz * scale), depth))
    }
}

impl eframe::App for Math3DApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().set_visuals(egui::Visuals::dark());
        ui.ctx().request_repaint(); // Smooth 60+ FPS animation

        // Top Control Bar
        egui::Panel::top("controls").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("z =").strong().size(16.0));
                let input = ui.add(
                    egui::TextEdit::singleline(&mut self.formula_input)
                        .desired_width(340.0)
                        .hint_text("Enter formula with x, y, r, t..."),
                );

                let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Plot").clicked() || enter {
                    let eq = self.formula_input.clone();
                    self.apply_formula(&eq);
                }

                ui.separator();
                if ui.button("Ripple").clicked() {
                    self.apply_formula("sin(r * 2.5 - t * 3) / (1 + r * 0.6) * 1.4");
                }
                if ui.button("Waves").clicked() {
                    self.apply_formula("sin(x * 1.5 + t * 2) * cos(y * 1.5 - t * 1.5) * 0.9");
                }
                if ui.button("Saddle").clicked() {
                    self.apply_formula("(x^2 - y^2) * 0.22");
                }
                if ui.button("Quantum").clicked() {
                    self.apply_formula("exp(-r^2 * 0.5) * cos(r * 5 - t * 4) * 1.6");
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.auto_spin, "Auto-Spin");
                ui.checkbox(&mut self.show_wireframe, "Mesh Grid");
                ui.checkbox(&mut self.show_axes, "3D Axes");
                ui.add(egui::Slider::new(&mut self.resolution, 20..=72).text("Detail"));

                if let Some(err) = &self.error_msg {
                    ui.label(egui::RichText::new(err).color(Color32::LIGHT_RED));
                } else {
                    ui.label(
                        egui::RichText::new("Drag mouse to orbit • Scroll wheel to zoom")
                            .weak(),
                    );
                }
            });
            ui.add_space(4.0);
        });

        // Main 3D Viewport
        egui::CentralPanel::default().show(ui, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(ui.available_size(), egui::Sense::drag());

            // Mouse Drag Orbit & Scroll Zoom
            if response.dragged() {
                self.auto_spin = false;
                let delta = response.drag_delta();
                self.yaw += delta.x * 0.01;
                self.pitch = (self.pitch + delta.y * 0.01).clamp(-1.45, 1.45);
            }
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 && response.hovered() {
                self.zoom = (self.zoom + scroll * 0.0015).clamp(0.3, 3.5);
            }

            if self.auto_spin {
                self.yaw += 0.012;
            }

            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 0.0, Color32::from_rgb(14, 16, 22));

            let center = rect.center();
            let scale_base = rect.height().min(rect.width()) * 0.85;
            let t = self.start_time.elapsed().as_secs_f64();

            // Sample 3D Height Grid
            let n = self.resolution;
            let range = 2.8_f64;
            let mut grid = vec![vec![Point3D { x: 0.0, y: 0.0, z: 0.0 }; n + 1]; n + 1];
            let mut valid = vec![vec![false; n + 1]; n + 1];

            for i in 0..=n {
                let x = -range + (2.0 * range * i as f64) / n as f64;
                for j in 0..=n {
                    let y = -range + (2.0 * range * j as f64) / n as f64;
                    let r = (x * x + y * y).sqrt();
                    let z = (self.eval_fn)(x, y, r, t);
                    if z.is_finite() {
                        grid[i][j] = Point3D {
                            x: x as f32,
                            y: y as f32,
                            z: (z as f32).clamp(-3.5, 3.5),
                        };
                        valid[i][j] = true;
                    }
                }
            }

            // Build Shaded 3D Polygons (Quads)
            let mut quads = Vec::with_capacity(n * n);
            let light_dir = Vec2::new(0.55, -0.65);

            for i in 0..n {
                for j in 0..n {
                    if !(valid[i][j] && valid[i + 1][j] && valid[i + 1][j + 1] && valid[i][j + 1]) {
                        continue;
                    }

                    let p00 = grid[i][j];
                    let p10 = grid[i + 1][j];
                    let p11 = grid[i + 1][j + 1];
                    let p01 = grid[i][j + 1];

                    if let (Some((s00, d00)), Some((s10, d10)), Some((s11, d11)), Some((s01, d01))) = (
                        self.project(p00, center, scale_base),
                        self.project(p10, center, scale_base),
                        self.project(p11, center, scale_base),
                        self.project(p01, center, scale_base),
                    ) {
                        // Compute true 3D surface normal for realistic lighting
                        let ux = p10.x - p00.x;
                        let uz = p10.z - p00.z;
                        let vy = p01.y - p00.y;
                        let vz = p01.z - p00.z;

                        let nx = -uz * vy;
                        let ny = -ux * vz;
                        let nz = ux * vy;
                        let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
                        let (nx, ny, nz) = (nx / len, ny / len, nz / len);

                        let diff = (nx * light_dir.x + ny * light_dir.y + nz * 0.6).abs();
                        let spec = diff.powf(12.0) * 0.45;
                        let shade = (0.28 + diff * 0.72 + spec).clamp(0.15, 1.3);

                        let avg_z = (p00.z + p10.z + p11.z + p01.z) * 0.25;
                        let norm_z = ((avg_z + 1.3) / 2.6).clamp(0.0, 1.0);

                        let r = ((norm_z * 230.0 + 25.0) * shade + spec * 160.0).clamp(0.0, 255.0) as u8;
                        let g = (((1.0 - (norm_z - 0.5).abs() * 1.9) * 210.0 + 45.0) * shade + spec * 160.0)
                            .clamp(0.0, 255.0) as u8;
                        let b = (((1.0 - norm_z) * 230.0 + 25.0) * shade + spec * 160.0).clamp(0.0, 255.0) as u8;

                        quads.push(Quad {
                            pts: [s00, s10, s11, s01],
                            depth: (d00 + d10 + d11 + d01) * 0.25,
                            fill: Color32::from_rgb(r, g, b),
                        });
                    }
                }
            }

            // Painter's Algorithm: Sort back-to-front so overlapping hills hide valleys naturally
            quads.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal));

            let wire_stroke = if self.show_wireframe {
                Stroke::new(0.6, Color32::from_rgba_unmultiplied(15, 20, 30, 110))
            } else {
                Stroke::NONE
            };

for q in quads {
painter.add(Shape::convex_polygon(q.pts.to_vec(), q.fill, wire_stroke));
}
// Draw Crisp Anti-Aliased 3D Axes
if self.show_axes {
let axes = [
(Point3D { x: -3.2, y: 0.0, z: 0.0 }, Point3D { x: 3.2, y: 0.0, z: 0.0 }, Color32::from_rgb(245, 85, 85), "X"),
(Point3D { x: 0.0, y: -3.2, z: 0.0 }, Point3D { x: 0.0, y: 3.2, z: 0.0 }, Color32::from_rgb(85, 235, 130), "Y"),
(Point3D { x: 0.0, y: 0.0, z: -2.2 }, Point3D { x: 0.0, y: 0.0, z: 2.2 }, Color32::from_rgb(85, 200, 255), "Z"),
];
for (p1, p2, col, label) in axes {
if let (Some((s1, _)), Some((s2, _))) = (
self.project(p1, center, scale_base),
self.project(p2, center, scale_base),
) {
painter.line_segment([s1, s2], Stroke::new(2.0, col));
painter.text(
s2 + Vec2::new(6.0, -6.0),
egui::Align2::LEFT_CENTER,
label,
egui::FontId::proportional(15.0),
col,
);
}
}
}
});
}
}
fn main() -> eframe::Result {
let options = eframe::NativeOptions {
viewport: egui::ViewportBuilder::default()
.with_inner_size([960.0, 680.0])
.with_title("Rust 3D Math Studio"),
..Default::default()
};
eframe::run_native(
"Rust 3D Math Studio",
options,
Box::new(|_cc| Ok(Box::new(Math3DApp::new()))),
)
}
