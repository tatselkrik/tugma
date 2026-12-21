#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod overview;
mod resume;
mod samples;
mod shell;
mod style;
#[cfg(test)]
mod ui_tests;
mod views;
use eframe::egui::*;
use style::*;

// Keep the original Windows application identity across display name changes.
const ID: &str = "io.github.tatselkrik.tugma";
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Page {
    #[default]
    Overview,
    Jobs,
    Applicants,
    Pipeline,
    Interviews,
    Parser,
    Settings,
}
use Page::*;
const PAGES: [Page; 7] = [
    Overview, Jobs, Applicants, Pipeline, Interviews, Parser, Settings,
];

impl Page {
    fn title(self) -> &'static str {
        match self {
            Overview => "Overview",
            Jobs => "Job openings",
            Applicants => "Applicants",
            Pipeline => "Pipeline",
            Interviews => "Interviews",
            Parser => "Résumé parser",
            Settings => "Settings",
        }
    }
    fn glyph(self) -> Icon {
        match self {
            Overview => Icon::Grid,
            Jobs => Icon::Bag,
            Applicants => Icon::People,
            Pipeline => Icon::Flow,
            Interviews => Icon::Calendar,
            Parser => Icon::Scan,
            Settings => Icon::Sliders,
        }
    }
}

#[derive(Default)]
struct TugmaPh {
    page: Page,
    collapsed: bool,
}

fn main() -> eframe::Result {
    let app = TugmaPh::default();
    let size = vec2(1280., 840.);
    #[cfg(feature = "preview")]
    let (app, size) = {
        let mut app = app;
        if let Ok(page) = std::env::var("TUGMAPH_VIEW") {
            app.page = PAGES
                .into_iter()
                .find(|p| p.title() == page)
                .unwrap_or_default();
        }
        (
            app,
            if std::env::var_os("TUGMAPH_COMPACT").is_some() {
                vec2(860., 600.)
            } else {
                size
            },
        )
    };
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("TugmaPH  •  Applicant Tracking System")
            .with_app_id(ID)
            .with_icon(shell::app_icon())
            .with_drag_and_drop(false)
            .with_inner_size(size)
            .with_min_inner_size([820., 540.]),
        centered: true,
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        ID,
        options,
        Box::new(move |cc| {
            fonts(&cc.egui_ctx);
            cc.egui_ctx.set_theme(Theme::Light);
            Ok(Box::new(app))
        }),
    )
}

impl eframe::App for TugmaPh {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui)
    }
}

impl TugmaPh {
    fn draw(&mut self, ui: &mut Ui) {
        let bounds = ui.max_rect();
        let compact = bounds.width() < 1040.;
        let side = if compact || self.collapsed { 72. } else { 216. };
        let available = bounds.width() - side;
        let pad = if available < 900. { 18. } else { 30. };
        let x = bounds.left() + side;
        let y = bounds.top();
        fill(ui.painter(), bounds, 0, BG);
        self.sidebar(ui, area(bounds.left(), y, side, bounds.height()));
        self.topbar(ui, area(x, y, available, 62.), compact);

        let body = area(x, y + 62., available, bounds.height() - 62.);
        let mut content = ui.new_child(
            UiBuilder::new()
                .max_rect(body)
                .layout(Layout::top_down(Align::Min)),
        );
        content.set_clip_rect(body);
        let current = self.page;
        ScrollArea::both()
            .id_salt(current)
            .auto_shrink([false, false])
            .show(&mut content, |ui| {
                let w = (available - 2. * pad).max(if current == Pipeline { 890. } else { 700. });
                let h = match current {
                    Overview => 770.,
                    Parser => 760.,
                    Applicants => 797.,
                    Pipeline => 745.,
                    _ => 680.,
                };
                let (canvas, _) = ui.allocate_exact_size(vec2(w + 2. * pad, h), Sense::hover());
                let r = area(canvas.left() + pad, canvas.top(), w, h);
                self.heading(ui, r);
                let r = area(r.left(), r.top() + 104., r.width(), r.height() - 104.);
                match current {
                    Overview => self.dashboard(ui, r),
                    Jobs => views::jobs(ui.painter(), r),
                    Applicants => views::applicants(ui.painter(), r),
                    Pipeline => views::pipeline(ui.painter(), r),
                    Interviews => views::interviews(ui.painter(), r),
                    Parser => resume::show(ui.painter(), r),
                    Settings => views::settings(ui.painter(), r),
                }
            });
    }
}
