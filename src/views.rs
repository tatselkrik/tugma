use super::{samples::*, *};
pub fn applicants(p: &Painter, r: Rect) {
    panel(p, area(r.left(), r.top(), r.width(), 662.));
    strong(
        p,
        r.left() + 22.,
        r.top() + 31.,
        "Applicant directory",
        18.,
        INK,
    );
    icon(p, Icon::People, r.right() - 32., r.top() + 32., 20., DIM);
    overview::table(
        p,
        area(r.left(), r.top() + 62., r.width(), 600.),
        PEOPLE.len(),
    );
}
pub fn jobs(p: &Painter, r: Rect) {
    let w = (r.width() - 18.) / 2.;
    for (i, &(name, city, mode, n, t)) in JOBS.iter().enumerate() {
        let x = r.left() + (i % 2) as f32 * (w + 18.);
        let y = r.top() + (i / 2) as f32 * 222.;
        panel(p, area(x, y, w, 204.));
        tile(p, x + 39., y + 39., Icon::Bag, t);
        pill(p, x + w - 91., y + 39., "Open", TEAL);
        strong(p, x + 22., y + 86., name, 21., INK);
        icon(p, Icon::Pin, x + 30., y + 120., 16., DIM);
        label(
            p,
            x + 46.,
            y + 120.,
            &format!("{city}   ·   {mode}   ·   Full-time"),
            14.,
            DIM,
        );
        rule(p, x + 22., y + 146., w - 44.);
        icon(p, Icon::People, x + 31., y + 174., 18., GREEN);
        strong(p, x + 49., y + 174., &format!("{n} applicants"), 14., GREEN);
        right(
            p,
            x + w - 22.,
            y + 174.,
            &format!("JOB-0{}", i + 1),
            12.,
            DIM,
        );
    }
}
pub fn pipeline(p: &Painter, r: Rect) {
    let w = (r.width() - 48.) / 5.;
    for (i, &(name, _, t)) in STAGES.iter().enumerate() {
        let x = r.left() + (w + 12.) * i as f32;
        let y = r.top();
        fill(p, area(x, y, w, 42.), 9, t.1);
        dot(p, x + 18., y + 21., 4., t.2);
        strong(p, x + 30., y + 20., name, 15., t.0);
        for (j, a) in PEOPLE.iter().filter(|a| a.stage == i).enumerate() {
            let cy = y + 55. + j as f32 * 161.;
            panel(p, area(x, cy, w, 148.));
            avatar(p, x + 33., cy + 33., a.initials, a.color);
            strong(p, x + 16., cy + 72., a.name, 15., INK);
            label(p, x + 16., cy + 95., JOBS[a.job].0, 13.5, DIM);
            icon(p, Icon::Clock, x + 24., cy + 124., 15., DIM);
            label(p, x + 39., cy + 124., a.applied, 13., DIM);
        }
    }
}
pub fn interviews(p: &Painter, r: Rect) {
    let x = r.left();
    let w = r.width();
    for (j, (date, events)) in [
        ("Monday, 21 December", &MEETINGS[..]),
        ("Tuesday, 22 December", &MEETINGS[1..]),
        ("Wednesday, 23 December", &MEETINGS[..1]),
    ]
    .into_iter()
    .enumerate()
    {
        let y = r.top() + [0., 238., 420.][j];
        panel(p, area(x, y, w, 58. + events.len() as f32 * 55.));
        icon(p, Icon::Calendar, x + 31., y + 26., 20., GREEN);
        strong(p, x + 54., y + 25., date, 16., INK);
        rule(p, x + 22., y + 49., w - 44.);
        for (i, &(time, index, mode)) in events.iter().enumerate() {
            let cy = y + 77. + i as f32 * 55.;
            let a = &PEOPLE[index];
            strong(p, x + 23., cy, time, 14., BODY);
            avatar(p, x + 135., cy, a.initials, a.color);
            strong(p, x + 165., cy, a.name, 15., INK);
            label(p, x + w * 0.46, cy, JOBS[a.job].0, 14., BODY);
            label(
                p,
                x + w * 0.68,
                cy,
                ["Initial", "Follow-up", "Final"][j],
                14.,
                DIM,
            );
            pill(
                p,
                r.right() - 123.,
                cy,
                mode,
                if mode == "In person" { PURPLE } else { BLUE },
            );
        }
    }
}
pub fn settings(p: &Painter, r: Rect) {
    let x = r.left();
    let y = r.top();
    let w = r.width();
    for (j, heading) in ["Résumé processing", "Workspace"].iter().enumerate() {
        let top = y + j as f32 * 257.;
        panel(p, area(x, top, w, 236.));
        strong(p, x + 24., top + 30., heading, 18., INK);
        for (i, (glyph, name, text, value)) in [
            [
                (
                    Icon::Monitor,
                    "Offline parsing",
                    "Designed to run on this device. Parsing is still in development.",
                    "Planned",
                ),
                (
                    Icon::Cloud,
                    "Cloud assistance",
                    "Optional in a future version. No documents are sent.",
                    "Off",
                ),
            ],
            [
                (Icon::Pin, "Location", "Bacolod City, Philippines", "Sample"),
                (
                    Icon::Clock,
                    "Time zone",
                    "Philippine Standard Time",
                    "UTC+8",
                ),
            ],
        ][j]
            .iter()
            .enumerate()
        {
            let cy = top + 101. + i as f32 * 88.;
            rule(p, x + 24., cy - 44., w - 48.);
            tile(
                p,
                x + 43.,
                cy,
                *glyph,
                if *value == "Off" { BLUE } else { TEAL },
            );
            strong(p, x + 78., cy - 11., name, 15.5, INK);
            label(p, x + 78., cy + 12., text, 14., DIM);
            if *value == "Off" {
                right(p, r.right() - 78., cy, value, 14., DIM);
                fill(
                    p,
                    area(r.right() - 65., cy - 11., 40., 22.),
                    11,
                    c(0xb6c5c2),
                );
                dot(p, r.right() - 54., cy, 8., PAPER);
            } else {
                right(p, r.right() - 25., cy, value, 14., GREEN);
            }
        }
    }
    label(
        p,
        x,
        y + 529.,
        "Tugma ATS   ·   v0.1.0   ·   Interface preview",
        13.,
        DIM,
    );
}
