#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod console;
mod keyring;
mod network_task;
mod profile;
mod telnet;
mod ui;

use crate::config::Config;
use crate::console::Console;
use crate::network_task::network_task;
use crate::ui::AppWindow;
use eframe::egui::ViewportBuilder;
use eframe::{NativeOptions, run_native};
use tokio::sync::oneshot;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Mushvale");
    let _ = dotenvy::dotenv();
    let config = Config::from_env()?;

    let profile = profile::load_profile();
    let pass_is_saved = profile.remember
        && matches!(
            keyring::load_password(&keyring::account(&profile.user, &config.host, config.port)),
            Ok(Some(_))
        );

    run_native(
        "Mushvale",
        NativeOptions {
            viewport: ViewportBuilder::default().with_inner_size([800.0, 600.0]),
            ..Default::default()
        },
        Box::new(|_cc| {
            let (login_tx, login_rx) = oneshot::channel();
            let (console, commands) = Console::new(_cc.egui_ctx.clone());
            tokio::spawn(network_task(
                config.clone(),
                console.clone(),
                commands,
                login_rx,
            ));
            Ok(Box::new(AppWindow {
                console,
                config,
                input: String::new(),
                login_tx: Some(login_tx),
                pass: String::new(),
                pass_is_saved,
                remember: profile.remember,
                user: profile.user,
            }))
        }),
    )?;

    Ok(())
}
