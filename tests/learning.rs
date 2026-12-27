use lumi::learning::*;

const APPS: &str = "A.exe,b.exe, c.exe， d.exe, e.exe";
fn feed(l: &mut Learning, t: &mut f64, slot: usize) {
    for _ in 0..3 {
        *t += 1.;
        l.poll(*t, 3, |_| Some(slot));
    }
}
#[test]
fn no_process_query_without_consent() {
    let mut l = Learning::default();
    assert!(!l.poll(0., 0, |_| panic!("default queried process")));
    l.authorize(APPS).unwrap();
    l.pause();
    assert!(!l.poll(0., 0, |_| panic!("paused queried process")));
    let data = serde_json::to_vec(&l).unwrap();
    let mut back: Learning = serde_json::from_slice(&data).unwrap();
    back.normalize();
    assert!(!back.poll(0., 0, |_| panic!("pause must survive reboot")));
    back.forget();
    assert!(!back.poll(0., 0, |_| panic!("forget must revoke consent")));
    assert!(back.access().names().is_empty());
}
#[test]
fn list_is_explicit_and_safe() {
    for names in [
        "*.exe,b.exe",
        "C:\\a.exe,b.exe",
        "a.exe,A.EXE",
        "abc,b.exe",
        "../p.exe,b.exe",
        "lumi.exe,b.exe",
        "a.exe,\nb.exe,.exe",
    ] {
        assert!(parse_names(names).is_err(), "{names}");
    }
    assert_eq!(
        parse_names(APPS).unwrap(),
        ["a.exe", "b.exe", "c.exe", "d.exe", "e.exe"]
    );
}
#[test]
fn dwell_duplicates_unmatched_and_long_gaps_do_not_make_switches() {
    let mut l = Learning::default();
    l.authorize(APPS).unwrap();
    let mut t = 0.;
    feed(&mut l, &mut t, 1);
    feed(&mut l, &mut t, 1);
    l.poll(t + 0.1, 0, |_| Some(2));
    feed(&mut l, &mut t, 1);
    assert_eq!(l.scores().events, 1);
    l.poll(t + 0.1, 0, |_| None);
    feed(&mut l, &mut t, 2);
    t += 60.;
    feed(&mut l, &mut t, 3);
    assert_eq!(l.scores().switches, 0);
    assert_eq!(l.scores().events, 3);
    feed(&mut l, &mut t, 4);
    assert_eq!(l.scores().switches, 1);
}
#[test]
fn only_aggregates_cross_sessions() {
    let mut l = Learning::default();
    l.authorize(APPS).unwrap();
    let mut t = 0.;
    for i in 0..34 {
        feed(&mut l, &mut t, i % 4);
    }
    let json = serde_json::to_string(&l).unwrap();
    for word in [
        "pending",
        "previous",
        "candidate",
        "since",
        "session",
        "last_poll",
    ] {
        assert!(!json.contains(word));
    }
    assert_eq!(json.matches("a.exe").count(), 1);
    let mut back: Learning = serde_json::from_str(&json).unwrap();
    back.normalize();
    assert_eq!(back.current(), None);
    assert_eq!(back.scores().scored, 29);
    back.authorize("a.exe,b.exe").unwrap();
    assert_eq!(back.scores().events, 0);
    assert!(back.forecast().is_none());
}
#[test]
fn scores_are_prequential_and_a_vote_does_not_change_a_committed_guess() {
    let mut l = Learning::default();
    l.authorize(APPS).unwrap();
    let mut t = 0.;
    let (mut hits, mut trials, mut ref_hits) = (0, 0, 0);
    for i in 0..500 {
        let next = [0, 1, 2, 1, 3, 4, 1, 0, 4, 3, 2, 0, 2, 4, 0, 3][i % 16];
        if let Some(f) = l.forecast() {
            assert!((f.ranked.iter().map(|x| x.1).sum::<f32>() - 1.).abs() < 1e-4);
            assert!(f.ranked.iter().all(|x| Some(x.0) != l.current()));
            let guess = f.ranked[0].0;
            trials += 1;
            hits += (guess == next) as u64;
            ref_hits += (f.baseline == next) as u64;
            if i % 19 == 0 {
                let count = l.scores().scored;
                assert!(l.vote(false));
                assert!(!l.vote(true));
                assert_eq!(l.scores().scored, count);
                assert_eq!(l.forecast().unwrap().ranked[0].0, guess);
            }
        }
        feed(&mut l, &mut t, next);
    }
    assert_eq!(
        (l.scores().top1, l.scores().scored, l.scores().baseline),
        (hits, trials, ref_hits)
    );
    assert!(hits > ref_hits + 90);
    assert!(l.scores().log_loss_sum.is_finite());
    assert!(l.scores().votes > 0);
}
#[test]
fn a_repeatable_switch_beat_is_learned_and_can_change() {
    let mut l = Learning::default();
    l.authorize(APPS).unwrap();
    let mut t = 0.;
    for i in 0..250 {
        feed(&mut l, &mut t, i % 5);
    }
    assert!(l.scores().top1 > 230);
    assert!(l.scores().top1 > l.scores().baseline * 2);
    for i in 0..500 {
        feed(&mut l, &mut t, (i * 2) % 5);
    }
    assert!(l.scores().recent_count().0 >= 27);
}
#[test]
fn explicit_preference_is_time_scoped_and_pause_suppresses_it() {
    let mut l = Learning::default();
    let b = band(11, false);
    l.feedback(b, false);
    assert_eq!(l.preference(b), 0.5);
    l.authorize(APPS).unwrap();
    l.feedback(b, false);
    assert!(l.preference(b) < 0.5);
    assert_eq!(l.preference(band(11, true)), 0.5);
    l.pause();
    assert_eq!(l.preference(b), 0.5);
}

#[test]
fn alternative_votes_change_the_next_distribution_under_identical_observations() {
    let mut original = Learning::default();
    original.authorize(APPS).unwrap();
    let mut t = 0.;
    for next in [0, 1, 2, 0, 3, 4, 0, 1, 3, 0] {
        feed(&mut original, &mut t, next);
    }
    let slot = original.forecast().unwrap().ranked[0].0;
    let frozen = original.forecast().unwrap().ranked.clone();
    let variants = [Some(false), None, Some(true)].map(|vote| {
        let mut model = original.clone();
        let mut clock = t;
        if let Some(vote) = vote {
            assert!(model.vote(vote));
        }
        assert_eq!(model.forecast().unwrap().ranked, frozen);
        feed(&mut model, &mut clock, 2);
        feed(&mut model, &mut clock, 0);
        let prob = model
            .forecast()
            .unwrap()
            .ranked
            .iter()
            .find(|(i, _)| *i == slot)
            .unwrap()
            .1;
        (prob, model.scores().scored, model.scores().top1)
    });
    let [negative, control, positive] = variants;
    assert!(
        negative.0 < control.0 && control.0 < positive.0,
        "{variants:?}"
    );
    assert_eq!((negative.1, negative.2), (positive.1, positive.2));
}
