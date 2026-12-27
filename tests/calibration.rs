use lumi::learning::Learning;
use std::collections::VecDeque;

#[test]
fn calibration_is_built_from_frozen_scores_and_recent_results_are_chronological() {
    let mut l = Learning::default();
    l.authorize("a.exe,b.exe,c.exe,d.exe,e.exe,f.exe").unwrap();
    assert_eq!(l.scores().mean_log_loss(), None);
    assert_eq!(l.scores().calibration_error(), None);
    let mut ring = VecDeque::new();
    let mut slots = [(0_u64, 0_u64, 0_f64); 5];
    let mut log_loss = 0.;
    let mut prev = 5;
    for n in 0..800 {
        let next = (prev + if n % 4 == 2 { 4 } else { 1 }) % 6;
        if let Some(f) = l.forecast() {
            let (i, score) = f.ranked[0];
            let hit = next == i;
            let slot = ((f64::from(score) * 5.) as usize).min(4);
            let entry = &mut slots[slot];
            entry.0 += 1;
            entry.1 += hit as u64;
            entry.2 += f64::from(score);
            log_loss -= f64::from(
                f.ranked
                    .iter()
                    .find(|p| p.0 == next)
                    .unwrap()
                    .1
                    .max(0.00001),
            )
            .ln();
            if ring.len() == 30 {
                ring.pop_front();
            }
            ring.push_back(hit);
            if n % 9 == 0 {
                assert!(l.vote(false));
            }
        }
        for t in 0..3 {
            l.poll((n * 3 + t) as f64, 3, |_| Some(next));
        }
        assert!(l.scores().recent_results().eq(ring.iter().copied()));
        prev = next;
    }
    let s = l.scores();
    for (i, bin) in s.reliability.iter().enumerate() {
        assert_eq!((bin.trials, bin.hits, bin.confidence_sum), slots[i]);
    }
    let error = slots
        .iter()
        .map(|(_, hits, confidence)| (*hits as f64 - confidence).abs())
        .sum::<f64>()
        / s.scored as f64;
    assert!((s.calibration_error().unwrap() - error).abs() < 1e-8);
    assert_eq!(s.mean_log_loss().unwrap(), log_loss / s.scored as f64);
    assert_eq!(s.reliability.iter().map(|b| b.hits).sum::<u64>(), s.top1);
    l.forget();
    assert_eq!(l.scores().recent_results().count(), 0);
    assert_eq!(l.scores().mean_log_loss(), None);
}
