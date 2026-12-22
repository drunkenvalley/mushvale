use crate::console::Console;
use eframe::App;
use eframe::egui::{self, Align, CentralPanel, Layout, Panel, ScrollArea, TextEdit};

pub struct MainWindow {
    pub console: Console,
    pub input: String,
}

impl App for MainWindow {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        Panel::bottom("input_area").show(ui, |ui| {
            ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
                let response = ui.add(TextEdit::singleline(&mut self.input).desired_rows(4));
                if response.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && !self.input.trim().is_empty()
                {
                    let line = self.input.trim_end().to_string();
                    self.console.send(line);
                    self.input.clear();
                    response.request_focus();
                }
            });
        });

        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    let lines = self.console.lines.lock().unwrap();
                    for line in lines.iter() {
                        ui.label(egui::RichText::new(line).monospace());
                    }
                });
        });
    }
}
