use crate::hasher::{self, DuplicateGroup};
use crate::scanner;
use eframe::egui::{self, Color32};
use std::fs;
use std::path::Path;
use std::time::Instant;

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([780.0, 560.0])
            .with_min_inner_size([560.0, 400.0])
            .with_title("RUST_DEDUP — Parallel Duplicate Finder"),
        ..Default::default()
    };

    eframe::run_native(
        "RUST_DEDUP",
        options,
        Box::new(|_cc| Ok(Box::new(DedupGui::new()))),
    )
}

struct DedupGui {
    folder_input: String,
    groups: Vec<DuplicateGroup>,
    status_text: String,
}

impl DedupGui {
    fn new() -> Self {
        Self {
            folder_input: r"C:\Users\ragha\Downloads".to_string(),
            groups: Vec::new(),
            status_text: "Enter a folder path and click Scan.".to_string(),
        }
    }

    fn run_scan(&mut self) {
        let root = Path::new(self.folder_input.trim());
        if !root.is_dir() {
            self.status_text = format!("Invalid folder: '{}'", root.display());
            self.groups.clear();
            return;
        }

        let start = Instant::now();
        let scan = scanner::find_size_candidates(root);
        self.groups = hasher::group_duplicates(scan.candidates);

        let total_dups: usize = self.groups.iter().map(|g| g.duplicates.len()).sum();
        let wasted_mb: f64 = self
            .groups
            .iter()
            .map(|g| (g.size * g.duplicates.len() as u64) as f64 / 1_048_576.0)
            .sum();

        self.status_text = format!(
            "Scanned {} files in {:.2?} — Found {} duplicate(s) wasting {:.2} MB",
            scan.total_files,
            start.elapsed(),
            total_dups,
            wasted_mb
        );
    }
}

impl eframe::App for DedupGui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().set_visuals(egui::Visuals::dark());

        let panel_frame = egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin::same(16));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                ui.heading(
                    egui::RichText::new("RUST_DEDUP — Parallel SHA-256 Scanner")
                        .color(Color32::from_rgb(79, 175, 255))
                        .strong(),
                );
                ui.add_space(8.0);

                // Folder Path Bar + Scan / Delete All Buttons
                ui.horizontal(|ui| {
                    let input = ui.add(
                        egui::TextEdit::singleline(&mut self.folder_input)
                            .desired_width(420.0)
                            .hint_text("Folder path to scan..."),
                    );
                    let enter =
                        input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    if ui.button("🔍 Scan").clicked() || enter {
                        self.run_scan();
                    }

                    if !self.groups.is_empty()
                        && ui
                            .button(
                                egui::RichText::new("🗑 Delete All Duplicates")
                                    .color(Color32::LIGHT_RED),
                            )
                            .clicked()
                    {
                        let mut deleted = 0;
                        for group in &mut self.groups {
                            group.duplicates.retain(|dup| {
                                if fs::remove_file(dup).is_ok() {
                                    deleted += 1;
                                    false
                                } else {
                                    true
                                }
                            });
                        }
                        self.groups.retain(|g| !g.duplicates.is_empty());
                        self.status_text = format!("Deleted {} duplicate file(s).", deleted);
                    }
                });

                ui.add_space(6.0);
                ui.label(egui::RichText::new(&self.status_text).color(Color32::LIGHT_GREEN));
                ui.separator();

                // Scrollable Duplicate Groups List
                let mut remove_action: Option<(usize, usize)> = None;

                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (g_idx, group) in self.groups.iter().enumerate() {
                        egui::Frame::NONE
                            .fill(Color32::from_gray(32))
                            .corner_radius(6.0)
                            .inner_margin(egui::Margin::same(10))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "SHA-256: {}...  ({:.2} MB each)",
                                            &group.hash[..12],
                                            group.size as f64 / 1_048_576.0
                                        ))
                                        .strong(),
                                    );
                                });

                                ui.label(
                                    egui::RichText::new(format!(
                                        "  [KEEP] {}",
                                        group.keep.display()
                                    ))
                                    .color(Color32::from_rgb(90, 225, 135)),
                                );

                                for (d_idx, dup) in group.duplicates.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "  [DUP]  {}",
                                                dup.display()
                                            ))
                                            .color(Color32::from_rgb(245, 175, 85)),
                                        );

                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),

                                            |ui| {
                                                if ui
                                                    .small_button(
                                                        egui::RichText::new("Delete")
                                                            .color(Color32::LIGHT_RED),
                                                    )
                                                    .clicked()
                                                {
                                                    remove_action = Some((g_idx, d_idx));
                                                }
                                            },
                                        );
                                    });
                                }
                            });
                        ui.add_space(6.0);
                    }
                });

                // Apply single-file delete safely after loop
                if let Some((g_idx, d_idx)) = remove_action {
                    let target = &self.groups[g_idx].duplicates[d_idx];
                    if fs::remove_file(target).is_ok() {
                        self.groups[g_idx].duplicates.remove(d_idx);
                        if self.groups[g_idx].duplicates.is_empty() {
                            self.groups.remove(g_idx);
                        }
                        self.status_text = "Deleted selected duplicate.".to_string();
                    }
                }
            });
    }
}
