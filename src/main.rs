#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod console;
mod network_task;
mod telnet;
mod ui;

use crate::console::Console;
use crate::network_task::network_task;
use crate::ui::MainWindow;
use eframe::egui::ViewportBuilder;
use eframe::{NativeOptions, run_native};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting Mushvale");
    let _ = dotenvy::dotenv();

    run_native(
        "Mushvale",
        NativeOptions {
            viewport: ViewportBuilder::default().with_inner_size([800.0, 600.0]),
            ..Default::default()
        },
        Box::new(|_cc| {
            let (console, commands) = Console::new(_cc.egui_ctx.clone());
            tokio::spawn(network_task(console.clone(), commands));
            Ok(Box::new(MainWindow {
                console,
                input: String::new(),
            }))
        }),
    )?;

    Ok(())
}
