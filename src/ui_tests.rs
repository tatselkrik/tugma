use super::*;

fn click(ctx: &Context, app: &mut TugmaPh, size: Vec2, pos: Pos2) {
    for pressed in [None, Some(true), Some(false)] {
        let mut events = vec![Event::PointerMoved(pos)];
        if let Some(pressed) = pressed {
            events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| app.draw(ui));
        assert!(!output.shapes.is_empty());
    }
}
#[test]
fn sidebar_navigates_at_both_widths() {
    for size in [vec2(1280., 840.), vec2(820., 540.)] {
        let ctx = Context::default();
        fonts(&ctx);
        let mut app = TugmaPh::default();
        for (y, target) in [
            (184., Jobs),
            (230., Applicants),
            (276., Pipeline),
            (322., Interviews),
            (420., Parser),
            (466., Settings),
            (138., Overview),
        ] {
            click(&ctx, &mut app, size, pos2(35., y));
            assert_eq!(app.page, target);
        }
    }
}
#[test]
fn overview_links_and_collapse() {
    let size = vec2(1280., 840.);
    let ctx = Context::default();
    fonts(&ctx);
    let mut app = TugmaPh::default();
    for (x, y, target) in [
        (1190., 114., Overview),
        (840., 322., Pipeline),
        (1200., 322., Interviews),
        (1200., 563., Applicants),
    ] {
        app.page = Overview;
        click(&ctx, &mut app, size, pos2(x, y));
        assert_eq!(app.page, target);
    }
    click(&ctx, &mut app, size, pos2(249., 30.));
    assert!(app.collapsed);
    click(&ctx, &mut app, size, pos2(105., 30.));
    assert!(!app.collapsed);
}
