use crate::metrics::{Monitor, SortBy};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use std::time::{Duration, Instant};

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([840.0, 640.0])
            .with_min_inner_size([640.0, 480.0])
            .with_title("RUST_TOP — System Monitor"),
        ..Default::default()
    };

    eframe::run_native(
        "RUST_TOP",
        options,
        Box::new(|_cc| Ok(Box::new(RustTopGui::new()))),
    )
}

struct RustTopGui {
    monitor: Monitor,
    last_tick: Instant,
    search_filter: String,
}

impl RustTopGui {
    fn new() -> Self {
        let mut monitor = Monitor::new();
        monitor.refresh();
        Self {
            monitor,
            last_tick: Instant::now(),
            search_filter: String::new(),
        }
    }

    fn usage_color(percent: f32) -> Color32 {
        if percent > 80.0 {
            Color32::from_rgb(245, 85, 85)
        } else if percent > 50.0 {
            Color32::from_rgb(245, 195, 65)
        } else {
            Color32::from_rgb(80, 225, 135)
        }
    }
}

impl eframe::App for RustTopGui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().set_visuals(egui::Visuals::dark());
        ui.ctx().request_repaint_after(Duration::from_millis(100));

        if self.last_tick.elapsed() >= Duration::from_millis(750) {
            self.monitor.refresh();
            self.last_tick = Instant::now();
        }

        let snap = self.monitor.snapshot(150);

        let panel_frame = egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin::same(16));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                // 1. Header Banner
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new("RUST_TOP")
                            .color(Color32::from_rgb(79, 175, 255))
                            .strong(),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "│  {} ({})  │  {} Logical Cores",
                            snap.host,
                            snap.os,
                            snap.core_usages.len()
                        ))
                        .weak(),
                    );
                });

                ui.add_space(10.0);

                // 2. Global CPU & RAM Bars
                ui.columns(2, |cols| {
                    cols[0].group(|ui| {
                        ui.label(egui::RichText::new("Total CPU Usage").strong());
                        ui.add_space(4.0);
                        ui.add(
                            egui::ProgressBar::new((snap.total_cpu / 100.0).clamp(0.0, 1.0))
                                .fill(Self::usage_color(snap.total_cpu))
                                .text(format!("{:.1}%", snap.total_cpu)),
                        );
                    });

                    cols[1].group(|ui| {
                        ui.label(egui::RichText::new("Memory (RAM)").strong());
                        ui.add_space(4.0);
                        ui.add(
                            egui::ProgressBar::new((snap.mem_percent / 100.0).clamp(0.0, 1.0))
                                .fill(Self::usage_color(snap.mem_percent))
                                .text(format!(
                                    "{:.1} / {:.1} GB ({:.0}%)",
                                    snap.used_mem_gb, snap.total_mem_gb, snap.mem_percent
                                )),
                        );
                    });
                });

                ui.add_space(8.0);

                // 3. Smooth Live CPU History Line Graph
                ui.group(|ui| {
                    ui.label(egui::RichText::new("CPU History Trend (Last 45s)").weak());
                    let (rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 54.0),
                        egui::Sense::hover(),
                    );
                    let painter = ui.painter_at(rect);
                    painter.rect_filled(rect, 4.0, Color32::from_gray(22));

                    let history = &self.monitor.cpu_history;
                    if history.len() >= 2 {
                        let step_x = rect.width() / 59.0;
                        let start_x = rect.right() - (history.len() - 1) as f32 * step_x;

                        let points: Vec<Pos2> = history
                            .iter()
                            .enumerate()
                            .map(|(i, &val)| {
                                let x = start_x + i as f32 * step_x;
                                let y = rect.bottom()
                                    - (val.clamp(0.0, 100.0) / 100.0) * (rect.height() - 6.0)
                                    - 3.0;
                                Pos2::new(x, y)
                            })
                            .collect();

                        painter.add(egui::Shape::line(
                            points,
                            Stroke::new(2.0, Color32::from_rgb(80, 225, 135)),
                        ));
                    }
                });

                ui.add_space(8.0);

                // 4. Per-Core Grid (2 Columns)
                ui.group(|ui| {
                    ui.label(egui::RichText::new("Logical Cores").strong());
                    ui.add_space(4.0);
                    egui::Grid::new("cores_grid")
                        .num_columns(4)
                        .spacing([12.0, 4.0])
                        .show(ui, |ui| {
                            for (i, &usage) in snap.core_usages.iter().enumerate() {
                                ui.label(format!("Core {:02}", i));
                                ui.add_sized(
                                    [140.0, 14.0],
                                    egui::ProgressBar::new((usage / 100.0).clamp(0.0, 1.0))
                                        .fill(Self::usage_color(usage))
                                        .text(format!("{:.0}%", usage)),
                                );
                                if i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                });

                ui.add_space(10.0);

                // 5. Process Controls & Search Filter
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Processes").strong());
                    ui.selectable_value(&mut self.monitor.sort_by, SortBy::Cpu, "Sort: CPU");
                    ui.selectable_value(&mut self.monitor.sort_by, SortBy::Memory, "Sort: RAM");

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search_filter)
                                .desired_width(180.0)
                                .hint_text("Filter by process name..."),
                        );
                    });
                });

                ui.separator();

                // 6. Scrollable Process Table
                egui::ScrollArea::vertical().show(ui, |ui| {
                    egui::Grid::new("proc_table")
                        .num_columns(4)
                        .striped(true)
                        .spacing([24.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("PID").strong());
                            ui.label(egui::RichText::new("PROCESS NAME").strong());
                            ui.label(egui::RichText::new("CPU %").strong());
                            ui.label(egui::RichText::new("RAM (MB)").strong());
                            ui.end_row();

                            let query = self.search_filter.to_lowercase();
                            for proc in &snap.processes {
                                if !query.is_empty()
                                    && !proc.name.to_lowercase().contains(&query)
                                {
                                    continue;
                                }
                                ui.label(&proc.pid);
                                ui.label(&proc.name);
                                ui.label(
                                    egui::RichText::new(format!("{:.1}%", proc.cpu))
                                        .color(Self::usage_color(proc.cpu)),
                                );
                                ui.label(format!("{:.1}", proc.mem_mb));
                                ui.end_row();
                            }
                        });
                });
            });
    }
}
