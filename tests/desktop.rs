use lumi::{habitat::*, life::Life, motion::Act::*};

fn evolve(w: &mut World, l: &mut Life, e: Environment, seconds: f32) {
    for _ in 0..(seconds * 60.) as usize {
        w.tick(l, e, 1. / 60.);
    }
}
#[test]
fn release_lands_on_ledge_moves_and_falls_when_it_goes() {
    let mut e = Environment {
        edge: Some(Ledge {
            id: 9,
            left: 325.,
            right: 1010.,
            y: 420.,
        }),
        ..Default::default()
    };
    let mut w = World::new(e, 9);
    let mut l = Life::default();
    w.drag(e, [470., 230.], [0., 0.]);
    assert_eq!(w.act(), Held);
    w.release(e);
    assert_eq!(w.act(), Air);
    evolve(&mut w, &mut l, e, 0.75);
    assert_eq!(w.y, 420.);
    assert!(w.perch.is_some());
    e.edge = Some(Ledge {
        id: 9,
        left: 525.,
        right: 1090.,
        y: 410.,
    });
    w.tick(&mut l, e, 0.10);
    assert_eq!((w.x, w.y), (670., 410.));
    e.edge = None;
    evolve(&mut w, &mut l, e, 1.5);
    assert_eq!(w.y, e.area.bottom);
    assert!(w.perch.is_none());
}
#[test]
fn jump_has_a_real_arc_and_buffered_landing() {
    let e = Environment::default();
    let mut w = World::new(e, 1);
    let mut l = Life::default();
    w.interact(&mut l, Crouch);
    evolve(&mut w, &mut l, e, 0.16);
    assert_eq!(w.act(), Crouch);
    let y = w.y;
    let mut rise = 0f32;
    let mut max_y_speed = 0f32;
    let mut landed = false;
    for _ in 0..150 {
        w.tick(&mut l, e, 1. / 60.);
        rise = rise.max(y - w.y);
        max_y_speed = max_y_speed.max(w.vy);
        landed |= w.act() == Land;
    }
    assert!(rise > 60. && max_y_speed > 100. && landed);
    assert_eq!(y, w.y);
    assert_eq!(w.act(), Sit);
}
#[test]
fn quiet_and_reduced_motion_control_autonomy_not_direct_requests() {
    let mut e = Environment {
        quiet: true,
        ..Default::default()
    };
    let mut w = World::new(e, 13);
    let mut l = Life::default();
    for _ in 0..900 {
        w.tick(&mut l, e, 0.3);
        assert!(!matches!(w.act(), Air | Crouch | Walk | Hunt | Wave));
    }
    e.quiet = false;
    e.reduced = true;
    for _ in 0..700 {
        w.tick(&mut l, e, 0.3);
        assert!(!matches!(w.act(), Air | Crouch | Walk | Hunt));
    }
    w.interact(&mut l, Crouch);
    assert_eq!(w.act(), Crouch);
}
#[test]
fn waking_and_growth_are_independent_of_analytics() {
    let mut l = Life {
        energy: 0.33,
        ..Default::default()
    };
    let e = Environment::default();
    let mut w = World::new(e, 33);
    w.interact(&mut l, Sleep);
    evolve(&mut w, &mut l, e, 30.);
    assert!(w.pinned_sleep() && w.act() == Sleep);
    assert!(l.energy > 0.38);
    w.interact(&mut l, Stretch);
    for _ in 0..5 {
        evolve(&mut w, &mut l, e, 4.5);
        w.interact(&mut l, Pet);
    }
    assert!(!w.pinned_sleep());
    assert!(l.affection > 0.1 && l.stage() > 0);
}
#[test]
fn full_day_time_lapse_is_bounded_and_varied() {
    let mut l = Life::default();
    let mut e = Environment::default();
    let mut w = World::new(e, 87);
    let mut sampled = std::collections::BTreeSet::new();
    for i in 0..172800 {
        e.night = i % 172800 < 43000;
        e.scale = [0.4, 0.7, 1.1, 1.45][i / 4800 % 4];
        if i % 8000 == 0 {
            let x = if i % 16000 == 0 { -1920. } else { 0. };
            e.area = Area {
                left: x,
                top: -80.,
                right: x + 1600.,
                bottom: 820.,
            };
            e.edge = Some(Ledge {
                id: i + 1,
                left: x + 200.,
                right: x + 1280.,
                y: 425.,
            });
        }
        if i % 9731 == 0 {
            w.drag(e, [e.area.centered(), 60.], [850., -310.]);
            w.release(e);
        }
        w.tick(&mut l, e, 0.5);
        let (left, right) = e.bounds();
        assert!((left..=right).contains(&w.x), "{} {}", i, w.x);
        assert!(
            (e.ceiling()..=e.area.bottom).contains(&w.y),
            "{} {}",
            i,
            w.y
        );
        assert!((0.0..=1.0).contains(&l.energy));
        sampled.insert(w.act().label());
    }
    assert!(sampled.len() > 9, "{sampled:?}");
    assert!(l.awake_seconds > 86000.);
}
