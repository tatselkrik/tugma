use eframe::egui::*;

pub const fn c(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub const PAPER: Color32 = Color32::WHITE;
pub const BG: Color32 = c(0xf4f7f6);
pub const INK: Color32 = c(0x132e2b);
pub const BODY: Color32 = c(0x344c49);
pub const DIM: Color32 = c(0x607571);
pub const EDGE: Color32 = c(0xdfe7e4);
pub const PINE: Color32 = c(0x103b34);
pub const GREEN: Color32 = c(0x08735b);
pub const MINT: Color32 = c(0xb6f5cb);
pub const LIME: Color32 = c(0xd2f583);

#[derive(Clone, Copy)]
pub struct Tone(pub Color32, pub Color32, pub Color32);
pub const TEAL: Tone = Tone(c(0x096852), c(0xe1f6ef), c(0x17a285));
pub const BLUE: Tone = Tone(c(0x295fb4), c(0xe8f1ff), c(0x548fe6));
pub const PURPLE: Tone = Tone(c(0x7249b8), c(0xf1ebff), c(0x9772df));
pub const GOLD: Tone = Tone(c(0x965711), c(0xfff1d9), c(0xf2ab43));
pub const ROSE: Tone = Tone(c(0xae4855), c(0xffeaed), c(0xe57786));

pub fn fonts(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    let system =
        std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:/Windows".into()))
            .join("Fonts");
    let fallback = defs.families[&FontFamily::Proportional].clone();
    for (name, file) in [
        ("regular", "segoeui.ttf"),
        ("medium", "seguisb.ttf"),
        ("bold", "segoeuib.ttf"),
    ] {
        let mut family = fallback.clone();
        if let Ok(data) = std::fs::read(system.join(file)) {
            defs.font_data
                .insert(name.into(), FontData::from_owned(data).into());
            family.insert(0, name.into());
        }
        defs.families.insert(FontFamily::Name(name.into()), family);
    }
    ctx.set_fonts(defs);
}

pub fn area(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn fill(p: &Painter, r: Rect, round: u8, color: Color32) {
    p.rect_filled(r, round, color);
}
pub fn panel(p: &Painter, r: Rect) {
    fill(
        p,
        r.translate(vec2(0., 2.)),
        15,
        Color32::from_black_alpha(5),
    );
    p.rect(r, 14, PAPER, Stroke::new(1., EDGE), StrokeKind::Inside);
}
pub fn line(p: &Painter, a: Pos2, b: Pos2, color: Color32) {
    p.line_segment([a, b], Stroke::new(1., color));
}
pub fn rule(p: &Painter, x: f32, y: f32, w: f32) {
    line(p, pos2(x, y), pos2(x + w, y), EDGE);
}
pub fn dot(p: &Painter, x: f32, y: f32, r: f32, color: Color32) {
    p.circle_filled(pos2(x, y), r, color);
}
pub fn font(size: f32, weight: &'static str) -> FontId {
    FontId::new(size, FontFamily::Name(weight.into()))
}
pub fn label(p: &Painter, x: f32, y: f32, s: &str, size: f32, color: Color32) {
    p.text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        s,
        font(size, "regular"),
        color,
    );
}
pub fn strong(p: &Painter, x: f32, y: f32, s: &str, size: f32, color: Color32) {
    p.text(
        pos2(x, y),
        Align2::LEFT_CENTER,
        s,
        font(size, if size >= 22. { "bold" } else { "medium" }),
        color,
    );
}
pub fn mid(p: &Painter, x: f32, y: f32, s: &str, size: f32, color: Color32) {
    p.text(
        pos2(x, y),
        Align2::CENTER_CENTER,
        s,
        font(size, "medium"),
        color,
    );
}
pub fn right(p: &Painter, x: f32, y: f32, s: &str, size: f32, color: Color32) {
    p.text(
        pos2(x, y),
        Align2::RIGHT_CENTER,
        s,
        font(size, "medium"),
        color,
    );
}
pub fn pill(p: &Painter, x: f32, y: f32, s: &str, t: Tone) {
    let w = p
        .layout_no_wrap(s.to_owned(), font(12.5, "medium"), t.0)
        .size()
        .x
        + 30.;
    fill(p, area(x, y - 12., w, 24.), 12, t.1);
    dot(p, x + 12., y, 3.2, t.2);
    strong(p, x + 20., y - 0.5, s, 12.5, t.0);
}
pub fn avatar(p: &Painter, x: f32, y: f32, s: &str, t: Tone) {
    dot(p, x, y, 17., t.1);
    mid(p, x, y - 0.5, s, 12.5, t.0);
}

#[derive(Clone, Copy)]
pub enum Icon {
    Grid,
    Bag,
    People,
    Flow,
    Calendar,
    Scan,
    Sliders,
    Upload,
    Plus,
    Arrow,
    Chevron,
    Monitor,
    Cloud,
    File,
    Pin,
    Panel,
    Check,
    Clock,
    Mail,
}
pub fn icon(p: &Painter, kind: Icon, x: f32, y: f32, size: f32, color: Color32) {
    use Icon::*;
    let k = size / 24.;
    let pt = |a: f32, b: f32| pos2(x + (a - 12.) * k, y + (b - 12.) * k);
    let pen = Stroke::new((1.85 * k).max(1.3), color);
    let path = |v: &[(f32, f32)]| {
        p.add(Shape::line(v.iter().map(|&(a, b)| pt(a, b)).collect(), pen));
    };
    let rect = |a, b, w, h, rad: u8| {
        p.rect_stroke(
            Rect::from_min_size(pt(a, b), vec2(w * k, h * k)),
            rad,
            pen,
            StrokeKind::Middle,
        );
    };
    let circle = |a, b, r| {
        p.circle_stroke(pt(a, b), r * k, pen);
    };
    match kind {
        Grid => {
            for a in [3., 14.] {
                for b in [3., 14.] {
                    rect(a, b, 7., 7., 1)
                }
            }
        }
        Bag => {
            rect(2., 7., 20., 14., 2);
            path(&[
                (8., 7.),
                (8., 4.),
                (9., 3.),
                (15., 3.),
                (16., 4.),
                (16., 7.),
            ]);
            path(&[(2., 11.), (10., 14.), (14., 14.), (22., 11.)]);
            path(&[(12., 12.), (12., 16.)]);
        }
        People => {
            circle(9., 7.5, 4.);
            path(&[
                (2., 21.),
                (2., 19.),
                (3., 16.5),
                (5.5, 15.),
                (12.5, 15.),
                (15., 16.5),
                (16., 19.),
                (16., 21.),
            ]);
            path(&[(16., 4.), (18.5, 5.), (19.5, 7.5), (18.5, 10.), (16., 11.)]);
            path(&[(18., 15.), (20., 16.), (21.5, 18.), (21.5, 21.)]);
        }
        Flow => {
            rect(2., 3., 20., 18., 2);
            for (a, b) in [(7., 15.), (12., 11.), (17., 17.)] {
                path(&[(a, 7.), (a, b)])
            }
        }
        Calendar => {
            rect(3., 5., 18., 16., 2);
            path(&[(3., 10.), (21., 10.)]);
            for a in [8., 16.] {
                path(&[(a, 2.), (a, 8.)])
            }
            path(&[(8., 15.), (10.5, 17.5), (16., 13.)]);
        }
        Scan => {
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    path(&[
                        (12. + a * 4., 12. + b * 10.),
                        (12. + a * 9., 12. + b * 10.),
                        (12. + a * 9., 12. + b * 5.),
                    ])
                }
            }
            for b in [8., 12., 16.] {
                path(&[(7., b), (if b == 16. { 13. } else { 17. }, b)])
            }
        }
        Sliders => {
            for (a, b) in [(8., 6.), (16., 12.), (9., 18.)] {
                circle(a, b, 2.2);
                path(&[(2., b), (a - 2., b)]);
                path(&[(a + 2., b), (22., b)]);
            }
        }
        Upload => {
            path(&[(3., 15.), (3., 21.), (21., 21.), (21., 15.)]);
            path(&[(12., 16.), (12., 3.)]);
            path(&[(6., 9.), (12., 3.), (18., 9.)])
        }
        Plus => {
            path(&[(3., 12.), (21., 12.)]);
            path(&[(12., 3.), (12., 21.)])
        }
        Arrow => {
            path(&[(3., 12.), (21., 12.)]);
            path(&[(14., 5.), (21., 12.), (14., 19.)])
        }
        Chevron => path(&[(9., 5.), (16., 12.), (9., 19.)]),
        Monitor => {
            rect(2., 3., 20., 14., 2);
            path(&[(12., 17.), (12., 21.)]);
            path(&[(7., 21.), (17., 21.)])
        }
        Cloud => path(&[
            (6., 19.),
            (3., 18.),
            (1.5, 15.),
            (2., 12.),
            (4., 10.),
            (6., 9.5),
            (7., 6.),
            (10., 4.),
            (14., 4.),
            (17., 6.),
            (18., 9.),
            (21., 10.5),
            (22.5, 14.),
            (22., 16.),
            (20., 18.5),
            (18., 19.),
            (6., 19.),
        ]),
        File => {
            path(&[
                (5., 2.),
                (14., 2.),
                (20., 8.),
                (20., 22.),
                (5., 22.),
                (5., 1.),
            ]);
            path(&[(14., 2.), (14., 8.), (20., 8.)]);
            for b in [12., 16.] {
                path(&[(8., b), (16., b)])
            }
        }
        Pin => {
            circle(12., 10., 2.8);
            path(&[
                (12., 22.),
                (6., 15.),
                (4.5, 10.),
                (5., 7.),
                (8., 3.5),
                (12., 2.5),
                (16., 3.5),
                (19., 7.),
                (19.5, 10.),
                (18., 15.),
                (12., 22.),
            ])
        }
        Panel => {
            rect(2., 4., 20., 16., 2);
            path(&[(9., 4.), (9., 20.)]);
        }
        Check => path(&[(4., 12.), (10., 18.), (20., 6.)]),
        Clock => {
            circle(12., 12., 9.5);
            path(&[(12., 6.), (12., 12.), (16., 14.)]);
        }
        Mail => {
            rect(2., 5., 20., 14., 2);
            path(&[(2., 6.), (12., 14.), (22., 6.)]);
        }
    }
}
pub fn tile(p: &Painter, x: f32, y: f32, i: Icon, t: Tone) {
    fill(p, area(x - 17., y - 17., 34., 34.), 10, t.1);
    icon(p, i, x, y, 19., t.0)
}
