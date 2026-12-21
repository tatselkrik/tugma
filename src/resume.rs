use super::{samples::PEOPLE, *};

// This miniature and the adjacent fields are both hand-authored sample content.
fn document(p: &Painter, r: Rect) {
    let k = (r.width() / 400.).min(1.);
    let x = r.center().x - 200. * k;
    let y = r.top();
    let plum = c(0x352454);
    let orange = c(0xff744e);
    let sand = c(0xffedcf);
    let lilac = c(0xc3acf7);
    let left = |a: f32| x + a * k;
    let sheet = area(x, y, 400. * k, 463.);
    fill(
        p,
        sheet.expand(1.).translate(vec2(0., 3.)),
        2,
        Color32::from_black_alpha(14),
    );
    fill(p, sheet, 0, c(0xfffcf6));
    fill(p, area(x, y, 400. * k, 113.), 0, plum);
    let art = &p.with_clip_rect(area(left(239.), y, 161. * k, 113.));
    dot(art, left(384.), y + 22., 78. * k, orange);
    dot(art, left(303.), y + 100., 59. * k, lilac);
    dot(art, left(303.), y + 100., 29. * k, plum);
    for i in 0..14 {
        let a = i as f32 * std::f32::consts::PI / 7.;
        let offset = Vec2::angled(a);
        art.line_segment(
            [
                pos2(left(348.), y + 62.) + offset * 7. * k,
                pos2(left(348.), y + 62.) + offset * 31. * k,
            ],
            Stroke::new(3. * k, sand),
        );
    }
    strong(p, left(22.), y + 42., "Mika Reyes", 32. * k, PAPER);
    strong(p, left(24.), y + 81., "GRAPHIC DESIGNER", 13. * k, sand);
    fill(p, area(x, y + 113., 133. * k, 350.), 0, sand);
    let size = 12.5 * k;
    for (at, title, values) in [
        (141., "LOCATION", &["Bacolod City"][..]),
        (
            210.,
            "SKILLS",
            &["Brand identity", "Packaging", "Illustration"][..],
        ),
        (317., "TOOLS", &["Illustrator", "Figma"][..]),
        (401., "LANGUAGES", &["English, Filipino"][..]),
    ] {
        strong(p, left(17.), y + at, title, 11.5 * k, plum);
        for (i, value) in values.iter().enumerate() {
            label(
                p,
                left(17.),
                y + at + 23. + i as f32 * 20.,
                value,
                size,
                plum,
            );
        }
    }
    for (at, name) in [(141., "EXPERIENCE"), (357., "EDUCATION")] {
        fill(p, area(left(152.), y + at - 6., 4., 14.), 1, orange);
        strong(p, left(164.), y + at, name, 12. * k, plum);
    }
    for (at, title, place, period) in [
        (
            175.,
            "Graphic Designer",
            "Luntian Design Co.",
            "2023 – Present",
        ),
        (260., "Junior Designer", "Papel Studio", "2021 – 2023"),
        (390., "BA Multimedia Arts", "West Bay College", "2021"),
    ] {
        strong(p, left(152.), y + at, title, 15. * k, plum);
        label(p, left(152.), y + at + 21., place, size, plum);
        label(p, left(152.), y + at + 41., period, size, DIM);
    }
}
pub fn show(p: &Painter, r: Rect) {
    let x = r.left();
    let y = r.top();
    let w = (r.width() - 18.) * 0.5;
    let b = x + w + 18.;
    panel(p, area(x, y, w, 562.));
    panel(p, area(b, y, w, 562.));
    icon(p, Icon::File, x + 32., y + 30., 20., GREEN);
    strong(p, x + 53., y + 29., "Original résumé", 17., INK);
    right(p, x + w - 22., y + 30., "1 of 1", 13., DIM);
    fill(p, area(x + 1., y + 59., w - 2., 484.), 0, c(0xf1f4f3));
    fill(p, area(x + 1., y + 522., w - 2., 39.), 13, c(0xf1f4f3));
    document(p, area(x + 16., y + 77., w - 32., 463.));
    icon(p, Icon::Scan, b + 32., y + 30., 20., GREEN);
    strong(p, b + 53., y + 29., "Applicant profile", 17., INK);
    pill(p, b + w - 105., y + 30., "Sample", PURPLE);
    rule(p, b, y + 59., w);
    let a = &PEOPLE[0];
    dot(p, b + 48., y + 109., 25., a.color.1);
    mid(p, b + 48., y + 109., a.initials, 17., a.color.0);
    strong(p, b + 89., y + 95., a.name, 22., INK);
    label(p, b + 89., y + 123., "Graphic Designer", 15., DIM);
    for (i, (name, value, info)) in [
        ("Location", "Bacolod City", ""),
        (
            "Current role",
            "Graphic Designer",
            "Luntian Design Co.   ·   2023 – Present",
        ),
        (
            "Previous role",
            "Junior Designer",
            "Papel Studio   ·   2021 – 2023",
        ),
        (
            "Education",
            "BA Multimedia Arts",
            "West Bay College   ·   2021",
        ),
        ("Skills", "Brand identity, packaging, illustration", ""),
    ]
    .iter()
    .enumerate()
    {
        let cy = y + [174., 244., 332., 420., 508.][i];
        rule(p, b + 24., cy - 22., w - 48.);
        label(p, b + 24., cy, name, 13., DIM);
        strong(p, b + 24., cy + 24., value, 15., INK);
        if !info.is_empty() {
            label(p, b + 24., cy + 46., info, 13.5, BODY);
        }
        if i == 1 {
            pill(p, b + w - 146., cy, "Confirm dates", GOLD);
        } else {
            icon(p, Icon::Check, b + w - 33., cy + 12., 17., GREEN);
        }
    }
    fill(p, area(x, y + 578., r.width(), 56.), 11, c(0xe1f2ec));
    icon(p, Icon::Monitor, x + 25., y + 606., 19., GREEN);
    strong(p, x + 45., y + 605., "Offline preview", 14., GREEN);
    label(
        p,
        x + 160.,
        y + 605.,
        "This example is prefilled. File import and parsing are disabled.",
        14.,
        BODY,
    );
}
