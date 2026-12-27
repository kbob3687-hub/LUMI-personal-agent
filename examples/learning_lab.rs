//! A fully synthetic, reproducible prequential experiment. No desktop APIs.
use lumi::learning::Learning;

fn noise(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}
fn experiment(name: &str, source: impl Fn(usize, usize, &mut u32) -> (usize, usize)) {
    let mut l = Learning::default();
    l.authorize("a.exe,b.exe,c.exe,d.exe,e.exe,f.exe").unwrap();
    let mut seed = 0x51a7_u32;
    let mut previous = 5;
    let mut t = 0.;
    for i in 0..2000 {
        let (slot, band) = source(i, previous, &mut seed);
        assert_ne!(slot, previous);
        previous = slot;
        for _ in 0..3 {
            t += 1.;
            l.poll(t, band, |_| Some(slot));
        }
    }
    let r = l.scores();
    assert_eq!(r.scored, 1995);
    let rate = |n| r.accuracy(n).unwrap();
    println!(
        "{name:20} {:>6}  {:>6.2}%  {:>6.2}%  {:>6.2}%    {:.3}    {:>2}/30",
        r.scored,
        rate(r.top1),
        rate(r.top3),
        rate(r.baseline),
        r.log_loss_sum / r.scored as f64,
        r.recent_count().0
    );
}
fn main() {
    println!("Synthetic data only. Six slots, five possible next apps, no personal observations.");
    println!("Scenario             Scored    Top-1    Top-3   Freq-1    Log loss  Recent");
    experiment("cycle", |i, _, _| (i % 6, 2));
    // From 0 the next app depends on the previous app, not just the current one.
    experiment("second-order", |i, _, _| {
        ([0, 1, 0, 2, 0, 3, 0, 4, 0, 5][i % 10], 2)
    });
    experiment("time context", |i, p, s| {
        let band = (i / 100) % 2;
        let next = if p == 0 {
            1 + band * 2 + noise(s) as usize % 2
        } else {
            0
        };
        (next, band)
    });
    experiment("cycle with 20% noise", |_, p, s| {
        let step = if noise(s) % 5 == 0 {
            2 + noise(s) as usize % 4
        } else {
            1
        };
        ((p + step) % 6, 2)
    });
    experiment("habit reversal", |i, p, _| {
        ((p + if i < 1000 { 1 } else { 5 }) % 6, 2)
    });
    experiment("uniform noise", |_, p, s| {
        ((p + 1 + noise(s) as usize % 5) % 6, 2)
    });
}
