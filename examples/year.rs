//! Execute a synthetic year from a blank profile without setting the pet's
//! age. No wall clock, application activity, user profile or input is read.
use lumi::{
    art::Renderer,
    habitat::{Area, Environment, Ledge, World},
    journal::Journal,
    letters::{LETTERS, Pin, latest},
    motion::{Act, Animator},
};

const STEPS: usize = 7_200;
const DAYS: usize = 365;

fn main() {
    let mut j = Journal::default();
    let mut seen = 0;
    let mut ticks = 0usize;
    let mut smallest = usize::MAX;
    let mut largest = 0;
    let mut renderer = Renderer::default();
    let mut hours = 0;
    let mut final_size = 0;
    for d in 0..DAYS {
        let duration = 6 + (d * 7 + 2) % 5;
        let x = [0., -1920., 1920., 0.][d % 4];
        j.options.size = ((d / 4) % 4) as u8;
        let mut env = Environment {
            area: Area {
                left: x,
                right: x + 1920.,
                top: 0.,
                bottom: 1032.,
            },
            scale: j.options.scale([96, 120, 144, 192][d % 4]),
            quiet: d % 7 == 5,
            reduced: d % 11 == 0,
            ..Default::default()
        };
        let mut world = World::new(env, 73 + d as u32);
        let mut rig = Animator::new(82 + d as u32);
        for t in 0..duration * STEPS {
            let period = t / STEPS;
            if t % STEPS == 0 {
                let h = (period + 7 + d % 13) % 24;
                env.night = !(6..22).contains(&h);
                env.edge = (period % 3 != 0).then_some(Ledge {
                    id: 2 + d,
                    left: x + 205.,
                    right: x + 1570.,
                    y: 690. + 46. * (period % 4) as f32,
                });
                if !env.quiet && d % 3 == 0 {
                    world.interact(
                        &mut j.life,
                        [Act::Pet, Act::Wash, Act::Study, Act::Hunt, Act::Snack][(d + period) % 5],
                    );
                }
            }
            world.tick(&mut j.life, env, 0.5);
            ticks += 1;
            let life = &j.life;
            let (l, r) = env.bounds();
            assert!(
                (l..=r).contains(&world.x),
                "day {d}, step {t}: x={}",
                world.x
            );
            assert!((env.ceiling()..=env.area.bottom).contains(&world.y));
            assert!(world.mind.log.len() <= 9);
            let current = latest(life.awake_seconds);
            if current >= seen {
                assert_eq!(current, seen);
                let letter = &LETTERS[current];
                let expected = (letter.hours as usize * STEPS).max(1);
                assert_eq!(ticks, expected);
                let signal = world.signal(life, env);
                assert_eq!(signal.pin, (current > 0).then_some(current as u8));
                let frame = rig.frame(signal, 0.1);
                let pixels = renderer.paint(frame, env.scale);
                assert!(pixels.pixels().iter().any(|x| x.alpha() == 255));
                println!(
                    "{:02} {:5} h  session {:3}  step {:8}  pin {:?}",
                    seen + 1,
                    letter.hours,
                    d + 1,
                    ticks,
                    signal.pin
                );
                seen += 1;
            }
        }
        hours += duration;
        let before = serde_json::to_vec(&j).unwrap();
        smallest = smallest.min(before.len());
        largest = largest.max(before.len());
        final_size = before.len();
        j = Journal::decode(&before).unwrap();
        assert_eq!(j.life.awake_seconds, (hours * 3600) as f64);
        assert_eq!(j.life.pin, Pin::Auto);
        assert!(!j.learning.access().configured());
        assert_eq!(j.learning.scores().events, 0);
        assert!(j.notes.items().is_empty());
    }
    assert_eq!(seen, LETTERS.len());
    assert_eq!(
        j.life.atlas.total(j.life.light),
        lumi::atlas::CHAPTERS.len()
    );
    assert_eq!(j.life.stage(), 5);
    assert_eq!(hours, 2920);
    println!(
        "{DAYS} archive round trips, {hours} h, {ticks} ticks, {seen} letters, {} light. JSON min/max/end {smallest}/{largest}/{final_size} bytes.",
        j.life.light
    );
}
