use super::*;
pub fn glyph(s: &mut Canvas<'_>, page: Page, x: f32, y: f32, col: Hue) {
    s.at(local(x, y, 0., 1., 1.), |s| {
        let line = |s: &mut Canvas<'_>, p: &tiny_skia::Path| s.stroke(p, col, 1.82);
        match page {
            Page::Home => {
                line(s, &path(-10., -1.).l(0., -10.).l(10., -1.).end());
                line(
                    s,
                    &path(-8., -2.)
                        .l(-8., 7.)
                        .q(-8., 9., -6., 9.)
                        .l(-2., 9.)
                        .l(-2., 3.)
                        .q(0., 0., 2., 3.)
                        .l(2., 9.)
                        .l(6., 9.)
                        .q(8., 9., 8., 7.)
                        .l(8., -2.)
                        .end(),
                );
            }
            Page::Chat => {
                line(
                    s,
                    &path(-9., -1.)
                        .c(-9., -12., 10., -12., 10., -1.)
                        .q(10., 8., 0., 8.)
                        .q(-2., 8., -4., 7.)
                        .l(-9., 9.)
                        .l(-7., 4.)
                        .q(-9., 2., -9., -1.)
                        .z(),
                );
                for dx in [-4., 0., 4.] {
                    s.dot(dx, 0., 1., col);
                }
            }
            Page::Memory => {
                line(s, &round(-8., -9., 16., 19., 3.));
                line(s, &path(-8., 5.).l(8., 5.).end());
                s.fill(&star(0., -3., 4., 4.), col);
            }
            Page::Atlas => {
                line(s, &path(-8., 3.).l(-4., -5.).l(4., -1.).l(8., -8.).end());
                for (x, y) in [(-8., 3.), (-4., -5.), (4., -1.)] {
                    s.art(&oval(x, y, 2.1, 2.1), WHITE, col, 1.5);
                }
                s.fill(&star(7., -7., 4., 5.), col);
                s.fill(&star(2., 6., 3.4, 4.1), col);
            }
            Page::Prediction => {
                line(s, &path(-9., 5.).l(-2., -3.).l(3., 1.).l(10., -7.).end());
                line(s, &path(4., -7.).l(10., -7.).l(10., -1.).end());
                line(s, &path(-9., 10.).l(9., 10.).end());
            }
            Page::Models => {
                line(s, &path(-5., -8.).l(-5., -3.).end());
                line(s, &path(5., -8.).l(5., -3.).end());
                line(
                    s,
                    &path(-8., -3.)
                        .l(8., -3.)
                        .q(8., 6., 0., 6.)
                        .q(-8., 6., -8., -3.)
                        .z(),
                );
                line(s, &path(0., 6.).l(0., 10.).end());
            }
            Page::Settings => {
                for (y, u) in [(-6., -3.), (0., 4.), (6., -4.)] {
                    line(s, &path(-9., y).l(9., y).end());
                    s.art(&oval(u, y, 2.15, 2.15), WHITE, col, 1.6);
                }
            }
        }
    });
}
