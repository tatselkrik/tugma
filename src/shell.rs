use super::*;

// Three pieces of the mark share the same geometry in the sidebar and window icon.
const MARK: [([(f32, f32); 3], Color32); 3] = [
    ([(0., 4.), (16., 4.), (16., 20.)], MINT),
    ([(19., 4.), (35., 4.), (19., 20.)], LIME),
    ([(10., 18.), (25., 18.), (17.5, 33.)], c(0x52dbab)),
];
pub fn app_icon() -> IconData {
    let mut rgba = Vec::new();
    for y in 0..64 {
        for x in 0..64 {
            let u = (x as f32 - 7.) / 1.42;
            let v = (y as f32 - 6.) / 1.42;
            let mut color = PINE;
            for (tri, tint) in MARK {
                if (0..3).all(|i| {
                    let (a, b) = tri[i];
                    let (d, e) = tri[(i + 1) % 3];
                    (d - a) * (v - b) >= (e - b) * (u - a)
                }) {
                    color = tint
                }
            }
            rgba.extend(color.to_array());
        }
    }
    IconData {
        rgba,
        width: 64,
        height: 64,
    }
}

fn landscape(p: &Painter, r: Rect) {
    let p = &p.with_clip_rect(r);
    let w = r.width();
    let x = r.left();
    let y = r.bottom();
    dot(p, x + w * 0.69, y - 71., 26., c(0xffdb88));
    for (dx, dy) in [(54., 79.), (67., 87.), (92., 74.)] {
        p.add(Shape::line(
            vec![
                pos2(x + dx - 5., y - dy - 2.),
                pos2(x + dx, y - dy),
                pos2(x + dx + 5., y - dy - 3.),
            ],
            Stroke::new(1.3, MINT),
        ));
    }
    for (height, offset, slope, col) in [
        (52., 0.2, 0.4, 0x276555),
        (32., 2.8, -0.1, 0x33846a),
        (16., 0.6, 0.1, 0x55ad81),
        (0., 3.4, -0.2, 0x226853),
    ] {
        let mut mesh = Mesh::default();
        let mut ridge = Vec::new();
        for i in 0..=80 {
            let u = i as f32 / 80.;
            let top = pos2(
                x + w * u,
                y - height - 24. * (u * 3.7 + offset).sin() - slope * w * (u - 0.5),
            );
            ridge.push(top);
            mesh.colored_vertex(top, c(col));
            mesh.colored_vertex(pos2(top.x, y + 50.), c(col));
            let a = i * 2;
            if i > 0 {
                mesh.add_triangle(a - 2, a - 1, a);
                mesh.add_triangle(a, a - 1, a + 1);
            }
        }
        p.add(Shape::mesh(mesh));
        if height < 32. {
            for j in 1..6 {
                let path = ridge
                    .iter()
                    .map(|pt| *pt + vec2(0., j as f32 * 5.))
                    .collect();
                p.add(Shape::line(
                    path,
                    Stroke::new(1., Color32::from_white_alpha(64)),
                ));
            }
        }
    }
}
pub fn link(ui: &Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, name: &str) -> Response {
    let response = ui
        .interact(r, ui.make_persistent_id(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    if response.has_focus() {
        ui.painter()
            .rect_stroke(r.expand(1.), 9, Stroke::new(2., TEAL.2), StrokeKind::Inside);
    }
    response
}
pub fn inactive(ui: &Ui, r: Rect, text: &str) {
    ui.interact(r, ui.make_persistent_id(text), Sense::hover())
        .on_hover_cursor(CursorIcon::NotAllowed)
        .on_hover_text("UI preview only. This action is disabled.");
}
impl TugmaPh {
    pub fn sidebar(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let wide = r.width() > 100.;
        let x = r.left();
        let y = r.top();
        fill(p, r, 0, PINE);
        for (tri, col) in MARK {
            let points = tri
                .iter()
                .map(|(u, v)| pos2(x + if wide { 23. } else { 18. } + u, y + 22. + v))
                .collect();
            p.add(Shape::convex_polygon(points, col, Stroke::NONE));
        }
        if wide {
            let word = p.text(
                pos2(x + 66., y + 38.),
                Align2::LEFT_CENTER,
                "Tugma",
                font(27., "bold"),
                PAPER,
            );
            strong(p, word.right(), y + 38., "PH", 27., MINT);
            strong(p, x + 26., y + 100., "RECRUITMENT", 11., c(0x95b9ae));
            strong(p, x + 26., y + 382., "WORKSPACE", 11., c(0x95b9ae));
        }
        for (i, page) in PAGES.iter().enumerate() {
            let cy = y + 138. + 46. * i as f32 + if i >= 5 { 52. } else { 0. };
            let row = area(x + 13., cy - 20., r.width() - 26., 40.);
            let resp = link(ui, row, page, page.title());
            if resp.clicked() {
                self.page = *page;
            }
            let selected = self.page == *page;
            if selected || resp.hovered() {
                fill(p, row, 9, if selected { MINT } else { c(0x214e46) });
            }
            let fg = if selected { PINE } else { c(0xd5e8e2) };
            icon(p, page.glyph(), x + 36., cy, 20., fg);
            if wide {
                strong(p, x + 58., cy - 0.5, page.title(), 15., fg);
            } else {
                resp.on_hover_text(page.title());
            }
        }
        if r.height() > 655. && wide {
            if r.height() > 743. {
                strong(
                    p,
                    x + 22.,
                    r.bottom() - 232.,
                    "Your qualifications matter.",
                    13.5,
                    PAPER,
                );
                label(
                    p,
                    x + 22.,
                    r.bottom() - 210.,
                    "Your résumé design is yours.",
                    13.5,
                    MINT,
                );
            }
            landscape(p, area(x, r.bottom() - 188., r.width(), 111.));
        }
        if r.height() < 575. {
            return;
        }
        let cy = r.bottom() - 38.;
        line(p, pos2(x, cy - 39.), pos2(r.right(), cy - 39.), c(0x365e56));
        dot(p, x + 36., cy, 18., c(0x30665b));
        mid(p, x + 36., cy, "AS", 13., MINT);
        if wide {
            strong(p, x + 66., cy - 10., "Amihan Studio", 14., PAPER);
            label(p, x + 66., cy + 11., "Bacolod City, PH", 12.5, c(0xb4cec6));
        }
    }
    pub fn topbar(&mut self, ui: &Ui, r: Rect, compact: bool) {
        let p = ui.painter();
        let x = r.left();
        let y = r.center().y;
        let end = r.right();
        fill(p, r, 0, PAPER);
        rule(p, x, r.bottom(), r.width());
        let action = area(x + 16., y - 17., 34., 34.);
        if !compact {
            let resp =
                link(ui, action, "sidebar", "Toggle sidebar").on_hover_text("Toggle sidebar");
            if resp.hovered() {
                fill(p, action, 7, BG)
            }
            if resp.clicked() {
                self.collapsed = !self.collapsed;
            }
        }
        icon(
            p,
            if compact {
                self.page.glyph()
            } else {
                Icon::Panel
            },
            x + 33.,
            y,
            20.,
            DIM,
        );
        line(p, pos2(x + 61., y - 10.), pos2(x + 61., y + 10.), EDGE);
        label(p, x + 80., y, "Workspace", 14., DIM);
        icon(p, Icon::Chevron, x + 166., y + 1., 13., DIM);
        strong(p, x + 185., y, self.page.title(), 14., INK);
        fill(p, area(end - 298., y - 13., 168., 26.), 7, BG);
        mid(
            p,
            end - 214.,
            y - 0.5,
            "UI preview  ·  Sample data",
            12.5,
            DIM,
        );
        line(
            p,
            pos2(end - 114., y - 10.),
            pos2(end - 114., y + 10.),
            EDGE,
        );
        icon(p, Icon::Monitor, end - 90., y, 17., GREEN);
        strong(p, end - 74., y, "Offline", 14., GREEN);
    }
    pub fn heading(&self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let (title, sub, glyph, action) = match self.page {
            Overview => (
                "Hiring overview",
                "Monday, 21 December 2026",
                Icon::Upload,
                "Import résumés",
            ),
            Jobs => (
                "Job openings",
                "4 open roles across 3 cities",
                Icon::Plus,
                "New opening",
            ),
            Applicants => (
                "Applicants",
                "A sample of 10 profiles across your open roles",
                Icon::Plus,
                "Add applicant",
            ),
            Pipeline => (
                "Hiring pipeline",
                "A closer look at 10 of the 48 applications",
                Icon::Plus,
                "Add applicant",
            ),
            Interviews => (
                "Interviews",
                "21–23 December 2026   ·   Philippine time (UTC+8)",
                Icon::Plus,
                "Schedule interview",
            ),
            Parser => (
                "Résumé parser",
                "Compare the original layout with a sample profile.",
                Icon::Upload,
                "Import résumé",
            ),
            Settings => (
                "Settings",
                "Workspace preferences for this computer",
                Icon::Sliders,
                "",
            ),
        };
        strong(p, r.left(), r.top() + 38., title, 29., INK);
        label(p, r.left(), r.top() + 73., sub, 15., DIM);
        if !action.is_empty() {
            let w = if self.page == Interviews { 194. } else { 166. };
            let b = area(r.right() - w, r.top() + 31., w, 42.);
            fill(p, b, 10, GREEN);
            let label_width = p
                .layout_no_wrap(action.to_owned(), font(14.5, "medium"), PAPER)
                .size()
                .x;
            let ax = b.center().x - label_width * 0.5;
            icon(p, glyph, ax - 6., b.center().y, 18., PAPER);
            strong(p, ax + 13., b.center().y - 1., action, 14.5, PAPER);
            inactive(ui, b, action);
        }
    }
}
