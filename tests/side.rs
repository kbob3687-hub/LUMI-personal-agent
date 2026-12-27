use lumi::{
    art, chat,
    habitat::{Area, Environment, World},
    journal::Journal,
    journal::Options,
    life::Life,
    motion::{Act, Animator},
};

#[test]
fn dragged_edges_are_stable_on_both_sides_across_monitor_reflows() {
    let mut life = Life::default();
    for sign in [-1., 1.] {
        let mut env = Environment::default();
        let mut world = World::new(env, 20);
        let mut rig = Animator::new(20);
        let x = if sign < 0. {
            env.area.left + 15.
        } else {
            env.area.right - 15.
        };
        world.drag(env, [x, 550.], [0., 0.]);
        let before = [world.x, world.y];
        assert!(world.x >= env.bounds().0 && world.x <= env.bounds().1);
        world.release(env);
        assert_eq!(before, [world.x, world.y]);
        assert_eq!(world.side(), sign);
        for tick in 0..7200 {
            if tick == 255 {
                env.scale = 0.85;
                env.area = Area {
                    left: -1366.,
                    top: -94.,
                    right: 0.,
                    bottom: 624.,
                };
            }
            world.tick(&mut life, env, 0.5);
            let (left, right) = env.bounds();
            assert_eq!(world.x, if sign < 0. { left } else { right });
            assert_eq!(world.side(), sign);
            assert!(world.y >= env.ceiling() && world.y < env.area.bottom);
            assert!(!matches!(
                world.act(),
                Act::Crouch | Act::Walk | Act::Follow | Act::Air | Act::Held
            ));
            if tick % 179 == 0 {
                let pose = rig.frame(world.signal(&life, env), 0.05);
                assert_eq!(pose.side, sign);
                let frame = art::render(pose, 0.37);
                assert!(frame.pixels().iter().any(|p| p.alpha() == 255));
            }
        }
        world.interact(&mut life, Act::Crouch);
        world.tick(&mut life, env, 0.35);
        assert_eq!(world.side(), 0.);
        for _ in 0..6 {
            world.tick(&mut life, env, 0.4);
        }
        assert_eq!(world.y, env.area.bottom);
        assert!(world.act().grounded());
    }
}

#[test]
fn quick_throws_and_releases_on_the_floor_do_not_snap() {
    let mut life = Life::default();
    let env = Environment::default();
    for (point, velocity) in [
        ([6., 640.], [430., 120.]),
        ([1914., 1030.], [0., 0.]),
        ([872., 555.], [0., 0.]),
    ] {
        let mut w = World::new(env, 91);
        w.drag(env, point, velocity);
        w.release(env);
        assert_eq!(w.side(), 0.);
        for _ in 0..20 {
            w.tick(&mut life, env, 0.1);
        }
        assert_eq!(w.y, env.area.bottom);
    }
}
#[test]
fn typing_keeps_the_pet_in_reach_and_reuses_local_intents() {
    let env = Environment::default();
    let mut w = World::new(env, 553);
    let mut j = Journal::default();
    let original = [w.x, w.y];
    w.interact(&mut j.life, Act::Pet);
    w.typing = true;
    for _ in 0..500 {
        w.tick(&mut j.life, env, 0.5);
        assert_eq!(original, [w.x, w.y]);
    }
    w.typing = false;
    for (text, act) in [
        ("散个步，陪我散步", Act::Walk),
        ("跳下来", Act::Crouch),
        ("趴下", Act::Lounge),
    ] {
        let reply = chat::offline(&mut j, text, Act::Listen, 10, 0);
        assert_eq!(reply.action, Some(act));
        assert!(!reply.changed);
    }
    assert!(!j.learning.access().active());
    let o = Options::default();
    assert!(o.chatter && o.scale(96) <= 0.40);
    let old: Options = serde_json::from_str(r#"{"size":1,"quiet":true}"#).unwrap();
    assert!(old.chatter && old.quiet);
    assert_eq!(old.dock, None);
}

#[test]
fn only_an_explicit_side_seat_is_recalled_between_sessions() {
    use lumi::journal::Dock;
    let mut env = Environment::default();
    let mut w = World::new(env, 8);
    assert_eq!(w.dock(), None);
    for dock in [Dock::Left(42), Dock::Right(7), Dock::Left(90)] {
        w.restore_dock(env, dock);
        let mut save = Journal::default();
        save.options.dock = w.dock();
        let decoded = Journal::decode(&serde_json::to_vec(&save).unwrap()).unwrap();
        env.scale *= 1.23;
        let mut other = World::new(env, 11);
        other.restore_dock(env, decoded.options.dock.unwrap());
        assert_eq!(other.dock(), Some(dock));
        assert!(other.y >= env.ceiling() && other.y <= env.area.bottom);
        other.home(env);
        assert_eq!(other.dock(), None);
    }
    w.restore_dock(env, Dock::Left(254));
    assert_eq!(w.y, env.area.bottom);
    assert_eq!(w.dock(), Some(Dock::Left(100)));
}

#[test]
fn a_walk_requested_on_the_branch_starts_after_landing_and_can_be_interrupted() {
    let env = Environment::default();
    let mut life = Life::default();
    for order in [Act::Walk, Act::Follow] {
        let mut w = World::new(env, 14);
        w.sit_at_side(env);
        w.interact(&mut life, order);
        assert_eq!(w.act(), Act::Crouch);
        for _ in 0..22 {
            w.tick(&mut life, env, 0.1);
        }
        assert_eq!(w.act(), order);
        assert_eq!(w.y, env.area.bottom);
        w.sit_at_side(env);
        w.interact(&mut life, order);
        w.drag(env, [890., 620.], [0., 0.]);
        w.release(env);
        for _ in 0..22 {
            w.tick(&mut life, env, 0.1);
        }
        assert_eq!(w.act(), Act::Sit);
    }
}
