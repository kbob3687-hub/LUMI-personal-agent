//! How does the same simulated desktop differ after consenting to learning
//! and giving different feedback? No OS interaction, app identity or wall time.
use lumi::{
    bubbles::{Voice, duration},
    habitat::{Environment, World},
    journal::Journal,
    learning::band,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Setting {
    Default,
    More,
    Less,
    Focus,
    Quiet,
    Paused,
}
#[derive(Default)]
struct ResultRow {
    phrases: usize,
    moving: usize,
    ticks: usize,
    welcome: f32,
    samples: usize,
}
const SECONDS: usize = 90 * 60;
const SEEDS: usize = 8;
fn trial(mode: Setting, seed: u32, r: &mut ResultRow) {
    let mut journal = Journal::default();
    let learn = &mut journal.learning;
    let slot = band(9, false);
    if mode != Setting::Default {
        learn.authorize("sun.exe, moon.exe, star.exe").unwrap();
        if matches!(mode, Setting::More | Setting::Less | Setting::Paused) {
            // Deliberate time-band votes, before entering any specific app.
            for _ in 0..4 {
                learn.feedback(slot, mode == Setting::More);
            }
        }
        if mode == Setting::Paused {
            learn.pause();
        }
    }
    let mut env = Environment {
        quiet: mode == Setting::Quiet,
        scale: journal.options.scale(144),
        ..Default::default()
    };
    let mut world = World::new(env, seed);
    let mut voice = Voice::default();
    let mut start = 0.;
    let mut shown_until = 0.;
    let mut last = 0.;
    for tick in 0..SECONDS * 2 {
        let now = tick as f64 * 0.5;
        if tick % 2 == 0 {
            let old = learn.current();
            learn.poll(now, slot, |_| {
                assert!(!matches!(mode, Setting::Paused | Setting::Default));
                Some(if mode == Setting::Focus {
                    0
                } else {
                    tick / 360 % 3
                })
            });
            if learn.current() != old {
                start = now;
            }
        }
        env.welcome = learn.preference(slot);
        env.settled = learn.current().is_some() && now - start >= 360.;
        world.tick(&mut journal.life, env, 0.5);
        if let Some(phrase) = voice.consider(now, world.act(), env, now >= shown_until, false) {
            // This excludes the one-time boot hint and all user replies.
            if now > 5. {
                assert!(now - last >= 360.);
                r.phrases += 1;
                last = now;
            }
            voice.later(now);
            shown_until = now + duration(phrase);
        }
        r.moving += usize::from(world.act().moving());
        r.ticks += 1;
    }
    r.welcome = env.welcome;
    r.samples += learn.scores().events as usize;
}
fn main() {
    use Setting::*;
    println!("Synthetic daytime: 8 seeds x 90 minutes. No user inputs or letter arrivals.");
    println!("Setting      Preference  Ambient mean   Moving time  Visits total");
    let rows = [Default, More, Less, Focus, Quiet, Paused].map(|mode| {
        let mut r = ResultRow::default();
        for seed in 1..=SEEDS {
            trial(mode, 101 * seed as u32, &mut r);
        }
        println!(
            "{:<12} {:>8.3} {:>12.2} {:>13.2}% {:>12}",
            format!("{mode:?}"),
            r.welcome,
            r.phrases as f32 / SEEDS as f32,
            100. * r.moving as f32 / r.ticks as f32,
            r.samples
        );
        r
    });
    assert!(rows[1].phrases > rows[0].phrases && rows[0].phrases > 0);
    assert_eq!(rows[0].samples + rows[5].samples, 0);
    for row in &rows[2..=4] {
        assert_eq!(row.phrases, 0);
    }
    assert_eq!(
        (rows[5].phrases, rows[5].moving),
        (rows[0].phrases, rows[0].moving)
    );
}
