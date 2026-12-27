use lumi::{
    atlas::CHAPTERS,
    habitat::{Environment, World},
    journal::Journal,
    life::Life,
    motion::Act::*,
};

fn advance(w: &mut World, l: &mut Life, e: Environment, t: f32) {
    for _ in 0..(t * 40.) as usize {
        w.tick(l, e, 0.025);
    }
}
#[test]
fn chapters_require_completed_events_and_survive_reopening() {
    let e = Environment::default();
    let mut w = World::new(e, 9);
    let mut j = Journal::default();
    let l = &mut j.life;
    assert_eq!(l.atlas.total(l.light), 1);
    assert!(l.atlas.discovered(0, l.light));
    for _ in 0..10 {
        w.interact(l, Hunt);
        advance(&mut w, l, e, 0.4);
    }
    assert_eq!(l.atlas.progress(3, l.light), 0);
    for k in 1..=3 {
        w.interact(l, Hunt);
        advance(&mut w, l, e, lumi::ritual::RETURN - 0.07);
        assert_eq!(l.atlas.progress(3, l.light), k - 1);
        advance(&mut w, l, e, 0.16);
        assert_eq!(l.atlas.progress(3, l.light), k);
        assert_eq!(l.atlas.discovered(3, l.light), k == 3);
    }
    assert_eq!(l.atlas.latest(l.light), 3);
    w.interact(l, Sleep);
    advance(&mut w, l, e, 130.);
    assert_eq!(l.atlas.progress(5, l.light), 1);
    w.interact(l, Wash);
    advance(&mut w, l, e, 2.6);
    assert!(l.atlas.discovered(1, l.light));
    assert_eq!(l.atlas.latest(l.light), 1);
    let saved = serde_json::to_vec(&j).unwrap();
    let mut back = Journal::decode(&saved).unwrap();
    assert_eq!(back.life.atlas.total(back.life.light), 3);
    assert_eq!(back.life.atlas.latest(back.life.light), 1);
    let answer = lumi::chat::offline(&mut back, "讲讲你的星图", Sit, 12, 0);
    assert!(answer.text.contains(CHAPTERS[1].title));
    assert!(!back.learning.access().active());
    assert!(back.notes.items().is_empty());
    assert_eq!(Journal::default().life.atlas.total(0), 1);
}

#[test]
fn spontaneous_plans_can_be_interrupted_without_resuming_old_tasks() {
    for seed in 1..14 {
        let mut e = Environment::default();
        let mut w = World::new(e, seed);
        let mut l = Life::default();
        for _ in 0..2200 {
            w.tick(&mut l, e, 0.2);
            if w.mind.planned().is_some() {
                break;
            }
        }
        assert!(w.mind.planned().is_some());
        if seed % 2 == 0 {
            w.interact(&mut l, Sleep);
            assert_eq!(w.act(), Sleep);
        } else {
            e.quiet = true;
            w.tick(&mut l, e, 0.01);
            assert_eq!(w.act(), Lounge);
        }
        assert!(w.mind.planned().is_none());
    }
}

#[test]
fn an_offline_pet_can_find_its_own_stories_with_no_user_observations() {
    let e = Environment::default();
    let mut w = World::new(e, 714);
    let mut j = Journal::default();
    for _ in 0..43200 {
        w.tick(&mut j.life, e, 0.5);
    }
    let total = j.life.atlas.total(j.life.light);
    assert!(total >= 6, "discoveries {total}, {:?}", j.life.atlas);
    assert!(j.notes.items().is_empty() && !j.learning.access().active());
    assert_eq!(j.learning.scores().events, 0);
}
