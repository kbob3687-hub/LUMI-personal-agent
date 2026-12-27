use lumi::learning::Learning;

fn observe(l: &mut Learning, t: &mut f64, i: usize) {
    for _ in 0..3 {
        *t += 1.;
        l.poll(*t, 2, |_| Some(i));
    }
}
fn configured() -> Learning {
    let mut l = Learning::default();
    l.authorize("a.exe,b.exe,c.exe,d.exe,e.exe").unwrap();
    l
}

#[test]
fn a_two_hour_focus_block_only_counts_once_and_cannot_bridge_an_old_forecast() {
    let mut l = configured();
    let mut t = 0.;
    for i in 0..6 {
        observe(&mut l, &mut t, i % 5);
    }
    assert!(l.forecast().is_some());
    let before = l.scores().clone();
    for _ in 0..2400 {
        observe(&mut l, &mut t, 0);
    }
    assert_eq!(l.scores().events, before.events);
    assert!(l.forecast().is_none());
    assert_eq!(l.current(), Some(0));
    observe(&mut l, &mut t, 1);
    assert_eq!(l.scores().events, before.events + 1);
    assert_eq!(l.scores().scored, before.scored);
    assert_eq!(l.scores().switches, before.switches);
}

#[test]
fn reading_the_book_preserves_a_frozen_guess_briefly_and_cannot_fake_dwell() {
    let mut l = configured();
    let mut t = 0.;
    for i in 0..5 {
        observe(&mut l, &mut t, i);
    }
    let frozen = l.forecast().unwrap().ranked.clone();
    l.poll(t + 1., 2, |_| Some(1));
    l.inspect(t + 3.);
    l.inspect(t + 30.);
    assert!(l.vote(true));
    assert_eq!(l.forecast().unwrap().ranked, frozen);
    assert!(!l.poll(t + 31., 2, |_| Some(1)));
    assert_eq!(l.scores().scored, 0);
    assert!(l.poll(t + 33., 2, |_| Some(1)));
    assert_eq!(l.scores().scored, 1);
    l.inspect(t + 95.);
    assert!(l.forecast().is_none() && l.current().is_none());
    assert!(!l.vote(true));
}

#[test]
fn explicit_feedback_can_favor_quiet_in_one_slot_and_company_in_another() {
    let mut l = configured();
    let mut t = 0.;
    observe(&mut l, &mut t, 0);
    for _ in 0..6 {
        l.feedback(2, false);
    }
    assert!(l.preference(2) < 0.25);
    observe(&mut l, &mut t, 1);
    for _ in 0..6 {
        l.feedback(2, true);
    }
    assert!(l.preference(2) > 0.68);
    assert_eq!(l.preference(8), 0.5);
    assert_eq!(l.slot_attention(2), (6, 0));
    assert_eq!(l.attention(2), (6, 6));
    observe(&mut l, &mut t, 0);
    assert!(l.preference(2) < 0.32);
    l.pause();
    assert_eq!(l.preference(2), 0.5);
    l.forget();
    l.authorize("a.exe,b.exe,c.exe").unwrap();
    observe(&mut l, &mut t, 0);
    assert_eq!(l.attention(2), (0, 0));
    assert_eq!(l.slot_attention(2), (0, 0));
}

#[test]
fn corrupted_estimator_fails_closed() {
    let l = configured();
    for change in ["weight", "corrections", "all"] {
        let mut v = serde_json::to_value(&l).unwrap();
        if change == "corrections" {
            v["counts"][change][0][0] = (-1e7).into();
        } else {
            v["counts"][change][0] = (-3).into();
        }
        let mut invalid: Learning = serde_json::from_value(v).unwrap();
        invalid.normalize();
        assert!(!invalid.access().configured());
        assert!(!invalid.poll(0., 1, |_| panic!(
            "consent should not survive invalid state"
        )));
    }
}
