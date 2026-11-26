use eframe::egui;
use std::fs;

const FILE_NAME: &str = "tasks.txt";

#[derive(PartialEq, Clone, Copy)]
enum Filter {
    All,
    Active,
    Completed,
}

struct Task {
    completed: bool,
    description: String,
}

impl Task {
    fn to_file_string(&self) -> String {
        let status = if self.completed { "x" } else { " " };
        format!("[{}] {}", status, self.description)
    }

    fn from_file_string(line: &str) -> Task {
        let completed = line.starts_with("[x]");
        let description = line.get(4..).unwrap_or(line).to_string();
        Task {
            completed,
            description,
        }
    }
}

struct TodoApp {
    tasks: Vec<Task>,
    new_task_input: String,
    filter: Filter,
    dark_mode: bool,
    editing_index: Option<usize>,
    edit_buffer: String,
}

impl TodoApp {
    fn load() -> Self {
        let contents = fs::read_to_string(FILE_NAME).unwrap_or_default();
        let tasks = contents.lines().map(Task::from_file_string).collect();
        Self {
            tasks,
            new_task_input: String::new(),
            filter: Filter::All,
            dark_mode: true,
            editing_index: None,
            edit_buffer: String::new(),
        }
    }

    fn save_to_file(&self) {
        let lines: Vec<String> = self.tasks.iter().map(|t| t.to_file_string()).collect();
        let data = if lines.is_empty() {
            String::new()
        } else {
            lines.join("\n") + "\n"
        };
        let _ = fs::write(FILE_NAME, data);
    }
}

impl eframe::App for TodoApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };

        let accent = egui::Color32::from_rgb(79, 142, 247);
        visuals.selection.bg_fill = accent;
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, accent);
        ui.ctx().set_visuals(visuals);

        let panel_frame = egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin::same(16));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new("Tasks").size(24.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let theme_label = if self.dark_mode { "☀ Light" } else { "🌙 Dark" };
                        if ui.button(theme_label).clicked() {
                            self.dark_mode = !self.dark_mode;
                        }
                    });
                });

                let total = self.tasks.len();
                let done_count = self.tasks.iter().filter(|t| t.completed).count();
                let active_count = total - done_count;
                let progress = if total == 0 {
                    0.0
                } else {
                    done_count as f32 / total as f32
                };

                ui.add_space(8.0);
                ui.add(
                    egui::ProgressBar::new(progress)
                        .fill(accent)
                        .text(format!("{}/{} completed", done_count, total))
                        .animate(true),
                );
                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    let button_width = 64.0;
                    let input_width = (ui.available_width() - button_width - 8.0).max(100.0);

                    let input = ui.add_sized(
                        [input_width, 32.0],
                        egui::TextEdit::singleline(&mut self.new_task_input)
                            .hint_text("What needs to be done?")
                            .margin(egui::Margin::symmetric(10, 6)),
                    );

                    let enter_pressed =
                        input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    let add_btn = egui::Button::new(
                        egui::RichText::new("+ Add")
                            .color(egui::Color32::WHITE)
                            .strong(),
                    )
                    .fill(accent)
                    .corner_radius(6.0);

                    let add_clicked = ui.add_sized([button_width, 32.0], add_btn).clicked();

                    if (add_clicked || enter_pressed) && !self.new_task_input.trim().is_empty() {
                        self.tasks.push(Task {
                            completed: false,
                            description: self.new_task_input.trim().to_string(),
                        });
                        self.new_task_input.clear();
                        self.save_to_file();
                        input.request_focus();
                    }
                });

                ui.add_space(12.0);

                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.filter,
                        Filter::All,
                        format!("All ({})", total),
                    );
                    ui.selectable_value(
                        &mut self.filter,
                        Filter::Active,
                        format!("Active ({})", active_count),
                    );
                    ui.selectable_value(
                        &mut self.filter,
                        Filter::Completed,
                        format!("Done ({})", done_count),
                    );
                });

                ui.separator();
                ui.add_space(6.0);

                let mut changed = false;
                let mut delete_index: Option<usize> = None;
                let mut swap_indices: Option<(usize, usize)> = None;

                let (card_bg, card_border) = if self.dark_mode {
                    (egui::Color32::from_gray(34), egui::Color32::from_gray(52))
                } else {
                    (egui::Color32::from_gray(246), egui::Color32::from_gray(218))
                };

                egui::ScrollArea::vertical()
                    .max_height(280.0)
                    .show(ui, |ui| {
                        let mut visible_count = 0;

                        for index in 0..self.tasks.len() {
                            let show_task = match self.filter {
                                Filter::All => true,
                                Filter::Active => !self.tasks[index].completed,
                                Filter::Completed => self.tasks[index].completed,
                            };

                            if !show_task {
                                continue;
                            }
                            visible_count += 1;

                            egui::Frame::NONE
                                .fill(card_bg)
                                .stroke(egui::Stroke::new(1.0, card_border))
                                .corner_radius(8.0)
                                .inner_margin(egui::Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut self.tasks[index].completed, "").changed() {
                                            changed = true;
                                        }

                                        if self.editing_index == Some(index) {
                                            let edit_box = ui.add(
                                                egui::TextEdit::singleline(&mut self.edit_buffer)
                                                    .desired_width(ui.available_width() - 70.0),
                                            );
                                            edit_box.request_focus();

                                            let save_edit = ui.input(|i| i.key_pressed(egui::Key::Enter))
                                                || edit_box.lost_focus();
                                            let cancel_edit =
                                                ui.input(|i| i.key_pressed(egui::Key::Escape));

                                            if cancel_edit {
                                                self.editing_index = None;
                                            } else if save_edit {
                                                if !self.edit_buffer.trim().is_empty() {
                                                    self.tasks[index].description =
                                                        self.edit_buffer.trim().to_string();
                                                    changed = true;
                                                }
                                                self.editing_index = None;
                                            }
                                        } else {
                                            let text = if self.tasks[index].completed {
                                                egui::RichText::new(&self.tasks[index].description)
                                                    .strikethrough()
                                                    .weak()
                                            } else {
                                                egui::RichText::new(&self.tasks[index].description)
                                            };

                                            let label_resp = ui
                                                .add(egui::Label::new(text).sense(egui::Sense::click()))
                                                .on_hover_text("Double-click to edit");

                                            if label_resp.double_clicked() {
                                                self.editing_index = Some(index);
                                                self.edit_buffer =
                                                    self.tasks[index].description.clone();
                                            }
                                        }

                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .small_button(
                                                        egui::RichText::new("×")
                                                            .color(egui::Color32::LIGHT_RED),
                                                    )
                                                    .on_hover_text("Delete")
                                                    .clicked()
                                                {
                                                    delete_index = Some(index);
                                                }

                                                if self.filter == Filter::All {
                                                    if index + 1 < self.tasks.len()
                                                        && ui
                                                            .small_button("↓")
                                                            .on_hover_text("Move down")
                                                            .clicked()
                                                    {
                                                        swap_indices = Some((index, index + 1));
                                                    }
                                                    if index > 0
                                                        && ui
                                                            .small_button("↑")
                                                            .on_hover_text("Move up")
                                                            .clicked()
                                                    {
                                                        swap_indices = Some((index, index - 1));
                                                    }
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(6.0);
                        }

                        if visible_count == 0 {
                            ui.add_space(32.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("✨ All clear! Nothing here.")
                                        .size(15.0)
                                        .weak(),
                                );
                            });
                        }
                    });

                if let Some((a, b)) = swap_indices {
                    self.tasks.swap(a, b);
                    changed = true;
                }

                if let Some(idx) = delete_index {
                    self.tasks.remove(idx);
                    if self.editing_index == Some(idx) {
                        self.editing_index = None;
                    }
                    changed = true;
                }

                if changed {
                    self.save_to_file();
                }

                if !self.tasks.is_empty() {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if done_count > 0 && ui.button("Clear Completed").clicked() {
                            self.tasks.retain(|t| !t.completed);
                            self.save_to_file();
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(
                                    egui::RichText::new("Clear All")
                                        .color(egui::Color32::LIGHT_RED),
                                )
                                .clicked()
                            {
                                self.tasks.clear();
                                self.save_to_file();
                            }
                        });
                    });
                }
            });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([430.0, 520.0])
            .with_min_inner_size([350.0, 380.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Rust To-Do App",
        options,
        Box::new(|_cc| Ok(Box::new(TodoApp::load()))),
    )
}