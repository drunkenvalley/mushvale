use crate::Config;
use crate::Console;
use crate::keyring;
use crate::profile;
use eframe::App;
use eframe::egui::{self, Align, CentralPanel, Layout, Panel, ScrollArea, TextEdit};
use tokio::sync::oneshot;

pub struct AppWindow {
    pub console: Console,
    pub config: Config,
    pub input: String,
    pub login_tx: Option<oneshot::Sender<(String, String)>>,
    pub pass: String,
    pub pass_is_saved: bool,
    pub remember: bool,
    pub user: String,
}

impl App for AppWindow {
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

        if self.login_tx.is_some() {
            let mut submit = false;

            egui::Modal::new(egui::Id::unique("login")).show(ui, |ui| {
                ui.set_width(260.0);
                ui.heading("Log in");
                ui.add_space(8.0);

                egui::Grid::new("login_grid").num_columns(2).show(ui, |ui| {
                    ui.label("User:");
                    ui.add(egui::TextEdit::singleline(&mut self.user));
                    ui.end_row();

                    ui.label("Password:");
                    let hint = if self.pass_is_saved { "(saved)" } else { "" };
                    let pass = ui.add(
                        egui::TextEdit::singleline(&mut self.pass)
                            .password(true)
                            .hint_text(hint),
                    );
                    ui.end_row();

                    // Enter in the password field submits
                    if pass.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        submit = true;
                    }
                });
                ui.checkbox(&mut self.remember, "Remember me");

                ui.add_space(8.0);
                if ui.button("Connect").clicked() {
                    submit = true;
                }
            });

            if submit && !self.user.is_empty() {
                self.submit_login();
            }
        }
    }
}

impl AppWindow {
    fn submit_login(&mut self) {
        let acct = keyring::account(&self.user, &self.config.host, self.config.port);

        // Typed password wins; otherwise use the saved one
        let pass = if self.pass.is_empty() && self.pass_is_saved {
            keyring::load_password(&acct)
                .ok()
                .flatten()
                .unwrap_or_default()
        } else {
            std::mem::take(&mut self.pass)
        };

        if self.remember {
            if let Err(e) = keyring::save_password(&acct, &pass) {
                self.console
                    .print(&format!("[Couldn't save password: {e}]\n"));
            }
        } else {
            let _ = keyring::delete_password(&acct);
        }
        profile::store_profile(&profile::SavedProfile {
            user: self.user.clone(),
            remember: self.remember,
        });

        if let Some(tx) = self.login_tx.take() {
            let _ = tx.send((self.user.clone(), pass));
        }
    }
}
