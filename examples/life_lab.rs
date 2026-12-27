//! Thirty simulated days. No real clock, files, GUI, input, process lookup
//! or model service. The normal world, life, star map and archive code runs.
use lumi::{
    habitat::{Environment, World},
    journal::Journal,
    motion::Act,
};

const DAYS: usize = 30;
const TICKS_PER_HOUR: usize = 7200;

#[derive(Clone, Copy)]
struct Schedule {
    name: &'static str,
    per_day: usize,
    restart: bool,
    quiet: bool,
    play: bool,
}

fn run(s: Schedule) {
    let mut env = Environment {
        quiet: s.quiet,
        ..Default::default()
    };
    let mut journal = Journal::default();
    let mut world = World::new(env, 71);
    let mut first_all = None;
    let mut first_max = None;
    let mut daily_min = u32::MAX;
    let mut daily_max = 0;
    let mut moving = [0usize; 2];
    let mut sleeping = [0usize; 2];
    let mut total = [0usize; 2];
    let mut stored = [0usize; DAYS];
    let mut first_week_light = 0;
    for (day, bytes) in stored.iter_mut().enumerate() {
        if day > 0 && s.restart {
            world = World::new(env, 71 + day as u32);
        }
        let mut actions = 0_u32;
        for step in 0..s.per_day * TICKS_PER_HOUR {
            let hour = (step / TICKS_PER_HOUR + 9) % 24;
            env.night = !(6..22).contains(&hour);
            // Eight explicit interactions per eight-hour day. Count only
            // actual recognitions, not requests blocked by falling or drag.
            if s.play && step % TICKS_PER_HOUR == 140 {
                let action = [Act::Pet, Act::Hunt, Act::Snack, Act::Study]
                    [(step / TICKS_PER_HOUR + day) % 4];
                world.interact(&mut journal.life, action);
            }
            world.tick(&mut journal.life, env, 0.5);
            let life = &journal.life;
            let act = world.act();
            let slot = usize::from(env.night);
            total[slot] += 1;
            sleeping[slot] += usize::from(act == Act::Sleep);
            moving[slot] += usize::from(matches!(act, Act::Walk | Act::Air | Act::Hunt));
            actions |= 1 << act as u32;
            let (left, right) = env.bounds();
            assert!((left..=right).contains(&world.x));
            assert!((env.ceiling()..=env.area.bottom).contains(&world.y));
            assert!(world.mind.log.len() <= 9);
            assert!(world.signal(life, env).time.is_finite());
            for v in [
                life.energy,
                life.joy,
                life.curiosity,
                life.affection,
                life.boldness,
            ] {
                assert!((0.0..=1.0).contains(&v));
            }
            if first_all.is_none() && life.atlas.total(life.light) == 8 {
                first_all = Some(life.awake_seconds / 3600.);
            }
            if first_max.is_none() && life.stage() == 5 {
                first_max = Some(life.awake_seconds / 3600.);
            }
        }
        daily_min = daily_min.min(actions.count_ones());
        daily_max = daily_max.max(actions.count_ones());
        if day == 6 {
            first_week_light = journal.life.light;
        }
        let serialized = serde_json::to_vec(&journal).unwrap();
        *bytes = serialized.len();
        let restored = Journal::decode(&serialized).unwrap();
        assert_eq!(restored.life.light, journal.life.light);
        assert_eq!(restored.life.awake_seconds, journal.life.awake_seconds);
        assert_eq!(
            restored.life.atlas.total(restored.life.light),
            journal.life.atlas.total(journal.life.light)
        );
        assert!(!restored.learning.access().active());
        assert_eq!(restored.learning.scores().events, 0);
        assert!(restored.notes.items().is_empty());
        if s.restart {
            journal = restored;
        }
    }
    let ratio = |values: [usize; 2], slot: usize| {
        if total[slot] == 0 {
            return String::from("-");
        }
        format!("{:.2}%", 100. * values[slot] as f64 / total[slot] as f64)
    };
    let hours = |h: Option<f64>| h.map_or_else(|| String::from("-"), |n| format!("{n:.2}"));
    println!(
        "{}  {}h  actions/day {}..{}  first8={}h lastStage={}h light day7/30 {}/{}",
        s.name,
        DAYS * s.per_day,
        daily_min,
        daily_max,
        hours(first_all),
        hours(first_max),
        first_week_light,
        journal.life.light
    );
    println!(
        "  day/night asleep {}/{} moving {}/{}  JSON bytes day1/day30/max {}/{}/{}  affection {:.3} boldness {:.3}",
        ratio(sleeping, 0),
        ratio(sleeping, 1),
        ratio(moving, 0),
        ratio(moving, 1),
        stored[0],
        stored[DAYS - 1],
        stored.iter().max().unwrap(),
        journal.life.affection,
        journal.life.boldness
    );
    assert_eq!(journal.life.awake_seconds, (DAYS * s.per_day * 3600) as f64);
    if s.quiet {
        assert_eq!(moving, [0, 0]);
    } else {
        assert!(daily_min >= 10);
    }
    if !s.restart {
        assert!(sleeping[1] * total[0] > sleeping[0] * total[1]);
    }
}

fn main() {
    let daily = Schedule {
        name: "daily",
        per_day: 8,
        restart: true,
        quiet: false,
        play: false,
    };
    println!("Synthetic operation only. dt=0.5 s, same life logic as the desktop build.");
    run(daily);
    run(Schedule {
        name: "quiet",
        quiet: true,
        ..daily
    });
    run(Schedule {
        name: "interactive",
        play: true,
        ..daily
    });
    run(Schedule {
        name: "continuous",
        per_day: 24,
        restart: false,
        ..daily
    });
}
