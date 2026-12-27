//! A separate scorekeeper using only public forecasts, synthetic slot IDs and
//! the actual next destination. It never reads an OS application name.
use lumi::{
    journal::Journal,
    learning::{LIMIT, Learning},
};
use std::collections::VecDeque;

#[derive(Default)]
struct Book {
    scored: u64,
    best: u64,
    three: u64,
    baseline: u64,
    recent: VecDeque<bool>,
}
impl Book {
    fn compare(&self, learning: &Learning) {
        let s = learning.scores();
        assert_eq!(
            (s.scored, s.top1, s.top3, s.baseline),
            (self.scored, self.best, self.three, self.baseline)
        );
        assert_eq!(s.recent_results().collect::<VecDeque<_>>(), self.recent);
    }
    fn record(&mut self, learning: &Learning, n: usize, next: usize) {
        if let Some(f) = learning.forecast() {
            assert_eq!(f.ranked.len(), n - 1);
            let mut exists = [false; LIMIT];
            let mut prev = 1.00001;
            let mut sum = 0.;
            for &(idx, p) in &f.ranked {
                assert!(idx < n && !exists[idx] && Some(idx) != learning.current());
                assert!(p > 0. && p <= prev && p.is_finite());
                sum += p;
                prev = p;
                exists[idx] = true;
            }
            assert!((sum - 1.).abs() < 0.0001);
            let rank = 1 + f.ranked.iter().position(|p| p.0 == next).unwrap();
            self.scored += 1;
            self.best += u64::from(rank == 1);
            self.three += u64::from(rank <= 3);
            self.baseline += u64::from(f.baseline == next);
            self.recent.push_back(rank == 1);
            if self.recent.len() > 30 {
                self.recent.pop_front();
            }
        }
    }
}

#[test]
fn live_scores_reconcile_across_list_sizes_pauses_future_votes_and_restarts() {
    let mut seed = 81u32;
    for n in 2..=LIMIT {
        let names = (0..n)
            .map(|k| format!("test{k}.exe"))
            .collect::<Vec<_>>()
            .join(",");
        let mut j = Journal::default();
        j.learning.authorize(&names).unwrap();
        let mut slot = 0;
        let mut book = Book::default();
        for k in 0..4000 {
            let t = k as f64 * 4.;
            let band = k / 237 % 12;
            if k % 97 == 0 {
                assert!(!j.learning.poll(t - 0.25, band, |_| None));
                assert!(j.learning.forecast().is_none());
            }
            if k % 181 == 0 {
                j.learning.pause();
                assert!(!j.learning.poll(t, band, |_| panic!("read while paused")));
                assert!(j.learning.forecast().is_none());
                j.learning.authorize(&names).unwrap();
            }
            if k % 223 == 0 {
                let payload = serde_json::to_vec(&j).unwrap();
                assert!(payload.len() < 65536);
                j = Journal::decode(&payload).unwrap();
                assert!(j.learning.access().active());
                assert!(j.learning.current().is_none() && j.learning.forecast().is_none());
            }
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            slot = (slot + 1 + ((seed >> 8) as usize % (n - 1))) % n;
            let guess = j.learning.forecast().map(|f| f.ranked.clone());
            if k % 17 == 0 && guess.is_some() {
                assert!(j.learning.vote(k % 2 == 0));
                assert!(!j.learning.vote(false));
            }
            for delta in [0., 1.] {
                assert!(!j.learning.poll(t + delta, band, |_| Some(slot)));
                assert_eq!(guess.as_ref(), j.learning.forecast().map(|f| &f.ranked));
                book.compare(&j.learning);
            }
            book.record(&j.learning, n, slot);
            assert!(j.learning.poll(t + 2., band, |_| Some(slot)));
            book.compare(&j.learning);
            assert!(!j.learning.poll(t + 3., band, |_| Some(slot)));
        }
        assert!(book.scored > 3800);
        if n <= 4 {
            assert_eq!(book.three, book.scored);
        }
        if n == 2 {
            assert_eq!(book.best, book.scored);
        }
        j.learning.forget();
        assert_eq!(
            serde_json::to_value(&j.learning).unwrap(),
            serde_json::to_value(Learning::default()).unwrap()
        );
    }
}

#[test]
fn unrelated_activity_does_not_imply_a_transition_or_expose_a_guess() {
    let mut l = Learning::default();
    l.authorize("一个.exe,另一个.exe,third.exe").unwrap();
    for k in 0..7 {
        for n in 0..3 {
            l.poll((k * 3 + n) as f64, 1, |_| Some(k % 3));
        }
    }
    assert!(l.forecast().is_some());
    let switches = l.scores().switches;
    let scored = l.scores().scored;
    for t in 21..1500 {
        l.poll(t as f64, 2, |_| None);
        assert!(l.forecast().is_none() && l.current().is_none());
        assert!(!l.vote(false));
    }
    for t in 1500..1504 {
        l.poll(t as f64, 2, |_| Some(2));
    }
    assert_eq!(l.scores().switches, switches);
    assert_eq!(l.scores().scored, scored);
    assert_eq!(l.current(), Some(2));
}
