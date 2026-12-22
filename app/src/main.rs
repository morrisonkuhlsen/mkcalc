#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use nucleo::modo::{Modo, modos};

struct Calculadora {
    modos: Vec<Box<dyn Modo>>,
}

impl eframe::App for Calculadora {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Calculadora");
            if self.modos.is_empty() {
                ui.label("Nenhum modo implementado ainda. Comece pela fase 1.");
            }
            for modo in &self.modos {
                ui.label(modo.titulo());
            }
        });
    }
}

fn main() -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Calculadora",
        opcoes,
        Box::new(|_cc| Ok(Box::new(Calculadora { modos: modos() }))),
    )
}
