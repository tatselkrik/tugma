use super::{samples::*, shell::link, *};

fn sparkline(p: &Painter, r: Rect, data: &[f32], t: Tone) {
    let mut points = vec![];
    let mut mesh = Mesh::default();
    for i in 0..=(data.len() - 1) * 8 {
        let u = i as f32 / 8.;
        let j = u.floor() as usize;
        let f = u.fract();
        let z = data[j] + (data[(j + 1).min(data.len() - 1)] - data[j]) * f * f * (3. - 2. * f);
        let point = pos2(
            r.left() + r.width() * u / (data.len() - 1) as f32,
            r.bottom() - z * r.height() / 10.,
        );
        points.push(point);
        mesh.colored_vertex(point, t.2.gamma_multiply(0.26));
        mesh.colored_vertex(pos2(point.x, r.bottom()), t.2.gamma_multiply(0.01));
        let a = i as u32 * 2;
        if i > 0 {
            mesh.add_triangle(a - 2, a - 1, a);
            mesh.add_triangle(a, a - 1, a + 1);
        }
    }
    p.add(Shape::mesh(mesh));
    p.add(Shape::line(points, Stroke::new(2.2, t.2)));
}
fn metrics(p: &Painter, r: Rect) {
    let w = (r.width() - 45.) / 4.;
    let total = JOBS.iter().map(|j| j.3).sum::<usize>();
    for (i, (title, value, icon, tone, data)) in [
        (
            "Open roles",
            JOBS.len(),
            Icon::Bag,
            TEAL,
            [2., 2., 5., 4., 4., 7., 7., 9.],
        ),
        (
            "Applicants",
            total,
            Icon::People,
            BLUE,
            [2., 4., 3., 6., 4., 8., 6., 10.],
        ),
        (
            "Interviews",
            STAGES[2].1,
            Icon::Calendar,
            PURPLE,
            [1., 5., 3., 4., 8., 5., 7., 9.],
        ),
        (
            "Offers",
            STAGES[3].1,
            Icon::Mail,
            GOLD,
            [2., 2., 5., 3., 3., 7., 6., 9.],
        ),
    ]
    .iter()
    .enumerate()
    {
        let x = r.left() + i as f32 * (w + 15.);
        let y = r.top();
        panel(p, area(x, y, w, 112.));
        tile(p, x + 33., y + 33., *icon, *tone);
        strong(p, x + 60., y + 32., title, 14.5, BODY);
        strong(p, x + 18., y + 78., &value.to_string(), 33., INK);
        let sw = (w * 0.48).min(126.);
        sparkline(p, area(x + w - sw - 18., y + 60., sw, 34.), data, *tone);
    }
}

// Each strip joins adjacent stage heights with a smooth transition.
fn funnel(p: &Painter, r: Rect) {
    let w = r.width() / 5.;
    let height = |i: usize| 7. + 34. * STAGES[i].1 as f32 / STAGES[0].1 as f32;
    for (i, (title, n, t)) in STAGES.iter().enumerate() {
        let x = r.left() + w * i as f32;
        let cy = r.bottom() - 44.;
        let mut mesh = Mesh::default();
        for j in 0..=48 {
            let u = j as f32 / 48.;
            let f = (u - 0.5) * std::f32::consts::PI;
            let next = if u < 0.5 {
                i.saturating_sub(1)
            } else {
                (i + 1).min(4)
            };
            let h = height(i) + (height(next) - height(i)) * (1. - f.cos()) * 0.5;
            let a = x + 1.5 + u * (w - 3.);
            mesh.colored_vertex(pos2(a, cy - h), t.2);
            mesh.colored_vertex(pos2(a, cy + h), t.2.gamma_multiply(0.55));
            let b = j * 2;
            if j > 0 {
                mesh.add_triangle(b - 2, b - 1, b);
                mesh.add_triangle(b, b - 1, b + 1);
            }
        }
        p.add(Shape::mesh(mesh));
        let center = x + w / 2.;
        mid(p, center, r.top() + 12., title, 13., DIM);
        mid(p, center, r.top() + 40., &n.to_string(), 23., INK);
        if i != 4 {
            line(
                p,
                pos2(x + w, r.top() + 6.),
                pos2(x + w, r.top() + 52.),
                EDGE,
            );
        }
    }
}

pub fn table(p: &Painter, r: Rect, rows: usize) {
    let width = r.width();
    let cols = [22., width * 0.295, width * 0.54, width * 0.73, width - 92.];
    fill(
        p,
        area(r.left() + 1., r.top(), width - 2., 34.),
        0,
        c(0xf6f9f8),
    );
    for (i, title) in ["Applicant", "Position", "Stage", "Source", "Applied"]
        .iter()
        .enumerate()
    {
        strong(p, r.left() + cols[i], r.top() + 16., title, 13., DIM);
    }
    let h = (r.height() - 38.) / rows as f32;
    for (i, a) in PEOPLE.iter().take(rows).enumerate() {
        let y = r.top() + 34. + h * (i as f32 + 0.5);
        let x = |j: usize| r.left() + cols[j];
        avatar(p, x(0) + 17., y, a.initials, a.color);
        strong(p, x(0) + 46., y, a.name, 14.5, INK);
        label(p, x(1), y, JOBS[a.job].0, 14., BODY);
        pill(p, x(2), y, STAGES[a.stage].0, STAGES[a.stage].2);
        label(p, x(3), y, a.source, 14., BODY);
        label(p, x(4), y, a.applied, 14., DIM);
        if i + 1 < rows {
            rule(p, x(0), y + h / 2., width - 44.)
        }
    }
}
impl TugmaPh {
    fn section(&mut self, ui: &Ui, r: Rect, title: &str, target: Page) {
        let p = ui.painter();
        panel(p, r);
        strong(p, r.left() + 21., r.top() + 27., title, 17.5, INK);
        let b = area(r.right() - 95., r.top() + 12., 80., 30.);
        let resp = link(ui, b, ("view", target), target.title());
        if resp.hovered() {
            fill(p, b, 6, TEAL.1)
        }
        if resp.clicked() {
            self.page = target;
        }
        right(p, r.right() - 41., b.center().y, "View all", 13., GREEN);
        icon(
            p,
            Icon::Arrow,
            r.right() - 26.,
            b.center().y + 1.,
            15.,
            GREEN,
        );
    }
    pub fn dashboard(&mut self, ui: &Ui, r: Rect) {
        let p = ui.painter();
        let x = r.left();
        let y = r.top();
        let w = r.width();
        metrics(p, r);
        let gap = 17.;
        let split = (w * 0.35).max(285.);
        let left = area(x, y + 129., w - gap - split, 224.);
        let side = area(r.right() - split, left.top(), split, left.height());
        self.section(ui, left, "Hiring pipeline", Pipeline);
        funnel(p, area(x + 18., left.top() + 55., left.width() - 36., 150.));
        self.section(ui, side, "Today’s interviews", Interviews);
        for (i, (time, index, _)) in MEETINGS.iter().enumerate() {
            let cy = side.top() + 76. + 55. * i as f32;
            let a = &PEOPLE[*index];
            let start = side.left() + 21.;
            strong(p, start, cy, time, 13., BODY);
            fill(p, area(start + 70., cy - 16., 3., 32.), 2, a.color.2);
            strong(p, start + 87., cy - 10., a.name, 14.5, INK);
            label(p, start + 87., cy + 10., JOBS[a.job].0, 13., DIM);
            if split > 315. {
                avatar(p, side.right() - 39., cy, a.initials, a.color);
            }
        }
        let recent = area(x, y + 370., w, 278.);
        self.section(ui, recent, "Recent applicants", Applicants);
        table(p, area(x, recent.top() + 54., w, 224.), 4);
    }
}
