use eframe::egui;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

#[derive(Clone)]
pub struct Console {
    pub lines: Arc<Mutex<Vec<String>>>,
    commands: UnboundedSender<String>,
    ctx: egui::Context,
}

impl Console {
    pub fn new(ctx: egui::Context) -> (Self, UnboundedReceiver<String>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let console = Self {
            lines: Arc::new(Mutex::new(vec![String::new()])),
            commands: tx,
            ctx,
        };
        (console, rx)
    }

    /// Append text to the log. Callable from any thread or task.
    pub fn print(&self, text: &str) {
        {
            let mut lines = self.lines.lock().unwrap();
            for ch in text.chars() {
                match ch {
                    '\n' => lines.push(String::new()),
                    '\r' => {}
                    c => lines.last_mut().unwrap().push(c),
                }
            }
            const MAX_LINES: usize = 10_000;
            if lines.len() > MAX_LINES {
                let excess = lines.len() - MAX_LINES;
                lines.drain(..excess);
            }
        } // lock released before waking the UI
        self.ctx.request_repaint();
    }

    /// Submit a command from the UI.
    pub fn send(&self, line: String) {
        let _ = self.commands.send(line);
    }
}
