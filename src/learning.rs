//! Opt-in prediction of the next *different* settled allowlisted application.
//! Strings never enter the estimator. Only fixed-size aggregated arrays persist.
use serde::{Deserialize, Serialize};
pub const LIMIT: usize = 12;
const EXPERTS: usize = 5;
const TIME_BANDS: usize = 12; // Six four-hour blocks, weekdays and weekends separate.
const DWELL: f64 = 2.0;
const GAP: f64 = 15. * 60.;
const PANEL_GRACE: f64 = 60.;
type Row = [f32; LIMIT];

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Access {
    names: Vec<String>,
    allowed: bool,
    paused: bool,
}

pub fn parse_names(input: &str) -> Result<Vec<String>, &'static str> {
    let mut names = Vec::new();
    for raw in input.split([',', '，', ';', '；', '\n']) {
        let name = raw.trim().to_lowercase();
        if name.is_empty() {
            continue;
        }
        if name.len() <= 4
            || name.len() > 80
            || !name.ends_with(".exe")
            || name.starts_with('.')
            || name.contains("..")
            || !name
                .chars()
                .all(|c| c.is_alphanumeric() || ['.', '-', '_', ' ', '(', ')'].contains(&c))
            || name == "lumi.exe"
        {
            return Err("只填写程序名，如 code.exe。不要填路径、通配符或 LUMI 本身。");
        }
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if !(2..=LIMIT).contains(&names.len()) {
        return Err("请用逗号分隔 2 至 12 个不同的 .exe 程序名。");
    }
    Ok(names)
}

impl Access {
    pub fn names(&self) -> &[String] {
        &self.names
    }
    pub fn configured(&self) -> bool {
        self.allowed && (2..=LIMIT).contains(&self.names.len())
    }
    pub fn active(&self) -> bool {
        self.configured() && !self.paused
    }
    fn valid(&self) -> bool {
        if !self.allowed {
            return self.names.is_empty();
        }
        parse_names(&self.names.join(",")).is_ok_and(|names| names == self.names)
    }
}

/// Reliability of the frozen top choice in a probability range.
/// This never contains the source, destination or time of any example.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Reliability {
    pub trials: u64,
    pub hits: u64,
    pub confidence_sum: f64,
}
impl Reliability {
    pub fn rates(&self) -> Option<(f64, f64)> {
        if self.trials == 0 {
            return None;
        }
        Some((
            self.confidence_sum / self.trials as f64,
            self.hits as f64 / self.trials as f64,
        ))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Scores {
    pub events: u64,
    pub switches: u64,
    pub scored: u64,
    pub top1: u64,
    pub top3: u64,
    pub baseline: u64,
    pub log_loss_sum: f64,
    pub recent: [bool; 30],
    pub votes: u64,
    pub reliability: [Reliability; 5],
}
impl Scores {
    /// Results in display order, oldest on the left. Never return unused
    /// slots in the ring as if they were missed predictions.
    pub fn recent_results(&self) -> impl Iterator<Item = bool> + '_ {
        let count = self.scored.min(30) as usize;
        let offset = (self.scored % 30) as usize;
        (0..count).map(move |i| self.recent[(offset + 30 - count + i) % 30])
    }
    pub fn mean_log_loss(&self) -> Option<f64> {
        if self.scored == 0 {
            None
        } else {
            Some(self.log_loss_sum / self.scored as f64)
        }
    }
    pub fn calibration_error(&self) -> Option<f64> {
        let mut counts = 0u64;
        let mut diff = 0.;
        for bucket in &self.reliability {
            if let Some((said, actual)) = bucket.rates() {
                diff += (said - actual).abs() * bucket.trials as f64;
                counts += bucket.trials;
            }
        }
        if counts == 0 {
            None
        } else {
            Some(diff / counts as f64)
        }
    }
    pub fn accuracy(&self, n: u64) -> Option<f64> {
        if self.scored == 0 {
            None
        } else {
            Some(100. * n as f64 / self.scored as f64)
        }
    }
    pub fn recent_count(&self) -> (usize, usize) {
        let n = self.scored.min(30) as usize;
        (self.recent[..n].iter().filter(|&&b| b).count(), n)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Counts {
    all: Row,
    fresh: Row,
    clock: [Row; TIME_BANDS],
    first: [Row; LIMIT],
    second: Vec<Row>,
    corrections: [Row; LIMIT],
    weight: [f32; EXPERTS],
    // Only explicit "more company" / "quiet" choices are counted.
    attention: [[u32; 2]; TIME_BANDS],
    // A nested subset of each time-band count, never an additional vote.
    by_slot: [[[u32; 2]; LIMIT]; TIME_BANDS],
}
impl Default for Counts {
    fn default() -> Self {
        Self {
            all: [0.; LIMIT],
            fresh: [0.; LIMIT],
            clock: [[0.; LIMIT]; TIME_BANDS],
            first: [[0.; LIMIT]; LIMIT],
            second: vec![[0.; LIMIT]; LIMIT * LIMIT],
            corrections: [[0.; LIMIT]; LIMIT],
            weight: [0.12, 0.11, 0.15, 0.39, 0.23],
            attention: [[0; 2]; TIME_BANDS],
            by_slot: [[[0; 2]; LIMIT]; TIME_BANDS],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Forecast {
    pub ranked: Vec<(usize, f32)>,
    pub baseline: usize,
    pub support: u32,
    pub voted: bool,
    source: usize,
    experts: [Row; EXPERTS],
}
#[derive(Default, Clone, Debug)]
struct Session {
    previous: Option<usize>,
    current: Option<usize>,
    candidate: Option<(usize, f64)>,
    since: f64,
    last_poll: Option<f64>,
    inspecting: bool,
    pending: Option<Forecast>,
}
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Learning {
    access: Access,
    counts: Counts,
    scores: Scores,
    #[serde(skip)]
    session: Session,
}

pub fn band(hour: u8, weekend: bool) -> usize {
    (hour.min(23) / 4) as usize + if weekend { 6 } else { 0 }
}
pub fn band_label(b: usize) -> String {
    let h = b % 6 * 4;
    format!(
        "{} {:02}–{:02} 时",
        if b < 6 { "工作日" } else { "周末" },
        h,
        h + 4
    )
}

fn smoothed(row: &Row, prior: &Row, n: usize, current: usize, mass: f32) -> Row {
    let sum = row[..n].iter().sum::<f32>() - row[current];
    let mut out = [0.; LIMIT];
    for j in 0..n {
        if j != current {
            out[j] = (row[j] + mass * prior[j]) / (sum.max(0.) + mass);
        }
    }
    out
}
fn ranked(row: &Row, n: usize, current: usize) -> Vec<(usize, f32)> {
    let mut v: Vec<_> = (0..n)
        .filter(|&j| j != current)
        .map(|j| (j, row[j]))
        .collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}
impl Learning {
    pub fn access(&self) -> &Access {
        &self.access
    }
    pub fn scores(&self) -> &Scores {
        &self.scores
    }
    pub fn forecast(&self) -> Option<&Forecast> {
        self.session.pending.as_ref()
    }
    pub fn current(&self) -> Option<usize> {
        self.session.current
    }
    pub fn weights(&self) -> [f32; EXPERTS] {
        self.counts.weight
    }
    pub fn normalize(&mut self) {
        let scores = &self.scores;
        let c = &self.counts;
        let counts_valid = std::iter::once(&c.all)
            .chain(std::iter::once(&c.fresh))
            .chain(&c.first)
            .chain(&c.second)
            .chain(&c.clock)
            .flatten()
            .all(|&v| (0. ..=1.0e7).contains(&v));
        if !self.access.valid()
            || !self.access.configured()
            || self.counts.second.len() != LIMIT * LIMIT
            || scores.scored > scores.switches
            || scores.switches > scores.events
            || scores.top1 > scores.scored
            || scores.top3 > scores.scored
            || scores.baseline > scores.scored
            || scores.top1 > scores.top3
            || scores.votes > scores.events
            || scores.reliability.iter().any(|r| {
                r.hits > r.trials
                    || r.trials > scores.scored
                    || !(0. ..=r.trials as f64 + 0.0001).contains(&r.confidence_sum)
            })
            || scores.events > 1_000_000_000_000
            || !scores.log_loss_sum.is_finite()
            || scores.log_loss_sum < 0.
            || !counts_valid
            || !c
                .corrections
                .iter()
                .flatten()
                .all(|v| (-2. ..=1.1).contains(v))
            || (c.weight.iter().sum::<f32>() - 1.).abs() > 0.01
            || !self.counts.weight.iter().all(|n| n.is_finite() && *n >= 0.)
        {
            self.forget();
        }
        self.disconnect();
    }
    /// Called only by the affirmative consent action after showing the exact list.
    pub fn authorize(&mut self, input: &str) -> Result<(), &'static str> {
        let names = parse_names(input)?;
        if self.access.names != names {
            self.forget();
        }
        self.access = Access {
            names,
            allowed: true,
            paused: false,
        };
        self.disconnect();
        Ok(())
    }
    pub fn pause(&mut self) {
        self.access.paused = true;
        self.disconnect();
    }
    pub fn disconnect(&mut self) {
        self.session = Session::default();
    }
    pub fn forget(&mut self) {
        *self = Self::default();
    }
    pub fn attention(&self, b: usize) -> (u32, u32) {
        if !self.access.active() {
            return (0, 0);
        }
        let [no, yes] = self.counts.attention[b % TIME_BANDS];
        (yes, no)
    }
    pub fn preference(&self, b: usize) -> f32 {
        let (yes, no) = self.attention(b);
        let (y, n) = self.slot_attention(b);
        // A prior from the *other* votes in the same time band. Feedback
        // for this application is never counted a second time.
        let other_y = yes.saturating_sub(y) as f32;
        let other_n = no.saturating_sub(n) as f32;
        let prior = (other_y + 1.5) / (other_y + other_n + 3.);
        (y as f32 + 3. * prior) / (y as f32 + n as f32 + 3.)
    }
    pub fn slot_attention(&self, b: usize) -> (u32, u32) {
        if !self.access.active() {
            return (0, 0);
        }
        self.current()
            .map(|i| {
                let [n, y] = self.counts.by_slot[b % TIME_BANDS][i];
                (y, n)
            })
            .unwrap_or_default()
    }
    pub fn feedback(&mut self, b: usize, welcome: bool) {
        if !self.access.active() {
            return;
        }
        let v = &mut self.counts.attention[b % TIME_BANDS][welcome as usize];
        *v = v.saturating_add(1);
        if let Some(i) = self.current() {
            let v = &mut self.counts.by_slot[b % TIME_BANDS][i][welcome as usize];
            *v = v.saturating_add(1);
        }
    }
    /// Visiting LUMI is a short, explicit intermission, never an app visit.
    /// Drop unfinished dwell candidates and time out a stale inspection.
    pub fn inspect(&mut self, now: f64) {
        if !self.access.active() {
            return;
        }
        if self
            .session
            .last_poll
            .is_some_and(|t| now < t || now - t > PANEL_GRACE)
        {
            self.disconnect();
        } else {
            self.session.candidate = None;
            self.session.inspecting = true;
        }
    }
    /// Manual correction is a soft prior for future predictions. The displayed
    /// guess stays frozen and never becomes a hit just because of a vote.
    pub fn vote(&mut self, useful: bool) -> bool {
        if !self.access.active() {
            return false;
        }
        let Some(f) = &mut self.session.pending else {
            return false;
        };
        if f.voted {
            return false;
        }
        let j = f.ranked[0].0;
        let bias = &mut self.counts.corrections[f.source][j];
        *bias = (*bias + if useful { 0.28 } else { -0.72 }).clamp(-2., 1.1);
        f.voted = true;
        self.scores.votes += 1;
        true
    }
    /// The source closure executes *inside* the consent gate. It returns
    /// only a matched slot. A non-match is a hard session boundary.
    pub fn poll(
        &mut self,
        now: f64,
        b: usize,
        source: impl FnOnce(&[String]) -> Option<usize>,
    ) -> bool {
        if !self.access.active() {
            return false;
        }
        let n = self.access.names.len();
        let Some(slot) = source(&self.access.names).filter(|&k| k < n) else {
            self.disconnect();
            return false;
        };
        let tolerance = if self.session.inspecting {
            PANEL_GRACE
        } else {
            10.
        };
        if self
            .session
            .last_poll
            .is_some_and(|t| now < t || now - t > tolerance)
        {
            self.disconnect();
        }
        self.session.inspecting = false;
        if self.session.current.is_some() && now - self.session.since > GAP {
            // A long focus session should not generate a new "visit" every
            // 15 minutes. Only the following app starts another sequence.
            if self.session.current == Some(slot) {
                self.session.previous = None;
                self.session.pending = None;
            } else {
                self.disconnect();
            }
        }
        self.session.last_poll = Some(now);
        if Some(slot) == self.session.current {
            self.session.candidate = None;
            return false;
        }
        match self.session.candidate {
            Some((i, t)) if i == slot && now - t >= DWELL => {
                self.observe(slot, b % TIME_BANDS, now);
                true
            }
            Some((i, _)) if i == slot => false,
            _ => {
                self.session.candidate = Some((slot, now));
                false
            }
        }
    }
    fn observe(&mut self, next: usize, b: usize, now: f64) {
        self.scores.events += 1;
        // Predict -> observe -> score -> learn. Never let a destination vote for itself.
        if let Some(f) = self.session.pending.take() {
            let r = &mut self.scores;
            let hit = f.ranked[0].0 == next;
            let confidence = f.ranked[0].1.clamp(0., 1.) as f64;
            let check = &mut r.reliability[((confidence * 5.) as usize).min(4)];
            check.trials += 1;
            check.hits += hit as u64;
            check.confidence_sum += confidence;
            r.recent[(r.scored % 30) as usize] = hit;
            r.scored += 1;
            r.top1 += hit as u64;
            r.top3 += f.ranked.iter().take(3).any(|x| x.0 == next) as u64;
            r.baseline += (f.baseline == next) as u64;
            let likelihood = f
                .ranked
                .iter()
                .find(|(j, _)| *j == next)
                .map(|x| x.1)
                .unwrap_or(0.);
            r.log_loss_sum -= (likelihood.max(0.00001) as f64).ln();
            let mut sum = 0.;
            for (w, row) in self.counts.weight.iter_mut().zip(&f.experts) {
                *w *= row[next].max(0.001).powf(0.36);
                sum += *w;
            }
            for w in &mut self.counts.weight {
                *w = 0.96 * *w / sum.max(0.00001) + 0.04 / EXPERTS as f32;
            }
        }
        let c = &mut self.counts;
        if let Some(i) = self.session.current {
            self.scores.switches += 1;
            c.first[i][next] += 1.;
            if let Some(k) = self.session.previous {
                c.second[k * LIMIT + i][next] += 1.;
            }
            for x in &mut c.corrections[i] {
                *x *= 0.93;
            }
        }
        if self.scores.events % 128 == 0 {
            for row in std::iter::once(&mut c.all)
                .chain(c.clock.iter_mut())
                .chain(c.first.iter_mut())
                .chain(c.second.iter_mut())
            {
                for value in row.iter_mut() {
                    *value *= 0.94;
                }
            }
        }
        for v in &mut c.fresh {
            *v *= 0.93;
        }
        c.fresh[next] += 1.;
        c.all[next] += 1.;
        c.clock[b][next] += 1.;
        self.session.previous = self.session.current;
        self.session.current = Some(next);
        self.session.since = now;
        self.session.candidate = None;
        self.session.pending = self.predict(next, b);
    }

    fn predict(&self, i: usize, b: usize) -> Option<Forecast> {
        let n = self.access.names.len();
        if self.scores.switches < 4 || self.counts.all[..n].iter().filter(|&&v| v > 0.0).count() < 2
        {
            return None;
        }
        let c = &self.counts;
        let base = [1. / (n - 1) as f32; LIMIT];
        let freq = smoothed(&c.all, &base, n, i, 1.5);
        let recent = smoothed(&c.fresh, &freq, n, i, 2.);
        let clock = smoothed(&c.clock[b], &freq, n, i, 3.5);
        let markov = smoothed(&c.first[i], &freq, n, i, 1.9);
        let second = if let Some(k) = self.session.previous {
            smoothed(&c.second[k * LIMIT + i], &markov, n, i, 1.2)
        } else {
            markov
        };
        let experts = [freq, recent, clock, markov, second];
        let mut row = [0.; LIMIT];
        let mut total = 0.;
        for (j, value) in row[..n].iter_mut().enumerate() {
            *value = experts
                .iter()
                .zip(c.weight)
                .map(|(row, w)| w * row[j])
                .sum::<f32>()
                * c.corrections[i][j].exp();
            total += *value;
        }
        for v in &mut row[..n] {
            *v /= total.max(0.00001);
        }
        Some(Forecast {
            ranked: ranked(&row, n, i),
            baseline: ranked(&freq, n, i)[0].0,
            source: i,
            experts,
            voted: false,
            support: c.first[i].iter().sum::<f32>().round() as u32,
        })
    }
}
