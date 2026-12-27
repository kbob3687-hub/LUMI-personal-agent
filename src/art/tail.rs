use super::*;

/// A moving cubic silhouette. The dark base stays planted while the white
/// tip trails the hip, and both curls get their own moving control points.
pub(super) fn draw(s: &mut Canvas<'_>, p: Pose) {
    let w = p.wag;
    let side = if p.tail_side < 0. { -1. } else { 1. };
    let projection = (p.tail_side.abs() * 0.78 + 0.22) * side;
    let lie = p.lie;
    let sx = projection * (1. - 0.065 * p.walk + 0.08 * lie);
    let sy = 1. - 0.41 * lie - 0.14 * p.walk - 0.21 * p.hang - 0.14 * p.compression;
    let ox = side * (28. - p.walk * 7.);
    s.at(
        local(ox, -10. - p.hang * 27. - p.air * 18., 0., sx, sy),
        |s| {
            // The root is planted. The middle tuft follows breathing, while
            // the curl moves through a longer arc. Skinning along this local
            // axis avoids re-shading the gradients and star field each tick.
            let cached = s.parts.is_some();
            s.flex(
                Joint::Tail,
                [-22., -210., 182., 224.],
                |s| {
                    let w = if cached { 0. } else { w };
                    let v = 9. * w;
                    let u = 16. * w;
                    let k = if cached { 0. } else { 4. * p.breath };
                    let body = path(-9., -42.)
                        .q(-4., -77., 24., -82.)
                        .q(37., -87., 31., -105.)
                        .q(39., -100., 39., -95.)
                        .q(39., -119. + v, 56. + v, -128. + v)
                        .l(53. + v, -119. + v)
                        .c(69. + u, -125. + v, 80. + u, -169. + v, 51. + u, -169. + v)
                        .q(43. + u, -169. + v, 43. + u, -161. + v)
                        .c(38. + u, -185. + v, 69. + u, -194. + v, 97. + u, -179. + v)
                        .q(93. + u, -186. + v, 87. + u, -187. + v)
                        .q(111. + v, -182. + v, 119. + v, -158. + v)
                        .l(118. + v, -168. + v)
                        .q(135. + v, -145. + v, 126. + v, -120. + v)
                        .q(131. + v, -123. + v, 132. + v, -131. + v)
                        .q(137. + v, -112. + v, 124. + v, -98. + v)
                        .q(137. + v, -85. + k, 131. + v, -53. + k)
                        .l(128. + v, -61. + k)
                        .q(127. + v, -30. + k, 99., -18.)
                        .q(104., -24., 102., -26.)
                        .q(92., -16., 81., -16.)
                        .q(87., -14., 86., -9.)
                        .q(81., -11., 77., -10.)
                        .q(67., 1., 48., 0.)
                        .l(51., 3.)
                        .q(43., 2., 38., -1.)
                        .q(25., 3., 18., 0.)
                        .q(0., -6., -9., -42.)
                        .z();
                    s.art(
                        &body,
                        linear(
                            40.,
                            -7.,
                            89. + u,
                            -186. + v,
                            [0x35294f, 0x393577, 0x524ca0, 0x837ccc, 0xc6bbde, 0xffeac3],
                        ),
                        INK,
                        2.8,
                    );
                    let tip = path(45. + u, -165. + v)
                        .q(43. + u, -180. + v, 59. + u, -183. + v)
                        .q(75. + u, -188. + v, 102. + u, -174. + v)
                        .l(96. + u, -182. + v)
                        .q(114. + v, -174. + v, 120. + v, -146. + v)
                        .l(121. + v, -156. + v)
                        .q(130. + v, -123. + v, 108. + v, -111. + v)
                        .l(114. + v, -120. + v)
                        .q(102. + v, -109. + v, 86. + v, -105. + v)
                        .q(108. + v, -123. + v, 101. + v, -141. + v)
                        .q(94. + v, -115. + v, 55. + v, -106. + v)
                        .q(91. + u, -141. + v, 73. + u, -155. + v)
                        .q(70. + u, -177. + v, 45. + u, -165. + v)
                        .z();
                    s.fill(
                        &tip,
                        linear(
                            71. + u,
                            -179. + v,
                            81. + v,
                            -107. + v,
                            [0xffffdf, 0xffefcf, 0xefd4c7, 0xb8b2e5],
                        ),
                    );
                    s.fill(
                        &path(50. + u, -175. + v)
                            .c(78. + u, -195. + v, 122. + v, -155. + v, 96. + v, -134. + v)
                            .q(101. + v, -152. + v, 76. + u, -168. + v)
                            .q(84. + u, -162. + v, 82. + u, -145. + v)
                            .q(80. + u, -179. + v, 50. + u, -175. + v)
                            .z(),
                        alpha(0xfffdde, 0.83),
                    );
                    s.fill(
                        &path(44., -87.)
                            .q(49. + v, -115. + v, 76. + v, -121. + v)
                            .q(83. + v, -124. + v, 87. + v, -138. + v)
                            .q(89. + v, -120. + v, 68. + v, -109. + v)
                            .q(80. + v, -111. + v, 86. + v, -119. + v)
                            .q(65. + v, -97. + v, 44., -87.)
                            .z(),
                        alpha(0xd6c8ff, 0.64),
                    );
                    s.fill(
                        &path(23., -55.)
                            .q(37., -80. + v, 85. + v, -90. + v)
                            .q(121. + v, -98. + v, 117. + v, -112. + v)
                            .q(124. + v, -92. + v, 101. + v, -87. + v)
                            .q(115. + v, -87. + v, 121. + v, -93. + v)
                            .q(116. + v, -82. + v, 99. + v, -81. + v)
                            .q(42. + v, -77. + v, 23., -55.)
                            .z(),
                        linear(
                            28.,
                            -60.,
                            111. + v,
                            -95. + v,
                            [0x413980, 0x7772c3, 0xa19ee5],
                        ),
                    );
                    s.fill(
                        &path(23., -8.)
                            .q(36., -28., 51., -30.)
                            .l(43., -31.)
                            .q(68., -38., 77., -45.)
                            .q(93. + v, -56., 87. + v, -69.)
                            .q(112. + v, -60., 98. + v, -47.)
                            .q(117. + v, -56., 120. + v, -77.)
                            .q(130. + v, -44., 85., -32.)
                            .q(61., -27., 57., -13.)
                            .q(55., -18., 59., -22.)
                            .q(32., -19., 23., -8.)
                            .z(),
                        linear(25., -14., 118. + v, -69., [0x302653, 0x544492, 0x7363b0]),
                    );
                    s.fill(
                        &path(125. + v, -92. + v)
                            .q(141. + v, -36. + k, 92., -30.)
                            .q(122. + v, -39. + k, 122. + v, -67.)
                            .l(127. + v, -59.)
                            .q(130. + v, -75., 125. + v, -92. + v)
                            .z(),
                        alpha(0xffc3ac, 0.51),
                    );
                    s.stroke(
                        &path(46. + u, -167. + v)
                            .q(40. + u, -181. + v, 63. + u, -185. + v)
                            .end(),
                        0xffce90,
                        1.65,
                    );
                },
                |row| {
                    let root = crate::motion::smooth((-row - 5.) / 82.);
                    let tip = crate::motion::smooth((-row - 104.) / 69.);
                    let mid = crate::motion::pulse(row, -63., 47.);
                    [
                        w * (9. * root + 7. * tip),
                        9. * w * crate::motion::smooth((-row - 55.) / 62.) + mid * 3.6 * p.breath,
                    ]
                },
            );
            let v = 9. * w;
            let twinkles = [
                (45., -42., 5.9),
                (73., -91., 5.),
                (103., -56., 4.9),
                (86., -126., 6.1),
                (59., -67., 2.1),
                (102., -104., 2.6),
                (64., -26., 3.),
                (95., -77., 3.3),
                (43., -71., 2.6),
                (114., -71., 2.5),
            ];
            for (i, (x, y, r)) in twinkles
                .into_iter()
                .enumerate()
                .take(5 + p.stars.min(5) as usize)
            {
                let k = 0.90 + 0.16 * (p.t * 2.7 + i as f32 * 2.4).sin();
                let x = x + v * (-y / 105.);
                let y = y + v * (-y / 120.);
                s.haze(x, y, r * 2.2, r * 2.2, 0xffaf54, 0.51 * k);
                s.fill(&star(x, y, r * k, r * k * 1.16), 0xffe09b);
                s.dot(x, y, r * 0.30, 0xfffdd7);
            }
            for (x, y) in [
                (40., -64.),
                (65., -48.),
                (92., -110.),
                (94., -65.),
                (105., -119.),
                (81., -82.),
                (66., -113.),
                (80., -34.),
                (56., -97.),
            ] {
                s.dot(x + v * (-y / 105.), y + v * (-y / 120.), 1.1, 0xffe5b2);
            }
        },
    );
}
