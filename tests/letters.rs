//! Simulated clocks only. No journal is opened outside this process.
use lumi::{
    art::{Renderer, postcard},
    chat,
    journal::Journal,
    letters::{LETTERS, Pin, latest},
    life::{Context, Life, Mind},
    motion::{Act, Pose},
};
use std::collections::BTreeSet;

#[test]
fn migration_preserves_the_old_life_and_does_not_backfill_rewards() {
    let mut journal = Journal::default();
    journal.notes.remember("虚构的记忆").unwrap();
    journal.life.awake_seconds = 47.99 * 3600.;
    journal.life.light = 77;
    journal.options.quiet = true;
    let mut payload = serde_json::to_value(&journal).unwrap();
    payload["life"]
        .as_object_mut()
        .unwrap()
        .remove("pin")
        .unwrap();
    let mut updated = Journal::decode(&serde_json::to_vec(&payload).unwrap()).unwrap();
    assert_eq!(updated.life.pin, Pin::Auto);
    assert_eq!(
        updated.life.pin.visible(updated.life.awake_seconds),
        Some(3)
    );
    assert_eq!(updated.notes.items(), journal.notes.items());
    assert!(updated.options.quiet);
    assert!(!updated.learning.access().active());
    updated.life.advance(Act::Lounge, 0.1, false);
    assert_eq!(updated.life.light, 77);
    updated.life.pin = Pin::Keep(1);
    let loaded = Journal::decode(&serde_json::to_vec(&updated).unwrap()).unwrap();
    assert_eq!(loaded.life.pin, Pin::Keep(1));
    for n in [4, 11, 12, 255] {
        updated.life.pin = Pin::Keep(n);
        assert_eq!(
            Journal::decode(&serde_json::to_vec(&updated).unwrap())
                .unwrap()
                .life
                .pin,
            Pin::Auto
        );
    }
}

#[test]
fn story_boundaries_and_pins_do_not_depend_on_real_dates() {
    let mut titles = BTreeSet::new();
    let mut pins = BTreeSet::new();
    assert_eq!(LETTERS[0].hours, 0);
    assert_eq!(Pin::Auto.visible(0.), None);
    assert_eq!(Pin::Keep(0).visible(0.), Some(0));
    assert_eq!(latest(1e10), LETTERS.len() - 1);
    for (i, card) in LETTERS.iter().enumerate() {
        assert!(titles.insert(card.title) && pins.insert(card.pin));
        assert_eq!(card.message.lines().count(), 4);
        assert!(
            card.message
                .lines()
                .all(|line| (1..=19).contains(&line.chars().count()))
        );
        let seconds = f64::from(card.hours) * 3600.;
        assert_eq!(latest(seconds), i);
        assert_eq!(Pin::Plain.visible(seconds), None);
        assert_eq!(Pin::Keep(0).visible(seconds), Some(0));
        if i > 0 {
            assert_eq!(latest(seconds - 0.001), i - 1);
            assert_eq!(Pin::Auto.visible(seconds), Some(i as u8));
            assert_eq!(Pin::Keep(i as u8).visible(seconds - 0.001), None);
            assert!(!Pin::Keep(i as u8).valid(seconds - 0.001));
        }
    }
}

#[test]
fn quiet_time_has_gentle_variety_and_bounded_growth() {
    let mut life = Life {
        awake_seconds: 1799.5,
        ..Default::default()
    };
    life.advance(Act::Lounge, 0.25, false);
    assert_eq!(life.light, 0);
    life.advance(Act::Sleep, 0.25, true);
    assert_eq!(life.light, 1);
    let mut mind = Mind::new(297);
    let mut seen = BTreeSet::new();
    let ctx = Context {
        quiet: true,
        welcome: 1.,
        can_jump: true,
        ..Default::default()
    };
    for n in 0..2000 {
        let action = mind.choose(&life, ctx, f64::from(n) * 18.);
        assert!(matches!(
            action.act,
            Act::Lounge
                | Act::Study
                | Act::Listen
                | Act::Wash
                | Act::Yawn
                | Act::Sleep
                | Act::Stretch
        ));
        seen.insert(action.act.label());
        mind.record(action);
    }
    assert_eq!(seen.len(), 7);
    assert!(mind.planned().is_none());
    let mut focus = Mind::new(297);
    for n in 0..2000 {
        let action = focus.choose(
            &life,
            Context {
                settled: true,
                ..ctx
            },
            f64::from(n) * 18.,
        );
        assert!(matches!(action.act, Act::Lounge | Act::Study));
        focus.record(action);
    }
    assert_eq!(life.light, 1);
}

#[test]
fn offline_reading_has_no_side_effects_or_personal_text() {
    let mut journal = Journal::default();
    journal.notes.remember("私密测试样本").unwrap();
    for card in &LETTERS {
        journal.life.awake_seconds = f64::from(card.hours) * 3600.;
        let before = serde_json::to_vec(&journal).unwrap();
        let answer = chat::offline(&mut journal, "给我读封信", Act::Sit, 17, 0);
        assert_eq!(answer.action, Some(Act::Study));
        assert!(answer.text.contains(card.title));
        assert!(answer.text.contains(&card.message.replace('\n', "")));
        assert!(!answer.text.contains("私密测试样本"));
        assert!(!answer.changed);
        assert_eq!(before, serde_json::to_vec(&journal).unwrap());
    }
}

#[test]
fn each_pin_is_visible_and_reversible_on_the_live_rig() {
    let mut renderer = Renderer::default();
    let base = Pose::default();
    let original = renderer.paint(base, 0.84).clone();
    let mut variants = Vec::new();
    for (i, _) in LETTERS.iter().enumerate() {
        let pinned = renderer.paint(
            Pose {
                pin: Some(i as u8),
                ..base
            },
            0.84,
        );
        let changed = pinned
            .pixels()
            .iter()
            .zip(original.pixels())
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            (40..1500).contains(&changed),
            "pin {i} changed {changed} pixels"
        );
        assert!(!variants.iter().any(|v: &Vec<u8>| v == pinned.data()));
        variants.push(pinned.data().to_vec());
    }
    assert_eq!(renderer.paint(base, 0.84).data(), original.data());
}

#[test]
fn each_printed_scene_is_distinct_and_fills_the_paper() {
    let mut scenes = Vec::new();
    for i in 0..LETTERS.len() {
        let open = postcard::illustration(i, 0.5, true);
        let sealed = postcard::illustration(i, 0.5, false);
        assert_eq!((open.width(), open.height()), (123, 154));
        assert_ne!(open.data(), sealed.data());
        assert!(open.pixels().iter().all(|c| c.alpha() >= 250));
        assert!(!scenes.iter().any(|v: &Vec<u8>| v == open.data()));
        scenes.push(open.data().to_vec());
    }
}
