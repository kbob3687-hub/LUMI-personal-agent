//! Original sky shared by the native notebook and the portable animation studio.
use crate::ink::*;

pub fn pine(s: &mut Canvas<'_>, x: f32, y: f32, h: f32, col: Hue) {
    s.at(local(x, y, 0., h / 100., h / 100.), |s| {
        s.fill(
            &path(0., -100.)
                .q(7., -68., 14., -64.)
                .l(7., -65.)
                .q(13., -47., 20., -43.)
                .l(12., -44.)
                .q(17., -29., 25., -23.)
                .l(14., -25.)
                .q(19., -12., 30., -5.)
                .l(3., -8.)
                .l(3., 5.)
                .l(-3., 5.)
                .l(-3., -8.)
                .l(-27., -3.)
                .q(-16., -14., -13., -24.)
                .l(-24., -22.)
                .q(-13., -34., -10., -44.)
                .l(-19., -40.)
                .q(-8., -55., -7., -66.)
                .l(-14., -63.)
                .q(-3., -82., 0., -100.)
                .z(),
            col,
        );
    });
}
/// A hand-built dusk landscape. Only the day palette changes with the clock.
pub fn landscape(s: &mut Canvas<'_>, hour: u8, caption: bool) {
    let night = !(6..18).contains(&hour);
    let dawn = (6..11).contains(&hour);
    let [sky, mid, horizon, peak, hill, dark] = if night {
        [0x171b46, 0x434483, 0xb587ab, 0x555191, 0x393b77, 0x242852]
    } else if dawn {
        [0x42538b, 0x8876ad, 0xf4b893, 0x995f86, 0x5d558d, 0x323961]
    } else {
        [0x2c4c77, 0x668caa, 0xffc895, 0x7a7da1, 0x485680, 0x293458]
    };
    s.fill(
        &round(165., 0., 683., 259., 0.),
        linear(0., 0., 0., 225., [sky, mid, horizon]),
    );
    s.haze(640., 143., 195., 107., 0xffc791, 0.24);
    let (mx, my) = (526., 62.);
    s.haze(mx, my, 71., 71., 0xffd799, 0.32);
    if night {
        s.fill(
            &path(mx + 9., my - 25.)
                .c(mx - 28., my - 30., mx - 38., my + 19., mx - 5., my + 25.)
                .q(mx + 17., my + 30., mx + 26., my + 9.)
                .c(mx - 8., my + 19., mx - 18., my - 16., mx + 9., my - 25.)
                .z(),
            linear(mx, my - 25., mx, my + 25., [0xffffcc, 0xffcb86]),
        );
    } else {
        s.dot(
            mx,
            my,
            24.,
            linear(mx, my - 24., mx, my + 24., [0xfff7ca, 0xffd794]),
        );
        s.fill(
            &path(467., 72.)
                .q(480., 69., 498., 70.)
                .q(510., 66., 521., 71.)
                .l(548., 73.)
                .l(487., 74.)
                .z(),
            alpha(0xffe7ce, 0.52),
        );
    }
    for i in 0..72 {
        let x = 195. + ((i * 127 + 39) % 642) as f32;
        let y = 7. + ((i * i * 13 + 53 * i + 11) % 140) as f32;
        if (x > 480. || y < 28.) && (x - mx).hypot(y - my) > 31. {
            s.dot(
                x,
                y,
                0.58 + ((i * 113) % 11) as f32 * 0.085,
                alpha(0xffeab9, if night { 0.8 } else { 0.46 }),
            );
        }
    }
    for (x, y, r) in [
        (451., 63., 3.4),
        (570., 25., 3.),
        (790., 51., 4.),
        (479., 124., 2.7),
        (812., 103., 2.6),
    ] {
        s.haze(x, y, 9., 9., 0xffdf9d, 0.25);
        s.fill(&star(x, y, r, r * 1.3), 0xffebba);
    }
    s.stroke(
        &path(757., 32.).l(790., 51.).l(811., 27.).l(832., 36.).end(),
        alpha(0xffefc8, 0.28),
        1.,
    );
    for (x, y) in [(757., 32.), (811., 27.), (832., 36.)] {
        s.dot(x, y, 1.7, 0xfff6ca);
    }
    s.fill(
        &path(165., 137.)
            .q(325., 114., 459., 181.)
            .l(509., 146.)
            .l(527., 155.)
            .l(567., 139.)
            .l(632., 170.)
            .l(708., 112.)
            .l(743., 143.)
            .l(798., 99.)
            .l(848., 134.)
            .l(848., 234.)
            .l(165., 234.)
            .z(),
        peak,
    );
    s.fill(
        &path(165., 146.)
            .q(288., 124., 397., 178.)
            .q(462., 202., 565., 172.)
            .q(656., 152., 713., 177.)
            .q(796., 132., 848., 142.)
            .l(848., 239.)
            .l(165., 240.)
            .z(),
        hill,
    );
    for i in 0..27 {
        let x = 371. + i as f32 * 19.;
        let y = 204. + (x / 48.).sin() * 15.;
        let ht = 22. + ((i * 173) % 36) as f32;
        pine(s, x, y, ht, 0x34396a);
    }
    s.fill(
        &path(165., 193.)
            .q(254., 158., 390., 190.)
            .q(506., 152., 604., 205.)
            .q(737., 210., 848., 161.)
            .l(848., 259.)
            .l(165., 259.)
            .z(),
        dark,
    );
    for (x, h) in [
        (823., 95.),
        (804., 59.),
        (499., 60.),
        (472., 51.),
        (787., 76.),
        (839., 69.),
    ] {
        pine(s, x, 205., h, dark);
    }
    s.fill(
        &path(165., 221.)
            .q(319., 197., 436., 220.)
            .c(575., 249., 672., 198., 848., 200.)
            .l(848., 259.)
            .l(165., 259.)
            .z(),
        linear(175., 201., 740., 260., [0x212646, 0x333266, 0x484272]),
    );
    if !caption {
        return;
    }
    s.fill(
        &round(165., 0., 436., 259., 0.),
        linear(
            180.,
            0.,
            586.,
            0.,
            [
                alpha(0x1e224a, 0.96),
                alpha(0x252651, 0.81),
                alpha(0x24254f, 0.35),
                alpha(0x24254f, 0.),
            ],
        ),
    );
    s.haze(664., 237., 140., 13., 0x171834, 0.64);
    for i in 0..38 {
        let x = 428. + ((i * 53 + 141) % 412) as f32;
        let y = 212. + ((i * 83) % 40) as f32;
        if x > 544. && x < 761. {
            continue;
        }
        let r = 0.9 + ((i * 19) % 13) as f32 * 0.09;
        s.haze(x, y, r * 4., r * 4., 0xffcd61, 0.37);
        s.dot(x, y, r, 0xffdb83);
    }
}
