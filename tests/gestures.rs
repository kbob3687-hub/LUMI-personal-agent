use lumi::{
    habitat::{Environment, World},
    life::Life,
    motion::{Act::*, Pose},
};

#[test]
fn tap_zones_follow_the_moving_tail_and_sleep_has_priority() {
    let e = Environment::default();
    let mut w = World::new(e, 7);
    let mut l = Life::default();
    for sign in [1., -1.] {
        let p = Pose {
            tail_side: sign,
            ..Default::default()
        };
        assert_eq!(w.tap_action([120. * sign, -126.], p), Hunt);
        assert_eq!(w.tap_action([-120. * sign, -126.], p), Pet);
        assert_eq!(w.tap_action([10., -66.], p), Wave);
        assert_eq!(w.tap_action([0., -186.], p), Pet);
    }
    w.interact(&mut l, Sleep);
    assert_eq!(w.tap_action([0., -68.], Pose::default()), Stretch);
}

#[test]
fn stroking_is_transient_and_respects_quiet_focus_and_pointer_controls() {
    for mode in 0..6 {
        let mut e = Environment {
            quiet: mode == 1,
            settled: mode == 2,
            reduced: mode == 3,
            ..Default::default()
        };
        let mut w = World::new(e, 7);
        let mut l = Life::default();
        w.interact(&mut l, Study);
        let start = l.affection;
        for i in 0..90 {
            let dx = if mode == 4 {
                0.
            } else {
                57. * (i as f32 * 0.14).sin()
            };
            e.pointer = (mode != 5).then_some([w.x + e.scale * dx, w.y - e.scale * 190.]);
            w.tick(&mut l, e, 1. / 60.);
        }
        assert_eq!(w.act() == Pet, mode == 0, "mode {mode}");
        assert!((l.affection - start).abs() < 0.001);
    }
}

#[test]
fn catching_a_firefly_earns_exactly_one_glow() {
    let e = Environment::default();
    let mut w = World::new(e, 7);
    let mut l = Life::default();
    w.interact(&mut l, Hunt);
    let start = l.light;
    for _ in 0..300 {
        w.tick(&mut l, e, 1. / 60.);
    }
    assert_eq!(l.light, start + 1);
}
