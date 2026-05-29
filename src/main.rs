mod harness;
mod primes;

use std::sync::mpsc;
use std::thread::JoinHandle;

use eframe::egui;
use egui_plot::{Corner, HLine, Line, Plot, PlotPoint, Text, VLine};
use harness::{run_worker, spawn_worker};
use primes::all_implementations;

use crate::harness::DataPoint;

struct App {
    _handles: Vec<JoinHandle<()>>,
    channels: Vec<mpsc::Receiver<DataPoint>>,
    data: Vec<(String, Vec<DataPoint>)>,
}

impl App {
    fn new() -> Self {
        let sequential = std::env::var("SEQUENTIAL").is_ok_and(|v| v == "1");

        let finders = all_implementations();
        let mut channels = Vec::with_capacity(finders.len());
        let mut senders = Vec::with_capacity(finders.len());
        let mut data = Vec::with_capacity(finders.len());

        for finder in &finders {
            let (tx, rx) = mpsc::channel();
            channels.push(rx);
            senders.push(tx);
            data.push((format!("{finder:?}"), Vec::new()));
        }

        let core_ids = core_affinity::get_core_ids().unwrap();
        core_affinity::set_for_current(core_ids[0]);

        let handles = if sequential {
            vec![std::thread::spawn(move || {
                for (finder, tx) in finders.into_iter().zip(senders) {
                    run_worker(finder, tx);
                }
            })]
        } else {
            finders
                .into_iter()
                .zip(senders)
                .enumerate()
                .map(|(i, (finder, tx))| spawn_worker(finder, tx, core_ids[core_ids.len() - 1 - i]))
                .collect()
        };

        Self {
            _handles: handles,
            channels,
            data,
        }
    }
}

fn thousands_separator(n: impl std::fmt::Display) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push('_');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

#[allow(clippy::cast_precision_loss)]
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        for i in 0..self.channels.len() {
            while let Ok(dp) = self.channels[i].try_recv() {
                self.data[i].1.push(dp);
            }
        }

        // get the largest n from all datapoints to set the x-axis range
        let max_n = self
            .data
            .iter()
            .flat_map(|(_, points)| points.iter().map(|p| p.n))
            .fold(0, usize::max);

        Plot::new("timing")
            .x_axis_label("n")
            .y_axis_label("seconds")
            .legend(egui_plot::Legend::default().position(Corner::RightBottom))
            .include_x(max_n as f64 * 1.1)
            .include_y(1.2)
            .show(ui, |plot_ui| {
                plot_ui.hline(
                    HLine::new("1 second", 1.0)
                        .style(egui_plot::LineStyle::Solid)
                        .color(egui::Color32::RED),
                );

                // Mirror egui_plot's default color cycle so annotations match lines
                let palette: &[egui::Color32] = &[
                    egui::Color32::from_rgb(31, 119, 180),
                    egui::Color32::from_rgb(255, 127, 14),
                    egui::Color32::from_rgb(44, 160, 44),
                    egui::Color32::from_rgb(214, 39, 40),
                    egui::Color32::from_rgb(148, 103, 189),
                    egui::Color32::from_rgb(140, 86, 75),
                    egui::Color32::from_rgb(227, 119, 194),
                    egui::Color32::from_rgb(127, 127, 127),
                ];

                for (i, (name, points)) in self.data.iter().enumerate() {
                    if !points.is_empty() {
                        let color = palette[i % palette.len()];
                        let mut xy = points
                            .iter()
                            .map(|dp| [dp.n as f64, dp.elapsed_secs])
                            .collect::<Vec<_>>();
                        xy.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
                        plot_ui.line(Line::new(name, xy).color(color));

                        let last = points.last().unwrap();
                        let (x, y) = (last.n as f64, last.elapsed_secs);
                        plot_ui.vline(
                            VLine::new(name, x)
                                .style(egui_plot::LineStyle::Dashed { length: 6.0 })
                                .color(color),
                        );
                        plot_ui.text(
                            Text::new(
                                name,
                                PlotPoint::new(x, y),
                                format!(
                                    " n={}\n v={}",
                                    thousands_separator(last.n),
                                    thousands_separator(last.v)
                                ),
                            )
                            .anchor(egui::Align2::LEFT_BOTTOM)
                            .color(color),
                        );
                    }
                }
            });

        ui.ctx().request_repaint();
    }
}

fn main() {
    eframe::run_native(
        "Prime Benchmark",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
    .unwrap();
}
