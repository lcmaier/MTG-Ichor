// Fuzz harness — runs N games of Random vs Random to surface panics and edge cases.
//
// Usage: cargo run --bin fuzz_games -- --games 100 --max-turns 200 --verbose
//        cargo run --bin fuzz_games -- --games 10 --dump-events events.log
//        cargo run --bin fuzz_games -- --games 10 --trace traces/ --trace-game 3
//        cargo run --bin fuzz_games -- --seed 12345 --games 1 --verbose
//        cargo run --bin fuzz_games -- --games 200 --threads 1     (serial)
//        cargo run --bin fuzz_games -- --pool stress                (every card)
//        cargo run --bin fuzz_games -- --pool fixtures              (and the fixtures)
//        cargo run --bin fuzz_games -- --require "Cytoshape,Mirrorweave"
//        cargo run --bin fuzz_games -- -r "Opt" -r "Eligeth, Crossroads Augur"
//        cargo run --bin fuzz_games -- -r "Soul Warden" --copies 8   (a heavy board)
//        cargo run --bin fuzz_games -- --no-auto-pay          (CR 605.3a raw)
//        cargo run --bin fuzz_games -- --scenario scenarios/template.scenario
//        cargo run --bin fuzz_games -- --players 4 --deck-size 100 --life 40 --tokens 50
//        cargo run --bin fuzz_games -- --players 4 --deck-size 100 --life 40 --census
//        cargo run --bin fuzz_games -- --players 4 --deck-size 100 --life 40 --observe
//        cargo run --release --bin fuzz_games -- --ladder --threads 1   (the ratchet's boards)
//        cargo run --release --bin fuzz_games -- --ladder --ladder-shape "a wipe" --ladder-rung 6400 --ladder-steps 2
//
// `--require` takes a comma-separated list **and repeats**: the union of every
// flag, deduplicated, in the order given. Repeating is how a card whose name
// contains a comma is named at all.
//
// `--require` is the *coverage* instrument, as `--pool` is the *cost* one. It
// forces one copy of each named card into every deck and reports casts,
// resolutions, the share of games each reached, and whether the board it met
// was a random one. Nothing about the deck is bent toward the required card:
// every deck's mana base can pay for anything (`random_deck`). An empty list
// changes nothing: every RNG draw it adds is guarded, so a `--require` run and
// a timing run come from the same binary without the first perturbing the
// second.
//
// `--copies N` is the *cost* half of the same flag: N copies of each required
// nonland instead of one, so a board heavy in one mechanic can be built by
// anyone who knows the card names. It exists because the reading
// `triggers-architecture.md` Â§11 was waiting for was taken with a throwaway
// build that hard-coded three names, and a reading nobody can re-take is a
// number with a footnote. The default is 1, and `--copies` without
// `--require` requires nothing N times, which is still nothing.
//
// **Read the `resolved` column, not `cast`.** `cast` counts `SpellCast`
// events; `resolved` counts stack departures a spell's *own resolution*
// stamped, which is exact and excludes a counter, a fizzle and an exile off
// the stack alike. Not `cause == Resolved`, which could not do it when the
// column was built: CR 608.2m's move to the graveyard can itself be replaced,
// and a redirect wrote its own cause, so under Leyline of the Void a spell
// that resolved perfectly well left the stack as `Exiled` (13 of 142 casts in
// one 200-game `stress` run, 2026-09-14). A redirect keeps the act since item
// 176 (CR 614.6); the stamp stays, exact by construction. The other
// direction — a resolution with no cast behind it — is checked in every game,
// flag or no flag: see `uncast_resolutions`.
//
// `--pool` picks the card pool. `performance` is the frozen 55 every recorded
// baseline was measured on and is the default, because an A/B against a pool
// that moved is not an A/B; `stress` is every registered card, which is what
// hunts panics and exercises effect interactions. See
// `plans/engineering-practices.md#cards-and-pools`.
//
// `--seed N` is a full reproducibility contract: the same seed replays the same
// games, turn for turn, in any process. Each game's three RNG streams — decks,
// shuffle, AI — are derived from `master_seed + game_num` and nothing else, and
// game `k` does not depend on games before it, so a run that panicked at game
// `k` can be reproduced from its printed per-game seed alone. Anything that
// leaks process state into a decision breaks this (`CLAUDE.md`, determinism).
//
// **That independence is also what makes the worker pool safe.** Every game's
// inputs are a pure function of `master_seed + game_num`, so which worker runs
// which game cannot change an outcome. Results are collected with their index
// and sorted back into game order before anything is printed or aggregated, so
// stdout is byte-identical at any `--threads` value — the acceptance test for
// this harness, with `--threads 1` as the serial reference.
//
// **Everything outside the `=== Timing ===` block is byte-identical across runs
// at one seed.** That is what makes the three-run determinism check in
// `CLAUDE.md` a plain `diff` of two regions, and it is why every
// duration-derived number — including the slowest game's seed, which is chosen
// *by* a duration — lives in that block.
//
// Timing is reported as a mean and a tail. `Time/game` is wall-clock divided by
// games, so it falls as workers are added; `CPU/game` is the mean of each game's
// own measured duration, so it *rises* — 89.8ms alone against 191.5ms with 16
// games in flight (2026-08-24), because the layer walk is allocation-heavy and
// the workers contend for memory bandwidth rather than for cores. The tail is
// there because the mean is the one statistic guaranteed to hide a performance
// cliff; `CPU/turn` is the sharper of the two tails, since the slowest *game*
// is usually just the longest game.
//
// **Which mode to use, measured 2026-08-24 (200 games / seed 12345, 10 runs each):**
//
// - **Coverage — hunting panics and errors — wants threads.** 17.8s -> 2.66s
//   at 16 workers, a 6.7x speedup, and precision does not matter for a
//   pass/fail sweep.
// - **Benchmarking wants `--threads 1`.** Threading inflates run-to-run CV from
//   2.4% to 6.1%, and matching a serial median-of-five would take roughly 32
//   threaded runs. Contention noise is not a fixed offset that cancels in an A/B.
//
// Scaling is sublinear: 8 workers return 5.3x and 16 return 6.7x on an
// 8-core/16-thread machine, and per-game cost inflates from two workers onward.
// Default to physical cores. `codebase-state.md` carries the measured curve.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::panic;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use mtgsim::cards::printings::essence_of_the_wild;
use mtgsim::cards::printings::{blood_artist, glorious_anthem, master_biomancer, sigarda_host_of_herons};
use mtgsim::cards::random_deck::random_deck;
use mtgsim::cards::registry::CardRegistry;
use mtgsim::engine::actions::{ActionContext, GameAction};
use mtgsim::engine::layers::compute_characteristics;
use mtgsim::events::cause::EventCause;
use mtgsim::events::event::GameEvent;
use mtgsim::objects::card_data::CardData;
use mtgsim::oracle::legality::candidate_priority_actions;
use mtgsim::scenario::{Scenario, SetupActions, SetupDriver};
use mtgsim::state::game::{Game, Halt, RandomStreams};
use mtgsim::state::diagnostics::TriggerDispatchWork;
use mtgsim::state::game_config::GameConfig;
use mtgsim::state::game_state::GameState;
use mtgsim::state::trace::{TraceHandle, TraceSink};
use mtgsim::types::card_types::CreatureType;
use mtgsim::types::colors::Color;
use mtgsim::types::effects::{CounterKind, TokenDefinition};
use mtgsim::types::ids::{IdCollection, IdMap, ObjectId, ObjectOrPlayerId, PlayerId};
use mtgsim::types::zones::{Zone, ZoneSet};
use mtgsim::decision::question::{Question, Reask, DecisionOption};
use mtgsim::decision::provider::{DecisionProvider, ClientPreferences};
use mtgsim::autopilot::mana_window_stop::ManaWindowStop;
use mtgsim::autopilot::random::RandomDecisionProvider;

/// CLI arguments (simple manual parsing, no external deps).
struct Args {
    games: usize,
    max_turns: u32,
    verbose: bool,
    /// If set, dump event logs for every game to this file path.
    dump_events: Option<String>,
    /// If set, use this seed for reproducibility.
    seed: Option<u64>,
    /// Worker threads. Defaults to the machine's parallelism; 1 is serial.
    threads: usize,
    /// Which card pool to play.
    pool: CardPool,
    /// Card names every generated deck must contain, and whose casts and
    /// resolutions are counted and reported. Empty by default, and an empty
    /// list must change nothing — see `random_deck`.
    require: Vec<String>,
    /// Copies of each required **nonland** card per deck (`--copies`). 1 by
    /// default, which is the shape every recorded `--require` row was taken at.
    copies: usize,
    /// Stack `autopilot::ManaWindowStop` under the random agent (the default).
    ///
    /// With it, the agent declines CR 601.2g's window once the locked mana
    /// component is covered, so the counters are comparable with every recorded
    /// baseline. Without it the window is CR 605.3a's whole window and the agent
    /// has no stop of its own: `AnyWillDo` never declines while a source is
    /// offered, so it taps out to `WINDOW_ACTIVATION_CAP` on every cast. That is
    /// the A/B's middle arm and not a way to play.
    auto_pay: bool,
    /// `--scenario FILE`: every game starts from this board instead of dealt
    /// decks (`setup-architecture.md` §8), each with the game's seed as the
    /// file's, so a `shuffled` library and the agents differ game to game.
    scenario: Option<Scenario>,
    /// How many players sit at the table — one random deck each, `--players`.
    ///
    /// Two by default, which keeps every earlier phase's output byte identical.
    /// Four is v1's target and the run
    /// `engineering-practices.md#cards-and-pools` keeps a separate table for:
    /// it is where a player leaves the game while it continues (CR 800.4), and
    /// nothing about that board is reachable at two.
    players: usize,
    /// Cards per deck, `--deck-size`. Sixty by default, which is every
    /// recorded table's board and leaves `random_deck`'s RNG stream exactly
    /// where it was.
    ///
    /// **The mana ratio rides along** (`NONLAND_PERCENT`): a hundred is sixty
    /// nonlands and forty lands, so what a bigger deck changes is the game's
    /// length, not what it can cast. With `--life 40` and `--players 4` it is
    /// the Commander-scale board `codebase-state.md` items 69, 138 and 143
    /// measure — four 100-card decks at 40 life — which until this flag was a
    /// source patch nobody could re-run.
    deck_size: usize,
    /// Starting life, `--life`. Twenty by default; forty is Commander's
    /// (CR 903.7), and it changes no RNG draw, only how long a game runs.
    life: i64,
    /// 1/1 Goblin creature tokens each seat starts with, `--tokens`: the token
    /// board the readiness pass reads beside the floors (`spine-phase-audit.md`).
    /// Created after setup, one event per seat, so they are on the
    /// battlefield before the first turn. None by default.
    tokens_per_seat: usize,
    /// Count the decisions that reach the agent, by prompt kind and by the
    /// observation rows the deciding seat sees, and time each band, `--census`:
    /// floor 1's count (`engineering-practices.md#the-floors`). Off by default;
    /// on, it changes no game.
    census: bool,
    /// Build a naive observation for the seat at each decision that reaches
    /// the agent, and time it against the engine, `--observe`: k, floor 1's
    /// unmeasured factor (`plans/references/ai-performance-floors.md`, "The
    /// big picture"). Off by default; on, it changes no game, but its layer
    /// reads share the memo with the engine's, as a harness's would, so the
    /// cost rows move.
    observe: bool,
    /// Attach the trace sink (`state::trace`) to every game and write each
    /// game's JSON lines to `DIR/game-<n>-seed-<seed>.jsonl`, `--trace DIR`.
    /// One file per game rather than one file, so a threaded run's output
    /// does not depend on which worker finished first. Off by default, and
    /// off costs one branch per emit point.
    trace: Option<String>,
    /// With `--trace`, trace only game N (1-based, the number the report
    /// prints), `--trace-game N`.
    trace_game: Option<usize>,
    /// Answer every shortcut a second time with it off and panic where the two
    /// differ, `--audit`: each trigger dispatch with the reference matcher
    /// (`engine::triggers::audit`, `triggers-architecture.md` §4.10), and the
    /// replacement, restriction and cost gates, the control sweep and the
    /// castability fold (`engine::audit`, `plans/elisions.md` §4). Off by
    /// default; on, it changes no counter, and a disagreement is a `PANIC`
    /// line carrying the game's seed.
    audit: bool,
    /// Read what a step costs up [`LADDER_RUNGS`], on each of [`LADDER_SHAPES`],
    /// instead of playing games, `--ladder`: the ratchet's boards
    /// (`engineering-practices.md#the-floors`). `--threads` runs each rung that
    /// many times at once.
    ladder: bool,
    /// One shape of `--ladder`, `--ladder-shape NAME`, a name its table prints.
    ladder_shape: Option<String>,
    /// One rung of `--ladder`, `--ladder-rung N`, in permanents.
    ladder_rung: Option<usize>,
    /// The steps a `--ladder` rung reads, `--ladder-steps N`, for a read that
    /// must do the same work every time. Otherwise as many as fill its time.
    ladder_steps: Option<usize>,
}

/// The pools, and the reason there are several.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CardPool {
    /// The frozen 55. Comparable across phases; the default.
    Performance,
    /// Every registered card. Grows, so its numbers are only comparable to
    /// another run of the same tree.
    Stress,
    /// Every registered card and the castable fixtures, for the checked
    /// sitting, where the checks their builds carry fire. Keeps no table.
    Fixtures,
}

impl CardPool {
    fn name(self) -> &'static str {
        match self {
            CardPool::Performance => "performance",
            CardPool::Stress => "stress",
            CardPool::Fixtures => "fixtures",
        }
    }

    fn registry(self) -> CardRegistry {
        match self {
            CardPool::Performance => CardRegistry::performance_pool(),
            CardPool::Stress => CardRegistry::default_registry(),
            CardPool::Fixtures => CardRegistry::fixture_pool(),
        }
    }
}

fn parse_args() -> Args {
    let args: Vec<String> = std::env::args().collect();
    let mut result = Args {
        games: 100,
        max_turns: 200,
        verbose: false,
        dump_events: None,
        seed: None,
        threads: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1),
        pool: CardPool::Performance,
        require: Vec::new(),
        copies: 1,
        auto_pay: true,
        players: 2,
        deck_size: 60,
        life: 20,
        tokens_per_seat: 0,
        census: false,
        observe: false,
        trace: None,
        trace_game: None,
        audit: false,
        ladder: false,
        ladder_shape: None,
        ladder_rung: None,
        ladder_steps: None,
        scenario: None,
    };

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--games" | "-n" => {
                i += 1;
                if i < args.len() {
                    result.games = args[i].parse().unwrap_or(100);
                }
            }
            "--max-turns" | "-t" => {
                i += 1;
                if i < args.len() {
                    result.max_turns = args[i].parse().unwrap_or(200);
                }
            }
            "--verbose" | "-v" => {
                result.verbose = true;
            }
            "--dump-events" | "-d" => {
                i += 1;
                if i < args.len() {
                    result.dump_events = Some(args[i].clone());
                }
            }
            "--trace" => {
                i += 1;
                if i < args.len() {
                    result.trace = Some(args[i].clone());
                }
            }
            "--trace-game" => {
                i += 1;
                if i < args.len() {
                    result.trace_game = args[i].parse().ok();
                }
            }
            "--seed" | "-s" => {
                i += 1;
                if i < args.len() {
                    result.seed = Some(args[i].parse().unwrap_or(0));
                }
            }
            "--threads" | "-j" => {
                i += 1;
                if i < args.len() {
                    result.threads = args[i].parse().unwrap_or(1).max(1);
                }
            }
            "--require" | "-r" => {
                i += 1;
                if i < args.len() {
                    // Deduplicated, order preserved: a repeated name would produce two report
                    // rows counting the same events and force two copies into the deck. Names
                    // are matched exactly — `registry.create` is case-sensitive, and a near-miss
                    // is fatal below rather than silently required-nothing. Repeatable, so a
                    // name with a comma in it (`--require "Eligeth, Crossroads Augur"`) is said
                    // on its own flag while the comma stays a separator.
                    for n in args[i].split(',').map(|n| n.trim()) {
                        if !n.is_empty() && !result.require.iter().any(|s| s == n) {
                            result.require.push(n.to_string());
                        }
                    }
                }
            }
            "--copies" => {
                i += 1;
                if i < args.len() {
                    result.copies = match args[i].parse::<usize>() {
                        Ok(n) if n >= 1 => n,
                        _ => {
                            eprintln!("--copies wants a number of at least 1, not {:?}", args[i]);
                            std::process::exit(2);
                        }
                    };
                }
            }
            "--pool" | "-p" => {
                i += 1;
                if i < args.len() {
                    result.pool = match args[i].as_str() {
                        "performance" => CardPool::Performance,
                        "stress" => CardPool::Stress,
                        "fixtures" => CardPool::Fixtures,
                        other => {
                            eprintln!("Unknown pool {other:?} — want performance, stress or fixtures");
                            std::process::exit(2);
                        }
                    };
                }
            }
            "--no-auto-pay" => {
                result.auto_pay = false;
            }
            "--audit" => {
                result.audit = true;
            }
            "--census" => {
                result.census = true;
            }
            "--observe" => {
                result.observe = true;
            }
            "--players" => {
                i += 1;
                if i < args.len() {
                    result.players = match args[i].parse::<usize>() {
                        Ok(n) if n >= 2 => n,
                        _ => {
                            eprintln!("--players wants a number of at least 2, not {:?}", args[i]);
                            std::process::exit(2);
                        }
                    };
                }
            }
            "--deck-size" => {
                i += 1;
                if i < args.len() {
                    // A deck shorter than its own land tiers is not a board,
                    // it is a crash in `random_deck`'s arithmetic.
                    result.deck_size = match args[i].parse::<usize>() {
                        Ok(n) if n >= 20 => n,
                        _ => {
                            eprintln!("--deck-size wants a number of at least 20, not {:?}", args[i]);
                            std::process::exit(2);
                        }
                    };
                }
            }
            "--scenario" => {
                i += 1;
                let path = args.get(i).map(String::as_str).unwrap_or_default();
                // Built once here, so a refusal stops the run before any game.
                let text = std::fs::read_to_string(path).map_err(|e| e.to_string());
                let built = text.and_then(|text| {
                    let scenario = Scenario::parse(&text).map_err(|r| r.to_string())?;
                    scenario.build(&CardRegistry::default_registry()).map(|_| scenario).map_err(|r| r.to_string())
                });
                match built {
                    Ok(scenario) => result.scenario = Some(scenario),
                    Err(refusal) => {
                        eprintln!("--scenario {path}: {refusal}");
                        std::process::exit(2);
                    }
                }
            }
            "--life" => {
                i += 1;
                if i < args.len() {
                    result.life = match args[i].parse::<i64>() {
                        Ok(n) if n > 0 => n,
                        _ => {
                            eprintln!("--life wants a positive number, not {:?}", args[i]);
                            std::process::exit(2);
                        }
                    };
                }
            }
            "--ladder" => {
                result.ladder = true;
            }
            "--ladder-shape" => {
                i += 1;
                result.ladder_shape = args.get(i).cloned();
            }
            "--ladder-rung" | "--ladder-steps" => {
                let flag = args[i].as_str();
                i += 1;
                let Some(n) = args.get(i).and_then(|n| n.parse::<usize>().ok()) else {
                    eprintln!("{flag} wants a number");
                    std::process::exit(2);
                };
                *(if flag == "--ladder-rung" { &mut result.ladder_rung } else { &mut result.ladder_steps }) = Some(n);
            }
            "--tokens" => {
                i += 1;
                if i < args.len() {
                    result.tokens_per_seat = match args[i].parse::<usize>() {
                        Ok(n) => n,
                        Err(_) => {
                            eprintln!("--tokens wants a number, not {:?}", args[i]);
                            std::process::exit(2);
                        }
                    };
                }
            }
            _ => {
                eprintln!("Unknown argument: {}", args[i]);
            }
        }
        i += 1;
    }

    result
}

/// Per-game statistics extracted from the event log.
#[derive(Debug, Default)]
struct GameStats {
    spells_cast: u32,
    creatures_died: u32,
    damage_events: u32,
    total_damage: u64,
    lands_played: u32,
    combat_phases_with_attackers: u32,
    life_changes: u32,
    // --- engine work (state/diagnostics.rs), not read off the event log ---
    layer_walks: u64,
    board_walks: u64,
    memo_hits: u64,
    layer_frames: u64,
    dependency_checks: u64,
    replacement_gathers: u64,
    restriction_queries: u64,
    prevention_allocations: u64,
    replacement_prompts: u64,
    max_batch_depth: u64,
    mana_productions: u64,
    decisions: u64,
    priority_decisions: u64,
    actions_reversed: u64,
    triggers_placed: u64,
    trigger_dispatch: TriggerDispatchWork,
    /// `--audit`: dispatches answered twice and the triggers both answers
    /// agreed on. Zero without the flag.
    audited_dispatches: u64,
    audited_triggers: u64,
    /// `--census`: the decisions that reached the agent, by the prompt's kind.
    /// Empty without the flag.
    agent_decisions: BTreeMap<String, u64>,
    /// `--census`: the same decisions by their observation band.
    decision_bands: BTreeMap<usize, DecisionBand>,
    /// `--observe`: what building the observations cost. Zero without the flag.
    observation: ObservationCost,
    /// `--require` reachability: `(name, cast, resolved)`, in the order the
    /// flag listed them. Empty unless the flag is set.
    ///
    /// **Resolved, not cast, is the number that answers the question.** A cast
    /// spell that is countered never runs the engine path the phase built; the
    /// point of this mode is "was the path walked", so both are reported and
    /// the gap between them is itself information. A required land has no
    /// cast; its land drops fill both columns.
    reach: Vec<(String, u32, u32)>,
    /// Copies of each required card across the game's decks, in `reach`'s
    /// order. **The number `reach` has to be read against.** The flag puts
    /// one copy in every deck and the 36 draws can add more, and how many
    /// depends on the pool they came from: 1.7 extra Cytoshapes per deck
    /// when the deck was seeded to its two colors, 0.7 from the whole pool.
    /// A resolution count compared across two pools without this is
    /// counting copies, not reachability — which is how "the halving is the
    /// agent" was first written (`codebase-state.md` 16d).
    copies: Vec<u32>,
    /// `--require` board diversity: a permanent of a color no required card
    /// has entered the battlefield this game. False unless the flag is set.
    ///
    /// **This is what dropping the color seeding bought, and the resolution
    /// count cannot see it.** A forced card that resolves 390 times against
    /// the same color pair has walked its path and met nothing; this says
    /// whether the board it met was the pool's or a hand-picked slice of it.
    met_another_color: bool,
    /// The game ended with a `PlayerWon` — CR 104.2b's win, Laboratory
    /// Maniac's — rather than with every opponent having lost.
    won_by_effect: bool,
    /// Turns that began after the first player left the game. Always 0 at two
    /// seats, where a loss ends the game; at four it is how long a departed
    /// player's permanents stayed on a battlefield the game was still using.
    turns_after_departure: u32,
    /// Permanents owned by a player who has left, still on the battlefield at
    /// the game's end. CR 800.4a removes them the moment the player leaves
    /// (`player_left_the_game`), so this row reads zero and a nonzero is a bug.
    departed_owned_permanents: u32,
}

/// Extract action statistics from raw GameEvents.
///
/// `game`, `watch` and `required_colors` are only read when `--require` named
/// cards: resolving an `ObjectId` to a card name needs the object store, and
/// doing it per event on every run would be a `HashMap` probe the default path
/// does not owe.
fn extract_stats<'a>(
    records: impl Iterator<Item = &'a mtgsim::events::event::EventRecord>,
    game: &mtgsim::state::game_state::GameState,
    watch: &[String],
    required_colors: &std::collections::HashSet<Color>,
) -> GameStats {
    let mut stats = GameStats {
        reach: watch.iter().map(|n| (n.clone(), 0, 0)).collect(),
        ..Default::default()
    };
    // Set at the first `PlayerLost`; the turns after it are the departure row.
    let mut departed = false;

    // Printed name, not the effective one: this asks "did the card the flag
    // named get cast", a question about the card, and a copy effect makes a
    // permanent's effective name something else entirely.
    let named = |id: mtgsim::types::ids::ObjectId| -> Option<&str> {
        game.objects.get(&id).map(|o| o.card_data.name.as_str())
    };
    let bump = |stats: &mut GameStats, name: Option<&str>, cast: bool| {
        let Some(name) = name else { return };
        for row in stats.reach.iter_mut() {
            if row.0 == name {
                if cast { row.1 += 1 } else { row.2 += 1 }
            }
        }
    };

    for record in records {
        // The stamp is read by exactly one arm below; every other one wants the
        // event alone, as this function always has.
        let event = &record.event;
        match event {
            GameEvent::SpellCast { spell, .. } => {
                stats.spells_cast += 1;
                if !watch.is_empty() {
                    bump(&mut stats, named(spell.id), true);
                }
            }

            GameEvent::DamageDealt { amount, .. } => {
                stats.damage_events += 1;
                stats.total_damage += amount;
            }
            GameEvent::LifeChanged { .. } => stats.life_changes += 1,
            GameEvent::AttackersDeclared { attackers } if !attackers.is_empty() => {
                stats.combat_phases_with_attackers += 1;
            }
            GameEvent::PermanentEnteredBattlefield { object, .. } => {
                // ALLOW(printed, as printed): the colors, for the reason `named` reads the
                // printed name: the question is which *cards* the required
                // one met, and a copy's effective color is its donor's.
                if !watch.is_empty() && !stats.met_another_color {
                    let printed = game.objects.get(&object.id).map(|o| &o.card_data.colors);
                    if printed.is_some_and(|cs| cs.iter().any(|c| !required_colors.contains(c))) {
                        stats.met_another_color = true;
                    }
                }
            }
            GameEvent::ZoneChange { departed, from, to, .. } => {
                let (object_id, lki) = (&departed.object().id, departed.lki());
                use mtgsim::types::zones::Zone;
                // CR 608 — a spell finishes resolving by leaving the stack: an instant or
                // sorcery to the graveyard, a permanent spell to the battlefield.
                //
                // **A spell resolved iff its stack departure was caused by resolution's
                // rule or by its own effect** (`resolved_off_the_stack`), which is exact:
                // a counter (CR 701.5) is the countering spell's, a fizzle (CR 608.2b)
                // `TargetsIllegal`'s, an exile off the stack that effect's. The act could
                // not do the job: under Leyline of the Void a resolved sorcery once left as
                // `Stack -> Exile [Exiled]` (13 of Hymn to Tourach's 142 casts in 200
                // `stress` games, 2026-09-14). → `codebase-state.md` "Found by RE-8",
                // item 131.
                if !watch.is_empty() && *from == Zone::Stack && resolved_off_the_stack(record, *object_id) {
                    bump(&mut stats, named(*object_id), false);
                }
                if *from == Zone::Hand && *to == Zone::Battlefield {
                    // This counts land plays (spells go Hand→Stack→Battlefield)
                    stats.lands_played += 1;
                    // A required *land* is played, not cast, so its play is
                    // its `cast` and its arrival its `resolved` — otherwise a
                    // land the flag named reads as never resolved.
                    if !watch.is_empty() {
                        bump(&mut stats, named(*object_id), true);
                        bump(&mut stats, named(*object_id), false);
                    }
                }
                // Deaths, read off the zone change rather than a type-specific event, so a
                // creature killed by a spell counts as one killed by the state-based sweep
                // does. The CR 603.10a frame says what it was.
                if *from == Zone::Battlefield && *to == Zone::Graveyard {
                    let was_creature = lki.as_ref().is_some_and(|f| {
                        f.characteristics().types.contains(&mtgsim::types::card_types::CardType::Creature)
                    });
                    if was_creature {
                        stats.creatures_died += 1;
                    }
                }
            }
            GameEvent::PlayerWon { .. } => stats.won_by_effect = true,
            GameEvent::PlayerLost { .. } => departed = true,
            GameEvent::TurnBegin { .. } if departed => stats.turns_after_departure += 1,
            _ => {}
        }
    }
    stats.departed_owned_permanents = game
        .battlefield
        .keys()
        .filter(|id| game.objects.get(id).is_some_and(|o| !game.in_game(o.owner)))
        .count() as u32;
    stats
}

/// Whether `object` leaving the stack in `record` was the spell resolving: the
/// rule's last step of a resolution (CR 608.2n, 608.3a, 608.3e), or its own
/// effect moving it, which CR 608.2m lets it continue past.
fn resolved_off_the_stack(record: &mtgsim::events::event::EventRecord, object: ObjectId) -> bool {
    use mtgsim::events::cause::{EventCause, GameRule};
    match record.stamp.cause {
        EventCause::Effect { resolution, .. } => resolution.source == object,
        cause => matches!(
            cause,
            EventCause::GameRule(GameRule::SpellResolves | GameRule::PermanentSpellResolves | GameRule::PermanentSpellCantEnter)
        ),
    }
}

/// CR 601.2i — nothing leaves the stack by resolving unless it was cast.
///
/// A spell reaches the stack at CR 601.2a and is announced at 601.2i, so every
/// object that leaves the stack by resolving ([`resolved_off_the_stack`]) has a
/// `SpellCast` behind it; an ability ceases to exist instead and emits no zone
/// change. An
/// object with none was stranded on the stack by a cast that failed after
/// 601.2a and did not rewind (`codebase-state.md` item 16c). Reported the way
/// a panic is, since it is a wrong answer rather than a slow one.
///
/// Counted per object, not remembered per object: a card cast twice (bounced
/// and recast) owes two announcements, and `ObjectId` survives the round trip.
/// The event index rather than the id in the report: this line sits in the
/// region that must be byte-identical across runs, which the index is.
fn uncast_resolutions<'a>(
    records: impl Iterator<Item = &'a mtgsim::events::event::EventRecord>,
    game: &mtgsim::state::game_state::GameState,
) -> Vec<String> {
    let mut casts: IdMap<ObjectId, u32> = IdMap::new();
    let mut violations = Vec::new();
    for (index, record) in records.enumerate() {
        match &record.event {
            GameEvent::SpellCast { spell, .. } => {
                *casts.entry(spell.id).or_insert(0) += 1;
            }
            GameEvent::ZoneChange { departed, from: Zone::Stack, .. }
                if resolved_off_the_stack(record, departed.object().id) =>
            {
                let owed = casts.entry(departed.object().id).or_insert(0);
                if *owed == 0 {
                    let name = game
                        .objects
                        .get(&departed.object().id)
                        .map_or("<unknown>", |o| o.card_data.name.as_str());
                    violations.push(format!("{name} at event {index}"));
                } else {
                    *owed -= 1;
                }
            }
            _ => {}
        }
    }
    violations
}

/// Aggregate statistics across all games.
#[derive(Debug, Default)]
struct AggregateStats {
    total_spells_cast: u64,
    total_creatures_died: u64,
    total_damage_events: u64,
    total_damage: u64,
    total_lands_played: u64,
    total_combat_with_attackers: u64,
    total_life_changes: u64,
    total_layer_walks: u64,
    total_board_walks: u64,
    total_memo_hits: u64,
    total_layer_frames: u64,
    total_dependency_checks: u64,
    total_replacement_gathers: u64,
    total_restriction_queries: u64,
    total_prevention_allocations: u64,
    total_replacement_prompts: u64,
    /// The deepest batch nesting any game reached — a maximum, not a total.
    max_batch_depth: u64,
    total_mana_productions: u64,
    total_decisions: u64,
    total_priority_decisions: u64,
    total_actions_reversed: u64,
    total_triggers_placed: u64,
    games_counted: u64,
    /// `(name, cast, resolved, games_in_which_it_resolved)`.
    reach: Vec<(String, u64, u64, u64)>,
    /// Games in which `GameStats::met_another_color` was set.
    games_met_another_color: u64,
    /// Copies of each required card summed over every deck, in `reach`'s order.
    copies: Vec<u64>,
    /// The two four-player rows — see `GameStats`.
    total_turns_after_departure: u64,
    total_departed_owned_permanents: u64,
    total_audited_dispatches: u64,
    total_audited_triggers: u64,
    total_trigger_dispatch: TriggerDispatchWork,
    /// `--census`'s counts, summed.
    total_agent_decisions: BTreeMap<String, u64>,
    total_decision_bands: BTreeMap<usize, DecisionBand>,
    /// `--observe`'s cost, summed.
    total_observation: ObservationCost,
}

impl AggregateStats {
    fn add(&mut self, game: &GameStats) {
        self.total_turns_after_departure += game.turns_after_departure as u64;
        self.total_departed_owned_permanents += game.departed_owned_permanents as u64;
        self.total_spells_cast += game.spells_cast as u64;
        self.total_creatures_died += game.creatures_died as u64;
        self.total_damage_events += game.damage_events as u64;
        self.total_damage += game.total_damage;
        self.total_lands_played += game.lands_played as u64;
        self.total_combat_with_attackers += game.combat_phases_with_attackers as u64;
        self.total_life_changes += game.life_changes as u64;
        self.total_layer_walks += game.layer_walks;
        self.total_board_walks += game.board_walks;
        self.total_memo_hits += game.memo_hits;
        self.total_layer_frames += game.layer_frames;
        self.total_dependency_checks += game.dependency_checks;
        self.total_replacement_gathers += game.replacement_gathers;
        self.total_restriction_queries += game.restriction_queries;
        self.total_prevention_allocations += game.prevention_allocations;
        self.total_replacement_prompts += game.replacement_prompts;
        self.max_batch_depth = self.max_batch_depth.max(game.max_batch_depth);
        self.total_mana_productions += game.mana_productions;
        self.total_decisions += game.decisions;
        self.total_priority_decisions += game.priority_decisions;
        self.total_actions_reversed += game.actions_reversed;
        self.total_triggers_placed += game.triggers_placed;
        self.total_trigger_dispatch.windows += game.trigger_dispatch.windows;
        self.total_trigger_dispatch.candidates += game.trigger_dispatch.candidates;
        self.total_trigger_dispatch.matches += game.trigger_dispatch.matches;
        self.total_audited_dispatches += game.audited_dispatches;
        self.total_audited_triggers += game.audited_triggers;
        self.total_observation.add(game.observation);
        for (kind, count) in &game.agent_decisions {
            *self.total_agent_decisions.entry(kind.clone()).or_default() += count;
        }
        for (band, read) in &game.decision_bands {
            let total = self.total_decision_bands.entry(*band).or_default();
            total.decisions += read.decisions;
            total.timed += read.timed;
            total.nanos += read.nanos;
        }
        if self.reach.is_empty() {
            self.reach = game.reach.iter().map(|(n, _, _)| (n.clone(), 0, 0, 0)).collect();
        }
        for (i, (_, cast, resolved)) in game.reach.iter().enumerate() {
            if let Some(row) = self.reach.get_mut(i) {
                row.1 += *cast as u64;
                row.2 += *resolved as u64;
                if *resolved > 0 {
                    row.3 += 1;
                }
            }
        }
        if game.met_another_color {
            self.games_met_another_color += 1;
        }
        if self.copies.is_empty() {
            self.copies = vec![0; game.copies.len()];
        }
        for (total, n) in self.copies.iter_mut().zip(&game.copies) {
            *total += *n as u64;
        }
        self.games_counted += 1;
    }

    fn avg(&self, total: u64) -> f64 {
        if self.games_counted == 0 { 0.0 } else { total as f64 / self.games_counted as f64 }
    }
}

/// Append a game's event log to the dump file.
/// Append one game's formatted event log to `path`.
///
/// Called from the serial reporting pass, so blocks land in game order however
/// many workers produced them. Two dumps of the same games diff line for line,
/// ids included: an `ObjectId` is stamped from the game's own counter, so it is
/// the same in every process and at every thread count.
fn dump_event_log(path: &str, game_num: usize, events: &[String]) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("Failed to open event log dump file");

    writeln!(file, "=== Game {} ({} events) ===", game_num + 1, events.len()).ok();
    for (i, event) in events.iter().enumerate() {
        writeln!(file, "  {:>4}: {}", i, event).ok();
    }
    writeln!(file).ok();
}

/// Everything one game produces that the reporting pass needs.
///
/// The point of collecting rather than printing is ordering: workers finish out
/// of order, so nothing is printed or aggregated until every game is back in
/// game order. `event_log` is `None` unless `--dump-events` asked for it — it is
/// the only large field, and formatting one per game and dropping it was
/// wasted work in the serial harness too.
/// One game's timing, kept rather than summed away so the tail can be reported.
///
/// `turns` is `None` for a game that errored or panicked: there is no turn count
/// to divide by, and a crashed game's "cost per turn" would be noise in the one
/// distribution that exists to surface anomalies.
struct GameTiming {
    seed: u64,
    ms: f64,
    turns: Option<u32>,
}

/// Nearest-rank percentile over an ascending slice; `p` is a fraction in `0..=1`.
///
/// Nearest rank rather than interpolation, because at the game counts this
/// harness runs an interpolated p99 would invent precision the sample does not
/// have. The visible consequence: **p99 equals max below 100 games.** At
/// `--games 50`, rank `ceil(0.99 * 50)` is 50 — the last element. Two equal
/// numbers there are not a bug, they are the sample saying it is too small to
/// separate them; `--games 200` is where p99 starts carrying its own signal.
fn percentile(ascending: &[f64], p: f64) -> f64 {
    if ascending.is_empty() {
        return 0.0;
    }
    let rank = ((p * ascending.len() as f64).ceil() as usize).clamp(1, ascending.len());
    ascending[rank - 1]
}

enum GameOutcome {
    Completed {
        result: Option<mtgsim::state::game_state::GameResult>,
        turns: u32,
        stats: GameStats,
        event_log: Option<Vec<String>>,
        /// `uncast_resolutions`' findings. The game still completed and still
        /// counts in every fixture row; this is reported beside it, as an
        /// error is, and fails the run the same way.
        violations: Vec<String>,
    },
    Error {
        message: String,
        event_log: Option<Vec<String>>,
    },
    Panic {
        message: String,
    },
}

/// Which `DecisionProvider` middleware this harness stacks.
///
/// One field per middleware rather than one parameter: the stack grows
/// (priority passing, auto-block, `backlog.md` §2.18's tap solver), and a
/// `bool` each would be a parameter on two signatures and three call sites.
#[derive(Clone, Copy)]
struct MiddlewareConfig {
    /// Stack `autopilot::ManaWindowStop`: decline CR 601.2g's window once the locked
    /// mana component is covered. On by default; `--no-auto-pay` drops it.
    auto_pay: bool,
    /// `--census`: count innermost, under every decorator that answers.
    census: bool,
    /// `--observe`: build an observation there too.
    observe: bool,
}

/// `--census`'s count for one game: the decisions that reach the agent, by
/// the prompt's kind and by what the deciding seat sees.
#[derive(Default)]
struct AgentCensus {
    kinds: RefCell<BTreeMap<String, u64>>,
    bands: RefCell<BTreeMap<usize, DecisionBand>>,
    last_decision: std::cell::Cell<Option<Instant>>,
}

/// The decisions made on boards of one size, and the engine's time since the
/// decision before each. A game's first has no decision before it.
#[derive(Debug, Default, Clone, Copy)]
struct DecisionBand {
    decisions: u64,
    timed: u64,
    nanos: u64,
}

/// How wide a band of observation rows is, centered on a multiple of itself:
/// band 128 is 112 to 143 rows.
const BAND_ROWS: usize = 32;

/// The rows [`Observer`] builds for `seat`, counted without building them.
fn observation_rows(game: &GameState, seat: PlayerId) -> usize {
    let graveyards: usize = game.players.iter().map(|player| player.graveyard.len()).sum();
    let hand = game.players.get(seat).map_or(0, |player| player.hand.len());
    game.battlefield.len() + game.stack.len() + game.exile.len() + game.command.len() + graveyards + hand + game.players.len()
}

impl AgentCensus {
    fn count(&self, game: &GameState, seat: PlayerId, question: &Question) {
        let arrived = Instant::now();
        let kind = format!("{:?}", question);
        let name = kind.split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default();
        *self.kinds.borrow_mut().entry(name.to_string()).or_default() += 1;
        let centered = (observation_rows(game, seat) + BAND_ROWS / 2) / BAND_ROWS * BAND_ROWS;
        let mut bands = self.bands.borrow_mut();
        let band = bands.entry(centered).or_default();
        band.decisions += 1;
        if let Some(last) = self.last_decision.get() {
            band.timed += 1;
            band.nanos += (arrived - last).as_nanos() as u64;
        }
        self.last_decision.set(Some(Instant::now()));
    }
}

/// What building `--observe`'s observations cost over a game or a run.
#[derive(Debug, Default, Clone, Copy)]
struct ObservationCost {
    observations: u64,
    rows: u64,
    nanos: u64,
}

impl ObservationCost {
    fn add(&mut self, other: ObservationCost) {
        self.observations += other.observations;
        self.rows += other.rows;
        self.nanos += other.nanos;
    }
}

/// One row of an observation: an object, a card in the seat's hand, or a
/// player, as fixed-width integers, the shape a policy network reads. Its
/// first integer says which.
type ObservationRow = [i32; 16];

/// The first integer of an object's row, a card in the seat's hand included.
const OBJECT_ROW: i32 = 1;
/// The first integer of a player's row.
const PLAYER_ROW: i32 = 2;

/// `--observe`'s builder for one game: at each decision, the observation the
/// floors reference names as k's naive probe, rebuilt from scratch over the
/// omniscient state. Every object in a public zone (`Zone::is_public`) and
/// each card in the deciding seat's hand, by its effective characteristics;
/// each player's life and hidden-zone counts. No visibility mask, which the
/// reference expects to add little, and no incremental update. Written into
/// one buffer the game reuses, as a harness writes into a preallocated array.
#[derive(Default)]
struct Observer {
    rows: RefCell<Vec<ObservationRow>>,
    cost: std::cell::Cell<ObservationCost>,
}

impl Observer {
    fn observe(&self, game: &GameState, seat: PlayerId) {
        let started = Instant::now();
        let mut rows = self.rows.borrow_mut();
        rows.clear();
        for zone in ZoneSet::ALL.iter().filter(Zone::is_public) {
            rows.extend(game.zone_ids_ordered(zone).into_iter().filter_map(|id| object_row(game, id, zone)));
        }
        if let Some(player) = game.players.get(seat) {
            rows.extend(player.hand.iter().filter_map(|&id| object_row(game, id, Zone::Hand)));
        }
        rows.extend(game.players.iter().map(player_row));
        std::hint::black_box(&*rows);
        let mut cost = self.cost.get();
        cost.observations += 1;
        cost.rows += rows.len() as u64;
        cost.nanos += started.elapsed().as_nanos() as u64;
        self.cost.set(cost);
    }
}

/// An object as its effective characteristics say it is (one layer read),
/// and on the battlefield as its permanent's state does.
fn object_row(game: &GameState, id: ObjectId, zone: Zone) -> Option<ObservationRow> {
    let chars = compute_characteristics(game, id)?;
    let bits = |positions: &mut dyn Iterator<Item = u32>| positions.fold(0i32, |bits, at| bits | 1 << at);
    let permanent = game.battlefield.get(&id);
    Some([
        OBJECT_ROW,
        id.raw() as i32,
        zone as i32,
        chars.controller as i32,
        bits(&mut chars.types.iter().map(|t| *t as u32)),
        chars.subtypes.iter().count() as i32,
        bits(&mut chars.colors.iter().map(|c| *c as u32)),
        chars.mana_cost.as_ref().map_or(0, |cost| i32::from(cost.mana_value())),
        chars.power.unwrap_or(-1),
        chars.toughness.unwrap_or(-1),
        chars.loyalty.unwrap_or(-1),
        bits(&mut chars.flag_keywords.iter().map(|k| *k as u32)),
        chars.abilities.len() as i32,
        permanent.map_or(0, |p| i32::from(p.tapped) | i32::from(p.attacking.is_some()) << 1 | i32::from(p.blocking.is_some()) << 2),
        permanent.map_or(0, |p| p.damage_marked as i32),
        permanent.map_or(0, |p| p.counters().values().map(|stack| stack.count as i32).sum()),
    ])
}

/// A player: life, poison, and how many cards each zone they own holds,
/// the hidden two by count alone.
fn player_row(player: &mtgsim::state::player::PlayerState) -> ObservationRow {
    let mut row = [0; 16];
    row[..7].copy_from_slice(&[
        PLAYER_ROW,
        player.id as i32,
        player.life_total as i32,
        player.counters.values().sum::<u32>() as i32,
        player.hand.len() as i32,
        player.library.len() as i32,
        player.graveyard.len() as i32,
    ]);
    row
}

/// The census's count and the observation's build, where a prompt reaches
/// the agent; then asks `inner`. Innermost, under `ManaWindowStop`, so each
/// prompt it is asked is a decision: `decision::ask` answers a prompt with one
/// legal answer itself, and the random agent's seat is never shown a
/// `Pass`-only priority prompt.
struct AtTheAgent<D> {
    inner: D,
    census: Option<Rc<AgentCensus>>,
    observer: Option<Rc<Observer>>,
}

impl<D> AtTheAgent<D> {
    /// A decision has reached the agent: count it, and build what the agent sees.
    fn on_decision(&self, game: &GameState, player: PlayerId, question: &Question) {
        if let Some(census) = &self.census {
            census.count(game, player, question);
        }
        if let Some(observer) = &self.observer {
            observer.observe(game, player);
        }
    }
}

impl<D: DecisionProvider> DecisionProvider for AtTheAgent<D> {
    fn pick_n(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options: &[DecisionOption], bounds: (usize, usize)) -> Vec<usize> {
        self.on_decision(game, player, question);
        self.inner.pick_n(game, player, question, reask, options, bounds)
    }

    fn pick_number(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, min: u64, max: u64) -> u64 {
        self.on_decision(game, player, question);
        self.inner.pick_number(game, player, question, reask, min, max)
    }

    fn allocate(
        &self,
        game: &GameState,
        player: PlayerId,
        question: &Question,
        reask: &Reask,
        total: u64,
        buckets: &[DecisionOption],
        per_bucket_mins: &[u64],
        per_bucket_maxs: Option<&[u64]>,
    ) -> Vec<u64> {
        self.on_decision(game, player, question);
        self.inner.allocate(game, player, question, reask, total, buckets, per_bucket_mins, per_bucket_maxs)
    }

    fn choose_ordering(&self, game: &GameState, player: PlayerId, question: &Question, reask: &Reask, options_to_order: &[DecisionOption]) -> Vec<usize> {
        self.on_decision(game, player, question);
        self.inner.choose_ordering(game, player, question, reask, options_to_order)
    }

    fn client_preferences(&self, player: PlayerId) -> ClientPreferences {
        self.inner.client_preferences(player)
    }
}

/// The provider stack, and what `--census` and `--observe` read at its
/// innermost layer, each `None` without its flag.
struct ProviderStack {
    provider: Box<dyn DecisionProvider>,
    census: Option<Rc<AgentCensus>>,
    observer: Option<Rc<Observer>>,
}

/// Compose the provider stack. **The one place that knows its shape.**
///
/// The stop and nothing else, deliberately: `RandomDecisionProvider`'s tap
/// preference and generic split are its own measured policies
/// (`codebase-state.md` 16d), and a payer answering them would consume its RNG
/// stream differently, moving every counter for reasons that are not the
/// engine's. The census and the observer answer nothing, so they move no game.
fn build_stack(dp_seed: u64, cfg: MiddlewareConfig) -> ProviderStack {
    let census = cfg.census.then(|| Rc::new(AgentCensus::default()));
    let observer = cfg.observe.then(|| Rc::new(Observer::default()));
    let agent = RandomDecisionProvider::seeded(dp_seed);
    let at_the_agent = |inner| AtTheAgent { inner, census: census.clone(), observer: observer.clone() };
    let provider: Box<dyn DecisionProvider> = match (cfg.auto_pay, census.is_some() || observer.is_some()) {
        (true, true) => Box::new(ManaWindowStop::new(at_the_agent(agent))),
        (false, true) => Box::new(at_the_agent(agent)),
        (true, false) => Box::new(ManaWindowStop::new(agent)),
        (false, false) => Box::new(agent),
    };
    ProviderStack { provider, census, observer }
}

/// The board every game is dealt onto — seats, deck size, starting life and
/// the tokens each seat starts with.
///
/// One value rather than a parameter each: they are set together by their
/// flags, read together by `run_one_game`, and each new one would otherwise
/// thread through two signatures and three call sites.
#[derive(Clone, Copy)]
struct TableConfig {
    players: usize,
    deck_size: usize,
    life: i64,
    tokens_per_seat: usize,
    /// `--copies`, on the way to `random_deck`.
    required_copies: usize,
}

/// Where a traced game's lines go, and which games are traced.
#[derive(Clone)]
struct TraceConfig {
    dir: Option<String>,
    only: Option<usize>,
}

impl TraceConfig {
    /// The sink for game `game_num` (0-based), or none.
    fn sink_for(&self, game_num: usize, game_seed: u64) -> Option<Arc<TraceSink>> {
        let dir = self.dir.as_ref()?;
        if self.only.is_some_and(|n| n != game_num + 1) {
            return None;
        }
        let path = std::path::Path::new(dir).join(format!("game-{}-seed-{}.jsonl", game_num + 1, game_seed));
        Some(TraceSink::to_file(&path).unwrap_or_else(|e| panic!("cannot open trace file {}: {}", path.display(), e)))
    }
}

/// Run game `game_num`, catching a panic as a result rather than unwinding out.
///
/// Depends on nothing but its arguments — that is what lets the pool hand games
/// out in any order.
fn run_one_game(
    registry: &CardRegistry,
    master_seed: u64,
    game_num: usize,
    max_turns: u32,
    keep_event_log: bool,
    required: &[Arc<CardData>],
    require_names: &[String],
    middleware: MiddlewareConfig,
    table: TableConfig,
    trace: &TraceConfig,
    audit: bool,
    start: Option<&Scenario>,
) -> (GameOutcome, std::time::Duration) {
    let game_seed = master_seed.wrapping_add(game_num as u64);
    let mut deck_rng = StdRng::seed_from_u64(game_seed);

    // Three independent streams, all a pure function of `game_seed`: deck
    // construction off the seed itself, then the engine's two (`RandomStreams`), the
    // in-game shuffle and the AI's choices.
    let RandomStreams { game: shuffle_seed, agents: dp_seed } = RandomStreams::from_seed(game_seed);

    // One deck per seat, drawn from the one stream in seat order — so a
    // two-player run draws exactly the two decks it always drew.
    let decks: Vec<Vec<Arc<CardData>>> =
        (0..if start.is_some() { 0 } else { table.players })
            .map(|_| random_deck(registry, &mut deck_rng, required, table.required_copies, table.deck_size))
            .collect();
    let copies: Vec<u32> = require_names
        .iter()
        .map(|name| {
            decks.iter().flatten().filter(|c| c.name == *name).count() as u32
        })
        .collect();

    // The colors the required cards have between them, for the diversity line.
    let required_colors: std::collections::HashSet<Color> =
        required.iter().flat_map(|c| c.colors.iter().copied()).collect();

    let started = Instant::now();
    let result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        let mut config = GameConfig::unrestricted();
        config.starting_life = table.life;
        let (mut game, setup) = match start {
            Some(scenario) => {
                let built = Scenario { seed: game_seed, ..scenario.clone() }
                    .build(&CardRegistry::default_registry())
                    .expect("built once before the first game");
                (built.game, built.setup)
            }
            None => (Game::new(config, decks).expect("Failed to create game"), SetupActions::default()),
        };
        // The fixture rows are read off the whole stream at the game's end,
        // and the engine keeps none of it (`codebase-state.md` item 42).
        game.state.record_events();
        if audit {
            game.state.enable_audit();
        }
        if start.is_none() {
            game.reseed(shuffle_seed);
        }
        let sink = trace.sink_for(game_num, game_seed);
        if let Some(sink) = &sink {
            game.state.install_trace(TraceHandle::new(sink));
            game.state.trace_game(&format!("fuzz_games game {}", game_num + 1), Some(game_seed));
        }
        // The names table closes the trace on every exit, so a game that
        // errored is as readable as one that finished.
        let finish_trace = |game: &Game| {
            if let Some(sink) = &sink {
                game.state.trace_objects();
                sink.flush().ok();
            }
        };
        let ProviderStack { provider, census, observer } = build_stack(dp_seed, middleware);
        let dp = &*provider;
        if start.is_none() {
            game.setup(dp).expect("Failed to setup game");
            // Without the flag no creation is proposed, not even an empty one,
            // so every recorded table's games stay byte-identical.
            let seats_with_tokens = if table.tokens_per_seat > 0 { table.players } else { 0 };
            for controller in 0..seats_with_tokens {
                let create = GameAction::CreateTokens { defs: vec![TokenDefinition::creature(1, 1, &[Color::Red], &[CreatureType::Goblin]); table.tokens_per_seat], controller, attacking: None };
                let by_the_harness = ActionContext { dp, cause: EventCause::Harness };
                if let Err(e) = game.state.execute_action(create, &by_the_harness) {
                    finish_trace(&game);
                    let log = if keep_event_log { Some(game.event_log_snapshot()) } else { None };
                    return Err((format!("Token setup error: {e}"), log));
                }
            }
        } else if let Err(halt) = game.until_stopped(|game| game.resume_turn_at_priority(&SetupDriver::new(setup, dp))) {
            finish_trace(&game);
            let log = if keep_event_log { Some(game.event_log_snapshot()) } else { None };
            let why = match halt {
                Halt::Error(e) => format!("Resume error: {e}"),
                Halt::Stopped(stop) => format!("Setup refused: {stop}"),
            };
            return Err((why, log));
        }

        let mut turns = 0u32;

        while !game.is_over() && turns < max_turns {
            if let Err(e) = game.run_turn(dp) {
                finish_trace(&game);
                return Err((
                    format!("Turn {} error: {}", turns, e),
                    if keep_event_log { Some(game.event_log_snapshot()) } else { None },
                ));
            }
            turns += 1;
        }
        finish_trace(&game);

        let recorded = game.state.recorded_events();
        Ok((
            game.result(),
            turns,
            if keep_event_log { Some(game.event_log_snapshot()) } else { None },
            uncast_resolutions(recorded.records().iter(), &game.state),
            {
                let mut s = extract_stats(
                    recorded.records().iter(),
                    &game.state,
                    require_names,
                    &required_colors,
                );
                s.copies = copies.clone();
                // Read once at the end of the game rather than accumulated per
                // turn: the diagnostics are monotonic for the game's lifetime and
                // nothing resets them, so the final value *is* the total.
                let c = &game.state.diagnostics;
                s.layer_walks = c.layer_walks();
                s.board_walks = c.board_walks();
                s.memo_hits = c.memo_hits();
                s.layer_frames = c.layer_frames();
                s.dependency_checks = c.dependency_checks();
                s.replacement_gathers = c.replacement_gathers();
                s.restriction_queries = c.restriction_queries();
                s.prevention_allocations = c.prevention_allocations();
                s.replacement_prompts = c.replacement_prompts();
                s.max_batch_depth = c.max_batch_depth();
                s.mana_productions = c.mana_productions();
                s.decisions = c.decisions();
                s.priority_decisions = c.priority_decisions();
                s.actions_reversed = c.actions_reversed();
                s.triggers_placed = c.triggers_placed();
                s.trigger_dispatch = c.trigger_dispatch();
                let (dispatches, triggers) = game.state.dispatch_audit_counts().unwrap_or((0, 0));
                s.audited_dispatches = dispatches;
                s.audited_triggers = triggers;
                (s.agent_decisions, s.decision_bands) =
                    census.map(|census| (census.kinds.take(), census.bands.take())).unwrap_or_default();
                s.observation = observer.map(|observer| observer.cost.get()).unwrap_or_default();
                s
            },
        ))
    }));
    let elapsed = started.elapsed();

    let outcome = match result {
        Ok(Ok((result, turns, event_log, violations, stats))) => GameOutcome::Completed {
            result,
            turns,
            stats,
            event_log,
            violations,
        },
        Ok(Err((message, event_log))) => GameOutcome::Error { message, event_log },
        Err(panic_info) => GameOutcome::Panic {
            message: if let Some(s) = panic_info.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = panic_info.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "Unknown panic".to_string()
            },
        },
    };
    (outcome, elapsed)
}

/// Run `games` games across `threads` workers and return them in game order.
///
/// A shared index rather than a fixed split, so one long game does not leave a
/// worker idle while another still has a queue. Each worker keeps its own
/// results and they are merged and sorted at the end — no locking on the hot
/// path, and the sort is what guarantees the output is thread-count
/// independent.
fn run_games(
    registry: &CardRegistry,
    master_seed: u64,
    games: usize,
    max_turns: u32,
    keep_event_log: bool,
    threads: usize,
    required: &[Arc<CardData>],
    require_names: &[String],
    middleware: MiddlewareConfig,
    table: TableConfig,
    trace: &TraceConfig,
    audit: bool,
    start: Option<&Scenario>,
) -> Vec<(GameOutcome, std::time::Duration)> {
    if threads <= 1 || games <= 1 {
        return (0..games)
            .map(|n| {
                run_one_game(
                    registry, master_seed, n, max_turns, keep_event_log, required, require_names,
                    middleware, table, trace, audit, start,
                )
            })
            .collect();
    }

    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut collected: Vec<(usize, (GameOutcome, std::time::Duration))> =
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..threads.min(games))
                .map(|_| {
                    let next = &next;
                    scope.spawn(move || {
                        let mut mine = Vec::new();
                        loop {
                            let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            if n >= games {
                                break;
                            }
                            mine.push((
                                n,
                                run_one_game(
                                    registry,
                                    master_seed,
                                    n,
                                    max_turns,
                                    keep_event_log,
                                    required,
                                    require_names,
                                    middleware,
                                    table,
                                    trace,
                                    audit,
                                    start,
                                ),
                            ));
                        }
                        mine
                    })
                })
                .collect();

            handles
                .into_iter()
                .flat_map(|h| h.join().expect("worker thread panicked outside a game"))
                .collect()
        });

    collected.sort_by_key(|(n, _)| *n);
    collected.into_iter().map(|(_, outcome)| outcome).collect()
}

/// The boards of `--ladder`. No bot's play shapes a fixed board, so what is
/// read moves when the engine does, and never when the bot's games do. Its one
/// answer is a death's target, and a drain costs the same whoever it names. A
/// shape is here because it reads a path no other does whose cost could outgrow
/// the board (`fuzz-record.md#the-ladder`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum LadderShape {
    /// 1/1 Goblins.
    BareCreatures,
    /// The Goblins, one of each seat's carrying Glorious Anthem's ability: a
    /// row for the layer pass to apply to every creature.
    Anthem,
    /// The Goblins, each with a +1/+1 counter: as many of the layer pass's
    /// applications in one layer as there are creatures.
    Counters,
    /// The Goblins, one of each seat's carrying Blood Artist's: every death
    /// is four triggers, each with its target, resolved.
    DeathTriggers,
    /// The Goblins, all destroyed in one event: a batch of departures.
    AWipe,
    /// An empty board, and each seat's Goblins made in one event.
    TokensInOneEvent,
    /// Those Goblins, each seat's first creature carrying Master Biomancer's
    /// ability: every entry rewritten, and read again as CR 614.12 asks.
    TokensUnderAReplacement,
    /// Those Goblins, each seat's first creature carrying Sigarda, Host of
    /// Herons' ability: a "can't" that every event asks about.
    TokensUnderACant,
    /// The whole rung made for one seat in one event, under Essence of the
    /// Wild's ability: each token a copy, named as a copy in its records.
    TokensAsCopies,
}

const LADDER_SHAPES: [LadderShape; 9] = [
    LadderShape::BareCreatures,
    LadderShape::Anthem,
    LadderShape::Counters,
    LadderShape::DeathTriggers,
    LadderShape::AWipe,
    LadderShape::TokensInOneEvent,
    LadderShape::TokensUnderAReplacement,
    LadderShape::TokensUnderACant,
    LadderShape::TokensAsCopies,
];

/// Permanents on the board, doubling.
const LADDER_RUNGS: [usize; 10] = [100, 200, 400, 800, 1_600, 3_200, 6_400, 12_800, 25_600, 51_200];

const LADDER_SEATS: usize = 4;

/// More than a rung's drain can take, so no seat leaves a board mid-read.
const LADDER_LIFE: i64 = 1_000_000;

/// The steps a rung reads are this over its permanents, at least eight, so
/// each rung takes about as long as the others.
const LADDER_WORK: usize = 400_000;

impl LadderShape {
    fn name(self) -> &'static str {
        match self {
            LadderShape::BareCreatures => "bare creatures",
            LadderShape::Anthem => "an anthem",
            LadderShape::Counters => "counters",
            LadderShape::DeathTriggers => "death triggers",
            LadderShape::AWipe => "a wipe",
            LadderShape::TokensInOneEvent => "tokens in one event",
            LadderShape::TokensUnderAReplacement => "tokens, a replacement",
            LadderShape::TokensUnderACant => "tokens, a can't",
            LadderShape::TokensAsCopies => "tokens, as copies",
        }
    }

    /// Whether a step makes the rung's tokens, where the board holds only what
    /// they enter under.
    fn makes_its_tokens(self) -> bool {
        matches!(
            self,
            LadderShape::TokensInOneEvent | LadderShape::TokensUnderAReplacement | LadderShape::TokensUnderACant | LadderShape::TokensAsCopies
        )
    }

    /// The card whose abilities one creature of each seat carries.
    fn seat_card(self) -> Option<Arc<CardData>> {
        match self {
            LadderShape::Anthem => Some(glorious_anthem()),
            LadderShape::DeathTriggers => Some(blood_artist()),
            LadderShape::TokensUnderAReplacement => Some(master_biomancer()),
            LadderShape::TokensUnderACant => Some(sigarda_host_of_herons()),
            LadderShape::TokensAsCopies => Some(essence_of_the_wild()),
            LadderShape::BareCreatures | LadderShape::Counters | LadderShape::AWipe | LadderShape::TokensInOneEvent => None,
        }
    }

    /// The steps one board reads before it is built again. A death takes a
    /// Goblin off, so a tenth of the board is what it may lose and still be
    /// the rung it was built as.
    fn steps_per_board(self, permanents: usize) -> usize {
        match self {
            LadderShape::BareCreatures | LadderShape::Anthem | LadderShape::Counters => usize::MAX,
            LadderShape::DeathTriggers => permanents / 10,
            LadderShape::AWipe
            | LadderShape::TokensInOneEvent
            | LadderShape::TokensUnderAReplacement
            | LadderShape::TokensUnderACant
            | LadderShape::TokensAsCopies => 1,
        }
    }

    /// The decisions a step holds: each trigger of a death names its target,
    /// and elsewhere the step's own action list is the one.
    fn decisions_per_step(self) -> usize {
        match self {
            LadderShape::DeathTriggers => LADDER_SEATS,
            _ => 1,
        }
    }
}

fn ladder_goblins(permanents: usize) -> Vec<TokenDefinition> {
    vec![TokenDefinition::creature(1, 1, &[Color::Red], &[CreatureType::Goblin]); permanents / LADDER_SEATS]
}

/// `permanents` on the board `shape` names, and the creatures a step acts on,
/// in id order. Each seat's first is the one carrying `seat_card`.
fn ladder_board(shape: LadderShape, permanents: usize, dp: &dyn DecisionProvider) -> Result<(GameState, Vec<ObjectId>), String> {
    let mut state = GameState::new(LADDER_SEATS, LADDER_LIFE);
    let by_the_harness = ActionContext { dp, cause: EventCause::Harness };
    let on_the_board = match (shape.makes_its_tokens(), shape.seat_card()) {
        (true, None) => 0,
        (true, Some(_)) => LADDER_SEATS,
        (false, _) => permanents,
    };
    for controller in (0..LADDER_SEATS).filter(|_| on_the_board > 0) {
        let mut defs = ladder_goblins(on_the_board);
        if let Some(card) = shape.seat_card() {
            defs[0].abilities = card.abilities.to_vec();
        }
        state.execute_action(GameAction::CreateTokens { defs, controller, attacking: None }, &by_the_harness)?;
    }
    let creatures = state.battlefield_ids();
    if shape == LadderShape::Counters {
        let counter = CounterKind::PlusOnePlusOne;
        let put_on = |&id| GameAction::AddCounters { subject: ObjectOrPlayerId::Object(id), counter, n: 1, by: 0 };
        state.execute_actions(creatures.iter().map(put_on).collect(), &by_the_harness)?;
    }
    Ok((state, creatures))
}

/// What the engine does for a decision: an event, the state-based check with
/// whatever it puts on the stack, and the list of actions the player with
/// priority chooses among. `step` counts from the board's first. Never inlined,
/// since the growth gate counts instructions by this function's name
/// (`plans/close_out.py`).
#[inline(never)]
fn ladder_step(
    state: &mut GameState,
    shape: LadderShape,
    permanents: usize,
    step: usize,
    creatures: &mut Vec<ObjectId>,
    dp: &dyn DecisionProvider,
) -> Result<(), String> {
    let by_the_harness = ActionContext { dp, cause: EventCause::Harness };
    match shape {
        // On, then off: a board change that moves the layer epoch, as a game's
        // does between two decisions, and leaves the rung's board as it was.
        LadderShape::BareCreatures | LadderShape::Anthem | LadderShape::Counters => {
            let subject = ObjectOrPlayerId::Object(creatures[(step / 2) % creatures.len()]);
            let counter = CounterKind::PlusOnePlusOne;
            let change = match step % 2 {
                0 => GameAction::AddCounters { subject, counter, n: 1, by: 0 },
                _ => GameAction::RemoveCounters { subject, counter, n: 1, by: None },
            };
            state.execute_action(change, &by_the_harness)?;
            state.perform_sba_and_triggers(dp)?;
        }
        LadderShape::DeathTriggers => {
            let object = creatures.pop().ok_or("a rung ran out of creatures")?;
            state.execute_action(GameAction::Destroy { object, cant_be_regenerated: false }, &by_the_harness)?;
            state.run_priority_loop(dp)?;
        }
        LadderShape::AWipe => {
            state.execute_actions(creatures.drain(..).map(|object| GameAction::Destroy { object, cant_be_regenerated: false }).collect(), &by_the_harness)?;
            state.perform_sba_and_triggers(dp)?;
        }
        LadderShape::TokensInOneEvent | LadderShape::TokensUnderAReplacement | LadderShape::TokensUnderACant => {
            for controller in 0..LADDER_SEATS {
                let create = GameAction::CreateTokens { defs: ladder_goblins(permanents), controller, attacking: None };
                state.execute_action(create, &by_the_harness)?;
            }
            state.perform_sba_and_triggers(dp)?;
        }
        LadderShape::TokensAsCopies => {
            let create = GameAction::CreateTokens { defs: ladder_goblins(permanents * LADDER_SEATS), controller: 0, attacking: None };
            state.execute_action(create, &by_the_harness)?;
            state.perform_sba_and_triggers(dp)?;
        }
    }
    std::hint::black_box(candidate_priority_actions(state, state.active_player));
    Ok(())
}

/// One rung: how many decisions it read and how long they took, every board
/// built off the clock.
fn read_rung(shape: LadderShape, permanents: usize, seed: u64, steps: Option<usize>) -> Result<(usize, Duration), String> {
    let dp = RandomDecisionProvider::seeded(seed);
    let wanted = steps.unwrap_or((LADDER_WORK / permanents).max(8));
    let (mut taken, mut clock) = (0, Duration::ZERO);
    while taken < wanted {
        let (mut state, mut creatures) = ladder_board(shape, permanents, &dp)?;
        let steps = shape.steps_per_board(permanents).min(wanted - taken);
        let started = Instant::now();
        for step in 0..steps {
            ladder_step(&mut state, shape, permanents, step, &mut creatures, &dp)?;
        }
        clock += started.elapsed();
        taken += steps;
    }
    Ok((taken * shape.decisions_per_step(), clock))
}

/// `--ladder`: every rung of every shape asked for, `threads` at once.
/// `Decisions/s` is the workers' rates summed; `ns/permanent` stays flat where
/// a rung's cost grows with its board and no faster. A step is lighter than a
/// game's decision, so no limit reads this (`fuzz-record.md#the-ladder`).
fn run_ladder(args: &Args, seed: u64) -> Result<(), String> {
    let threads = args.threads;
    let steps = args.ladder_steps;
    println!("=== Ladder ===");
    println!("Seats: {LADDER_SEATS}, threads: {threads}, seed: {seed}");
    println!("{:<22} {:>10} {:>9} {:>13} {:>12} {:>12}", "Shape", "Permanents", "Decisions", "us/decision", "ns/permanent", "Decisions/s");
    for shape in LADDER_SHAPES.into_iter().filter(|shape| args.ladder_shape.as_deref().is_none_or(|name| name == shape.name())) {
        for permanents in LADDER_RUNGS.into_iter().filter(|permanents| args.ladder_rung.is_none_or(|rung| rung == *permanents)) {
            let readings = std::thread::scope(|scope| {
                let workers: Vec<_> = (0..threads).map(|_| scope.spawn(move || read_rung(shape, permanents, seed, steps))).collect();
                workers.into_iter().map(|worker| worker.join().map_err(|_| "a rung's worker panicked".to_string())?).collect::<Result<Vec<_>, String>>()
            })?;
            let decided: usize = readings.iter().map(|(decided, _)| decided).sum();
            let clock: Duration = readings.iter().map(|(_, clock)| clock).sum();
            let micros = clock.as_secs_f64() * 1e6 / decided as f64;
            let rate: f64 = readings.iter().map(|(decided, clock)| *decided as f64 / clock.as_secs_f64()).sum();
            println!(
                "{:<22} {:>10} {:>9} {:>13.1} {:>12.1} {:>12.0}",
                shape.name(), permanents, decided, micros, micros * 1e3 / permanents as f64, rate
            );
        }
    }
    Ok(())
}

fn main() {
    let mut args = parse_args();

    #[expect(clippy::disallowed_methods, reason = "the opt-out: a run with no --seed draws one, and prints it")]
    let master_seed = args.seed.unwrap_or_else(|| {
        rand::rng().random::<u64>()
    });

    if args.ladder {
        if let Err(e) = run_ladder(&args, master_seed) {
            eprintln!("Ladder error: {e}");
            std::process::exit(1);
        }
        return;
    }

    println!("=== MTG Simulator Fuzz Harness ===");
    println!(
        "Running {} games, max {} turns each",
        args.games, args.max_turns
    );
    println!("Master seed: {} (reproduce with --seed {})", master_seed, master_seed);
    // Printed only when it is off, so the default run's output stays byte
    // identical to every earlier phase's — `plans/fuzz_ab.py` diffs it.
    if !args.auto_pay {
        println!("Payer: off (--no-auto-pay) — CR 605.3a's window, unstopped");
    }
    // Printed only off the default, for the same reason as the payer line.
    if args.players != 2 {
        println!("Players: {}", args.players);
    }
    if args.threads > 1 {
        println!("Threads: {}", args.threads);
    }
    // Both printed only off their defaults, for the payer line's reason.
    if args.deck_size != 60 {
        println!("Deck size: {}", args.deck_size);
    }
    if args.life != 20 {
        println!("Life: {}", args.life);
    }
    if args.tokens_per_seat > 0 {
        if args.scenario.is_some() {
            eprintln!("--tokens is for dealt decks; a --scenario states its own board");
            std::process::exit(2);
        }
        println!("Tokens: {} 1/1 Goblins each", args.tokens_per_seat);
    }
    // Off the default for the payer line's reason; `fuzz_ab.py` drops a row
    // the baseline does not print, so an arm with the sink on still reads
    // `IDENTICAL` on everything the game did.
    // Off the default for the payer line's reason; `fuzz_ab.py` strips the
    // audit's lines, which are about the run and not the game.
    if args.audit {
        println!("Audit: on — every trigger dispatch answered twice, and every gate, sweep and fold with its shortcut off (plans/elisions.md §4)");
    }
    if let Some(dir) = &args.trace {
        std::fs::create_dir_all(dir).expect("cannot create the trace directory");
        match args.trace_game {
            Some(n) => println!("Trace: {} (game {} only)", dir, n),
            None => println!("Trace: {} (every game)", dir),
        }
    }

    // Named in the header and again in the results, because the stats below
    // mean nothing without it — the two pools are not comparable to each other.
    let registry = args.pool.registry();
    println!("Card pool: {} ({} cards)", args.pool.name(), registry.card_names().len());
    if args.scenario.is_some() {
        println!("Every game starts from the --scenario board, at its seed");
    }

    // Resolved once, up front, and **fatal on a miss**. A typo that silently
    // required nothing would report the same thin reachability the mode exists
    // to fix, which is the failure this whole flag is a response to.
    // A card's own name may contain the flag's separator — "Thalia, Guardian
    // of Thraben" — so a piece that names no card is re-joined with the next
    // one, comma and space, for as long as that keeps naming none; the first
    // join that is a card wins. Resolved against the full registry, so an
    // unpooled card still reaches its own message below rather than being
    // glued to its neighbor. Order and deduplication are the parser's.
    let full = CardRegistry::default_registry();
    let mut names: Vec<String> = Vec::new();
    let mut at = 0;
    while at < args.require.len() {
        let mut name = args.require[at].clone();
        let mut end = at;
        while full.create(&name).is_err() && end + 1 < args.require.len() {
            end += 1;
            name = format!("{}, {}", name, args.require[end]);
        }
        if full.create(&name).is_err() {
            // Nothing joined into a card: report the piece, not the pile.
            name = args.require[at].clone();
            end = at;
        }
        if !names.contains(&name) {
            names.push(name);
        }
        at = end + 1;
    }
    // Every later reader — the deck builder, the report — reads `args.require`.
    args.require = names;
    let required: Vec<Arc<CardData>> = args
        .require
        .iter()
        .map(|name| {
            registry.create(name).unwrap_or_else(|_| {
                // Two different mistakes want two different fixes: a typo
                // wants spelling, an unpooled card wants `--pool stress`.
                // One message for both sends the typo the wrong way.
                if CardRegistry::default_registry().create(name).is_ok() {
                    eprintln!(
                        "--require: '{}' is registered but not in the {} pool. \
                         Use --pool stress.",
                        name,
                        args.pool.name()
                    );
                } else {
                    eprintln!(
                        "--require: no registered card is named '{}' (matching is \
                         exact and case-sensitive).",
                        name
                    );
                }
                std::process::exit(2);
            })
        })
        .collect();
    if !required.is_empty() {
        println!(
            "Required in every deck: {}  (one copy each, in a nonland slot; the deck is otherwise random)",
            args.require.join(", ")
        );
    }
    println!();
    let start = Instant::now();

    let mut completed = 0u64;
    let mut panics = 0u64;
    let mut errors = 0u64;
    let mut uncast = 0u64;
    let mut total_turns = 0u64;
    let mut max_turns_seen = 0u32;
    let mut hit_turn_limit = 0u64;
    let mut agg_stats = AggregateStats::default();
    let mut winner_counts: HashMap<String, u64> = HashMap::new();

    let outcomes = run_games(
        &registry,
        master_seed,
        args.games,
        args.max_turns,
        args.dump_events.is_some(),
        args.threads,
        &required,
        &args.require,
        MiddlewareConfig { auto_pay: args.auto_pay, census: args.census, observe: args.observe },
        TableConfig {
            players: args.players,
            deck_size: args.deck_size,
            life: args.life,
            tokens_per_seat: args.tokens_per_seat,
            required_copies: args.copies,
        },
        &TraceConfig { dir: args.trace.clone(), only: args.trace_game },
        args.audit,
        args.scenario.as_ref(),
    );

    // Reporting is a serial pass over the games in order, so every line printed
    // and every number accumulated is what the serial harness produced.
    let mut cpu_total = std::time::Duration::ZERO;
    let mut timings: Vec<GameTiming> = Vec::with_capacity(args.games);
    for (game_num, (outcome, game_time)) in outcomes.into_iter().enumerate() {
        cpu_total += game_time;
        let game_seed = master_seed.wrapping_add(game_num as u64);
        timings.push(GameTiming {
            seed: game_seed,
            ms: game_time.as_secs_f64() * 1000.0,
            turns: match &outcome {
                GameOutcome::Completed { turns, .. } => Some(*turns),
                _ => None,
            },
        });

        match outcome {
            GameOutcome::Completed { result: game_result, turns, stats, event_log, violations } => {
                completed += 1;
                if !violations.is_empty() {
                    uncast += violations.len() as u64;
                    println!(
                        "Game {:>4} (seed {:>12}): INVARIANT — {} resolved without a SpellCast: {}",
                        game_num + 1,
                        game_seed,
                        violations.len(),
                        violations.join(", ")
                    );
                }
                total_turns += turns as u64;
                if turns > max_turns_seen {
                    max_turns_seen = turns;
                }
                if turns >= args.max_turns {
                    hit_turn_limit += 1;
                }

                agg_stats.add(&stats);

                let result_str = match game_result {
                    Some(mtgsim::state::game_state::GameResult::Winner(pid)) => {
                        // CR 104.2b's win — Laboratory Maniac's — is its own
                        // outcome row, because "games ended by a win" is the
                        // number that says the path was walked; a win by
                        // every opponent having lost (104.2a) keeps the row
                        // every earlier phase printed.
                        let key = if stats.won_by_effect {
                            format!("P{} wins by effect", pid)
                        } else {
                            format!("P{} wins", pid)
                        };
                        *winner_counts.entry(key.clone()).or_insert(0) += 1;
                        key
                    }
                    Some(mtgsim::state::game_state::GameResult::Draw) => {
                        *winner_counts.entry("Draw".to_string()).or_insert(0) += 1;
                        "Draw".to_string()
                    }
                    None => {
                        *winner_counts.entry("Turn limit".to_string()).or_insert(0) += 1;
                        "No result (turn limit)".to_string()
                    }
                };

                if args.verbose {
                    println!(
                        "Game {:>4} (seed {:>12}): {} in {:>3} turns | spells:{:>3} lands:{:>3} attacks:{:>3} deaths:{:>3} dmg:{:>4}",
                        game_num + 1,
                        game_seed,
                        result_str,
                        turns,
                        stats.spells_cast,
                        stats.lands_played,
                        stats.combat_phases_with_attackers,
                        stats.creatures_died,
                        stats.total_damage,
                    );
                }

                if let (Some(path), Some(log)) = (args.dump_events.as_ref(), event_log.as_ref()) {
                    dump_event_log(path, game_num, log);
                }
            }
            GameOutcome::Error { message, event_log } => {
                errors += 1;
                println!("Game {:>4} (seed {:>12}): ERROR — {}", game_num + 1, game_seed, message);
                if let (Some(path), Some(log)) = (args.dump_events.as_ref(), event_log.as_ref()) {
                    dump_event_log(path, game_num, log);
                }
            }
            GameOutcome::Panic { message } => {
                panics += 1;
                println!("Game {:>4} (seed {:>12}): PANIC — {}", game_num + 1, game_seed, message);
            }
        }
    }

    let elapsed = start.elapsed();
    let avg_turns = if completed > 0 {
        total_turns as f64 / completed as f64
    } else {
        0.0
    };

    println!();
    println!("=== Results ===");
    println!("Master seed:     {}", master_seed);
    println!("Card pool:       {}", args.pool.name());
    println!("Games run:       {}", args.games);
    println!("Completed:       {}", completed);
    println!("Errors:          {}", errors);
    println!("Panics:          {}", panics);
    println!("Uncast resolved: {}", uncast);
    println!("Hit turn limit:  {}", hit_turn_limit);
    println!("Avg turns/game:  {:.1}", avg_turns);
    println!("Max turns seen:  {}", max_turns_seen);
    if args.audit {
        println!(
            "Audit:           {} dispatches answered twice, {} triggers agreed, no disagreement in a completed game",
            agg_stats.total_audited_dispatches, agg_stats.total_audited_triggers
        );
    }

    // Everything above this point is byte-identical across runs at one seed;
    // everything in this block is not. Keeping the boundary sharp is what lets
    // the three-run determinism check diff two regions instead of filtering
    // lines out of one.
    println!();
    println!("=== Timing ===");
    println!("Total time:      {:.2}s", elapsed.as_secs_f64());
    // What a real decision costs on boards of each size: each worker's time
    // since its last decision, so `Decisions/s` is the workers together.
    for (band, read) in agg_stats.total_decision_bands.iter().filter(|(_, read)| read.timed > 0) {
        let micros = read.nanos as f64 / 1e3 / read.timed as f64;
        let rate = args.threads as f64 * 1e6 / micros;
        println!("Band {band:>4} rows:  {micros:>8.1} us/decision {rate:>9.0} Decisions/s");
    }
    println!(
        "Time/game:       {:.2}ms",
        elapsed.as_millis() as f64 / args.games as f64
    );
    // Wall-clock/game falls as workers are added, so it measures the harness
    // rather than the engine. This is the mean of each game's own measured
    // duration: comparable across `--threads` values, and the number to
    // benchmark on.
    println!(
        "CPU/game:        {:.2}ms",
        cpu_total.as_secs_f64() * 1000.0 / args.games as f64
    );

    let mut game_ms: Vec<f64> = timings.iter().map(|t| t.ms).collect();
    game_ms.sort_by(|a, b| a.total_cmp(b));
    println!(
        "CPU/game tail:   {:.2} p50 / {:.2} p99 / {:.2} max  (ms)",
        percentile(&game_ms, 0.50),
        percentile(&game_ms, 0.99),
        percentile(&game_ms, 1.00),
    );

    // Completed games only, and only those that reached a turn: a game that
    // errored on turn 0 has no rate, and dividing by zero would put an infinity
    // at the top of the distribution this line exists to read.
    let mut turn_ms: Vec<f64> = timings
        .iter()
        .filter_map(|t| match t.turns {
            Some(turns) if turns > 0 => Some(t.ms / turns as f64),
            _ => None,
        })
        .collect();
    turn_ms.sort_by(|a, b| a.total_cmp(b));
    println!(
        "CPU/turn tail:   {:.2} p50 / {:.2} p99 / {:.2} max  (ms)",
        percentile(&turn_ms, 0.50),
        percentile(&turn_ms, 0.99),
        percentile(&turn_ms, 1.00),
    );

    // The handle that makes a tail number actionable: every game is a pure
    // function of its own seed, so the outlier replays alone.
    if let Some(slowest) = timings.iter().max_by(|a, b| a.ms.total_cmp(&b.ms)) {
        let turns = slowest
            .turns
            .map_or_else(|| "no turn count".to_string(), |t| format!("{t} turns"));
        println!(
            "Slowest game:    {:.2}ms over {} — repro: --seed {} --games 1",
            slowest.ms, turns, slowest.seed
        );
    }

    // `--observe`'s k: what the observation costs a decision against what the
    // engine does, both counted at the decisions that reach the agent, the
    // engine's being the games' time less the observations'. Floor 1 scales
    // by 1 + k (`plans/references/ai-performance-floors.md`).
    if args.observe {
        let cost = agg_stats.total_observation;
        let each = |total: f64| total / cost.observations.max(1) as f64;
        let observation_us = each(cost.nanos as f64 / 1e3);
        let engine_us = each(cpu_total.as_secs_f64() * 1e6 - cost.nanos as f64 / 1e3);
        println!(
            "Observation:     {observation_us:.2} µs each, {:.0} rows, {:.1} a game",
            each(cost.rows as f64),
            cost.observations as f64 / args.games as f64
        );
        println!("k:               {:.3}, against the engine's {engine_us:.2} µs a decision", observation_us / engine_us);
    }

    println!();
    println!("=== Outcomes ===");
    let mut outcomes: Vec<_> = winner_counts.iter().collect();
    // Name breaks ties: `winner_counts` is a `HashMap`, so equal counts would
    // otherwise print in whatever order this process's hasher produced.
    outcomes.sort_by_key(|(k, v)| (std::cmp::Reverse(**v), (*k).clone()));
    for (outcome, count) in &outcomes {
        println!("  {:<20} {:>5} ({:.1}%)", outcome, count, **count as f64 / args.games as f64 * 100.0);
    }

    if agg_stats.games_counted > 0 {
        println!();
        println!("=== Action Stats (avg per game) ===");
        println!("  Spells cast:      {:>6.1}", agg_stats.avg(agg_stats.total_spells_cast));
        println!("  Lands played:     {:>6.1}", agg_stats.avg(agg_stats.total_lands_played));
        println!("  Combat w/ atk:    {:>6.1}", agg_stats.avg(agg_stats.total_combat_with_attackers));
        println!("  Creatures died:   {:>6.1}", agg_stats.avg(agg_stats.total_creatures_died));
        println!("  Damage events:    {:>6.1}", agg_stats.avg(agg_stats.total_damage_events));
        println!("  Total damage:     {:>6.1}", agg_stats.avg(agg_stats.total_damage));
        println!("  Life changes:     {:>6.1}", agg_stats.avg(agg_stats.total_life_changes));
        // The two rows only a table of three or more can move, printed only
        // there so the two-player output stays byte identical to every
        // earlier phase's.
        if args.players > 2 {
            println!(
                "  Turns after a departure:     {:>6.1}",
                agg_stats.avg(agg_stats.total_turns_after_departure)
            );
            println!(
                "  DepartedObject-owned permanents:   {:>6.1}",
                agg_stats.avg(agg_stats.total_departed_owned_permanents)
            );
        }

        // Engine work, and a *fixture* like the block above rather than a benchmark
        // like `=== Timing ===`: every number here is a pure function of the seed
        // and the card pool, so it is comparable across machines and months, which
        // `ms/game` is not (`engineering-practices.md#cards-and-pools` stores these
        // and refuses to store that).
        //
        // **Read `Board walks` beside `Layer walks` first.** A layer walk is a memo
        // *miss*; a miss for a permanent walks the whole working set and fills the
        // memo for every member, so `Frames/walk` reads near the size of the board.
        // Walks plus hits is the questions asked.
        println!();
        println!("=== Engine Work (avg per game) ===");
        println!("  Layer walks:      {:>8.0}", agg_stats.avg(agg_stats.total_layer_walks));
        println!("  Board walks:      {:>8.0}", agg_stats.avg(agg_stats.total_board_walks));
        println!("  Memo hits:        {:>8.0}", agg_stats.avg(agg_stats.total_memo_hits));
        println!("  Layer frames:     {:>8.0}", agg_stats.avg(agg_stats.total_layer_frames));
        println!(
            "  Frames/walk:      {:>8.2}",
            if agg_stats.total_layer_walks == 0 {
                0.0
            } else {
                agg_stats.total_layer_frames as f64 / agg_stats.total_layer_walks as f64
            }
        );
        // CR 613.8a hypotheticals: pairs the static channel check could not
        // settle, applied to the live board and taken back. Zero on a board with
        // no dependency-shaped card; read beside `Board walks`.
        println!("  Dependency checks: {:>7.0}", agg_stats.avg(agg_stats.total_dependency_checks));
        println!("  Replacement gathers: {:>5.0}", agg_stats.avg(agg_stats.total_replacement_gathers));
        println!("  Restriction queries: {:>5.0}", agg_stats.avg(agg_stats.total_restriction_queries));
        // `GameAction::ProduceMana` performed, per game — one gather each, and the
        // denominator the gathers row is read against.
        println!("  Mana productions: {:>8.0}", agg_stats.avg(agg_stats.total_mana_productions));
        // CR 616.1 questions put to a player, per game — what the gathers
        // above produced that `ordering_cannot_change_outcome` could not
        // prove away. A phase that widens that predicate moves this row.
        println!("  Replacement prompts: {:>5.2}", agg_stats.avg(agg_stats.total_replacement_prompts));
        // The deepest batch nesting any game reached, a maximum: the number
        // `engine::actions::BATCH_NESTING_LIMIT` is a bound on.
        println!("  Max batch depth: {:>9}", agg_stats.max_batch_depth);
        // CR 615.7 allocation prompts: a "prevent the next N damage" effect meeting
        // two or more simultaneous sources. A reachability count rather than a cost
        // — zero until such an effect is in the pool.
        println!("  Prevention allocations: {:>2.2}", agg_stats.avg(agg_stats.total_prevention_allocations));
        // `DecisionProvider` prompts with two or more legal answers, per game —
        // `codebase-state.md` item 138's unit, and the denominator
        // `engineering-practices.md#the-budget`'s ratchet reads CPU per game
        // against. Not the prompt count: the engine asks at every priority
        // point and most of those offer only `Pass`, so a prompt count measures
        // the pass loop where this measures what an agent is handed. The second
        // row is the first one's priority share, `backlog.md` §2.22's B
        // boundary.
        println!("  Decisions:        {:>8.0}", agg_stats.avg(agg_stats.total_decisions));
        println!("  Priority decisions: {:>6.0}", agg_stats.avg(agg_stats.total_priority_decisions));
        // `--census`: the first row less the prompts a decorator answered,
        // which is what an agent is handed and `--census` counts.
        if args.census {
            let at_the_agent = agg_stats.total_agent_decisions.values().sum();
            println!("  Decisions at the agent: {:.1}", agg_stats.avg(at_the_agent));
        }
        // Priority actions offered, begun and reversed (CR 732.1), per game:
        // an over-offer's price, each one a re-ask the seat did not need.
        println!("  Actions reversed: {:>8.1}", agg_stats.avg(agg_stats.total_actions_reversed));
        // Triggered abilities put onto the stack (CR 603.3), per game: the
        // dispatcher matched and the drain placed. Zero on a pool with no
        // trigger source.
        println!("  Triggers placed:  {:>8.1}", agg_stats.avg(agg_stats.total_triggers_placed));
        // The dispatcher's own work, per game (`triggers-architecture.md`
        // §4.10, decision 4): dispatches that passed the gate, the candidates
        // they asked, the triggers they matched. §11's probe columns, kept.
        let work = agg_stats.total_trigger_dispatch;
        println!("  Windows past gate: {:>7.1}", agg_stats.avg(work.windows));
        println!("  Candidate visits: {:>8.1}", agg_stats.avg(work.candidates));
        println!("  Trigger matches:  {:>8.1}", agg_stats.avg(work.matches));
    }

    // `--census`'s kinds, per game, most first.
    if args.census {
        println!();
        println!("=== Census (--census, decisions at the agent per game) ===");
        let mut kinds: Vec<(&String, &u64)> = agg_stats.total_agent_decisions.iter().collect();
        kinds.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (kind, count) in kinds {
            println!("  {kind:<32} {:>8.2}", agg_stats.avg(*count));
        }
        println!();
        println!("=== Census by observation rows (--census, band centers, decisions per game) ===");
        for (band, read) in &agg_stats.total_decision_bands {
            println!("  {band:>5} {:>8.2}", agg_stats.avg(read.decisions));
        }
    }

    // `--require`'s answer, and the reason the mode exists: `PERFORMANCE_POOL`
    // is a *timing* instrument, not a coverage one. These numbers say whether a
    // path was walked; the ones above say what it cost.
    if !agg_stats.reach.is_empty() {
        println!();
        println!("=== Reachability (--require, {} games) ===", agg_stats.games_counted);
        for (i, (name, cast, resolved, games)) in agg_stats.reach.iter().enumerate() {
            let pct = if agg_stats.games_counted == 0 {
                0.0
            } else {
                *games as f64 * 100.0 / agg_stats.games_counted as f64
            };
            // Copies per deck beside the count, because the count is only
            // readable against it — see `GameStats::copies`.
            let per_deck = agg_stats.copies.get(i).copied().unwrap_or(0) as f64
                / (2.0 * agg_stats.games_counted.max(1) as f64);
            println!(
                "  {:<26} cast {:>4}  resolved {:>4}  in {:>4} games ({:.0}%)  copies/deck {:.2}",
                name, cast, resolved, games, pct, per_deck
            );
        }
        // Cast-but-not-resolved is a countered or fizzled spell, so the path the
        // phase built never ran. Called out rather than left to arithmetic.
        let dead: Vec<&str> = agg_stats
            .reach
            .iter()
            .filter(|(_, _, resolved, _)| *resolved == 0)
            .map(|(n, _, _, _)| n.as_str())
            .collect();
        if !dead.is_empty() {
            println!("  NEVER RESOLVED: {}", dead.join(", "));
        }
        // What the required cards met: the share of games whose board held a
        // permanent outside the required cards' colors, which the resolution count
        // cannot see.
        let required_colors: std::collections::HashSet<Color> =
            required.iter().flat_map(|c| c.colors.iter().copied()).collect();
        let mut letters: Vec<&str> = Vec::new();
        for (color, letter) in [
            (Color::White, "W"),
            (Color::Blue, "U"),
            (Color::Black, "B"),
            (Color::Red, "R"),
            (Color::Green, "G"),
        ] {
            if required_colors.contains(&color) {
                letters.push(letter);
            }
        }
        let pct = if agg_stats.games_counted == 0 {
            0.0
        } else {
            agg_stats.games_met_another_color as f64 * 100.0 / agg_stats.games_counted as f64
        };
        println!(
            "  Board diversity: {} of {} games ({:.0}%) saw a permanent of a color outside {{{}}}",
            agg_stats.games_met_another_color,
            agg_stats.games_counted,
            pct,
            letters.join(""),
        );
    }

    if panics > 0 || errors > 0 || uncast > 0 {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod ladder_tests {
    use super::{ladder_board, ladder_step, observation_rows, LadderShape, Observer};
    use mtgsim::oracle::characteristics::get_effective_power;
    use mtgsim::types::effects::CounterKind;
    use mtgsim::autopilot::random::RandomDecisionProvider;

    /// A rung is the board it says, and a step leaves it so: the reading is of
    /// one board size, however many steps it took.
    #[test]
    fn a_step_leaves_a_rung_the_size_it_was_built() {
        let dp = RandomDecisionProvider::seeded(1);
        for (shape, counters) in [(LadderShape::BareCreatures, 0), (LadderShape::Anthem, 0), (LadderShape::Counters, 1)] {
            let (mut state, mut creatures) = ladder_board(shape, 100, &dp).unwrap();
            assert_eq!(state.battlefield.len(), 100);
            for step in 0..4 {
                ladder_step(&mut state, shape, 100, step, &mut creatures, &dp).unwrap();
            }
            assert_eq!(state.battlefield.len(), 100);
            assert!(creatures.iter().all(|id| state.battlefield[id].counter_count(CounterKind::PlusOnePlusOne) == counters));
        }
    }

    #[test]
    fn a_wipe_on_the_ladder_leaves_nothing() {
        let dp = RandomDecisionProvider::seeded(1);
        let shape = LadderShape::AWipe;
        let (mut state, mut creatures) = ladder_board(shape, 100, &dp).unwrap();

        ladder_step(&mut state, shape, 100, 0, &mut creatures, &dp).unwrap();

        assert!(state.battlefield.is_empty());
    }

    /// Each seat's carrier is what the rung's tokens enter under: Master
    /// Biomancer's counter is on them, and Sigarda is a source the sweep asks.
    #[test]
    fn the_token_shapes_enter_under_what_their_seats_carry() {
        let dp = RandomDecisionProvider::seeded(1);
        let shape = LadderShape::TokensUnderAReplacement;
        let (mut state, mut creatures) = ladder_board(shape, 100, &dp).unwrap();
        let carriers = creatures.clone();
        ladder_step(&mut state, shape, 100, 0, &mut creatures, &dp).unwrap();
        assert_eq!(state.battlefield.len(), 104);
        let countered = state.battlefield.keys().filter(|id| state.battlefield[id].counter_count(CounterKind::PlusOnePlusOne) == 1);
        assert_eq!(countered.count(), 100);
        assert!(carriers.iter().all(|id| state.battlefield[id].counter_count(CounterKind::PlusOnePlusOne) == 0));

        let (state, _) = ladder_board(LadderShape::TokensUnderACant, 100, &dp).unwrap();
        assert_eq!(state.restriction_ability_sources.len(), 4);

        let shape = LadderShape::TokensAsCopies;
        let (mut state, mut creatures) = ladder_board(shape, 100, &dp).unwrap();
        ladder_step(&mut state, shape, 100, 0, &mut creatures, &dp).unwrap();
        assert_eq!(state.battlefield.len(), 104);
        let copies = state.battlefield.keys().filter(|id| state.battlefield[id].entered_as.copy.is_some());
        assert_eq!(copies.count(), 100);
    }

    /// The census counts what the observer builds, so a band is the rows a
    /// policy would read.
    #[test]
    fn the_census_counts_the_rows_the_observer_builds() {
        let dp = RandomDecisionProvider::seeded(1);
        let (mut state, mut creatures) = ladder_board(LadderShape::DeathTriggers, 100, &dp).unwrap();
        ladder_step(&mut state, LadderShape::DeathTriggers, 100, 0, &mut creatures, &dp).unwrap();
        let observer = Observer::default();

        observer.observe(&state, 0);

        assert_eq!(observer.rows.borrow().len(), observation_rows(&state, 0));
    }

    /// The row is live: each seat's carrier reaches a plain Goblin beside it.
    #[test]
    fn the_anthem_shape_has_an_anthem() {
        let dp = RandomDecisionProvider::seeded(1);
        let plain_goblin = |shape| {
            let (state, creatures) = ladder_board(shape, 100, &dp).unwrap();
            get_effective_power(&state, creatures[1])
        };
        assert_eq!(plain_goblin(LadderShape::BareCreatures), Some(1));
        assert_eq!(plain_goblin(LadderShape::Anthem), Some(2));
    }

    #[test]
    fn a_death_on_the_ladder_resolves_a_trigger_for_each_seat() {
        let dp = RandomDecisionProvider::seeded(1);
        let shape = LadderShape::DeathTriggers;
        let (mut state, mut creatures) = ladder_board(shape, 100, &dp).unwrap();
        let triggers_before = state.diagnostics.triggers_placed();

        ladder_step(&mut state, shape, 100, 0, &mut creatures, &dp).unwrap();

        assert_eq!(state.battlefield.len(), 99);
        assert_eq!(state.diagnostics.triggers_placed() - triggers_before, shape.decisions_per_step() as u64);
        assert!(state.stack.is_empty(), "each resolved");
    }

    #[test]
    fn the_token_shape_makes_its_rung_from_an_empty_board() {
        let dp = RandomDecisionProvider::seeded(1);
        let shape = LadderShape::TokensInOneEvent;
        let (mut state, mut creatures) = ladder_board(shape, 100, &dp).unwrap();
        assert!(state.battlefield.is_empty());

        ladder_step(&mut state, shape, 100, 0, &mut creatures, &dp).unwrap();

        assert_eq!(state.battlefield.len(), 100);
    }
}

#[cfg(test)]
mod tests {
    use super::percentile;
    use mtgsim::cards::random_deck::{
        land_mana_colors, random_deck, BASIC_LANDS_PER_DECK, NONBASIC_LANDS_PER_DECK,
    };
    use mtgsim::cards::registry::CardRegistry;
    use mtgsim::objects::card_data::CardData;
    use mtgsim::types::card_types::{CardType, Supertype};
    use rand::{rngs::StdRng, SeedableRng};

    fn is_land(card: &CardData) -> bool {
        card.types.contains(&CardType::Land)
    }

    /// **The property the whole `--require` design rests on.** A reachability run
    /// and a timing run come from one binary, so an empty list has to leave the
    /// RNG stream and therefore the deck exactly as it was — otherwise every
    /// recorded number silently depends on whether the flag exists.
    #[test]
    fn an_empty_require_list_changes_no_deck() {
        let registry = CardRegistry::performance_pool();
        for seed in [1u64, 12345, 999] {
            let mut a = StdRng::seed_from_u64(seed);
            let mut b = StdRng::seed_from_u64(seed);
            // Two decks per game, so the check has to survive the second draw:
            // a stray RNG call in the first deck moves the second one too.
            for _ in 0..2 {
                let deck = random_deck(&registry, &mut a, &[], 1, 60);
                let same = random_deck(&registry, &mut b, &[], 1, 60);
                let names: Vec<&str> = deck.iter().map(|c| c.name.as_str()).collect();
                let same_names: Vec<&str> = same.iter().map(|c| c.name.as_str()).collect();
                assert_eq!(names, same_names, "seed {seed}");
                assert_eq!(deck.len(), 60);
            }
        }
    }

    /// A required **land** comes out of the nonbasic-land budget, not a nonland
    /// slot — otherwise requiring one would quietly make the deck 35/25 and move
    /// every number `PERFORMANCE_POOL` exists to measure.
    #[test]
    fn a_required_land_does_not_change_the_land_count() {
        use mtgsim::types::card_types::CardType;
        let registry = CardRegistry::performance_pool();
        let tundra = registry.create("Tundra").expect("in the performance pool");
        let mut with = StdRng::seed_from_u64(3);
        let mut without = StdRng::seed_from_u64(3);
        for _ in 0..10 {
            let a = random_deck(&registry, &mut with, std::slice::from_ref(&tundra), 1, 60);
            let b = random_deck(&registry, &mut without, &[], 1, 60);
            let lands = |d: &[std::sync::Arc<mtgsim::objects::card_data::CardData>]| {
                d.iter().filter(|c| c.types.contains(&CardType::Land)).count()
            };
            assert_eq!(a.len(), 60);
            assert_eq!(lands(&a), lands(&b), "the land count is untouched");
            assert!(a.iter().any(|c| c.name == "Tundra"));
        }
    }

    /// A required card is in every deck and the deck is still 60 cards — it
    /// replaces a nonland slot rather than adding one, so mana density is
    /// untouched. Nothing else about the deck bends toward it: the mana base
    /// below is what makes inclusion mean *castable*.
    #[test]
    fn a_required_card_is_in_every_deck_and_the_deck_stays_sixty() {
        let registry = CardRegistry::performance_pool();
        let cytoshape = registry.create("Cytoshape").expect("in the performance pool");
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..25 {
            let deck = random_deck(&registry, &mut rng, std::slice::from_ref(&cytoshape), 1, 60);
            assert_eq!(deck.len(), 60);
            assert!(
                deck.iter().any(|c| c.name == "Cytoshape"),
                "every deck contains the required card"
            );
        }
    }

    /// `--copies N` puts N of each required nonland in, and takes all N out of
    /// the nonland slots — the deck size and the land count are the ones every
    /// recorded baseline was measured at, or a heavy board is measuring two
    /// things at once. The RNG stream is untouched: the same seed draws the
    /// same deck at every `copies`, bar the slots the required cards overwrote.
    /// The required card is one the pool never deals, so every copy counted
    /// is a required one.
    #[test]
    fn copies_multiplies_the_required_card_and_nothing_else() {
        use mtgsim::types::card_types::CardType;
        let registry = CardRegistry::performance_pool();
        assert!(registry.create("Menacing Ogre").is_err(), "the pool never deals it");
        let ogre = CardRegistry::default_registry().create("Menacing Ogre").expect("registered");
        for copies in [1usize, 4, 8] {
            let mut rng = StdRng::seed_from_u64(29);
            let deck = random_deck(&registry, &mut rng, std::slice::from_ref(&ogre), copies, 60);
            assert_eq!(deck.len(), 60, "{copies} copies");
            assert_eq!(
                deck.iter().filter(|c| c.name == "Menacing Ogre").count(),
                copies,
                "{copies} copies"
            );
            let lands = deck.iter().filter(|c| c.types.contains(&CardType::Land)).count();
            assert_eq!(lands, 24, "the land count does not move: {copies} copies");
        }
    }

    /// The mana base: one basic of each type, `NONBASIC_LANDS_PER_DECK` draws,
    /// and every other land slot taps for all five colors. That last tier is
    /// what lets a forced `{1}{G}{U}` be cast in any deck, and it holds in both
    /// pools.
    #[test]
    fn every_deck_can_make_every_color_and_keeps_a_basic_of_each_type() {
        for registry in [CardRegistry::performance_pool(), CardRegistry::default_registry()] {
            let mut rng = StdRng::seed_from_u64(11);
            for _ in 0..10 {
                let deck = random_deck(&registry, &mut rng, &[], 1, 60);
                let lands: Vec<&CardData> =
                    deck.iter().map(|c| c.as_ref()).filter(|c| is_land(c)).collect();
                assert_eq!(lands.len(), 24, "36 nonlands, 24 lands");

                let basics: Vec<&str> = lands
                    .iter()
                    .filter(|c| c.supertypes.contains(&Supertype::Basic))
                    .map(|c| c.name.as_str())
                    .collect();
                assert_eq!(basics.len(), BASIC_LANDS_PER_DECK);
                for basic in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
                    assert!(basics.contains(&basic), "one {basic} in every deck");
                }

                let any_color = lands.iter().filter(|c| land_mana_colors(c).len() == 5).count();
                assert!(
                    any_color >= 24 - BASIC_LANDS_PER_DECK - NONBASIC_LANDS_PER_DECK,
                    "the fill tier taps for any color; got {any_color}"
                );
            }
        }
    }

    /// Nonlands are drawn from the whole pool, not a color-filtered slice of
    /// it: a deck holds cards of more colors than any two-color roll allowed.
    #[test]
    fn nonlands_are_drawn_from_the_whole_pool() {
        let registry = CardRegistry::performance_pool();
        let mut rng = StdRng::seed_from_u64(5);
        for _ in 0..10 {
            let deck = random_deck(&registry, &mut rng, &[], 1, 60);
            let colors: std::collections::HashSet<_> = deck
                .iter()
                .filter(|c| !is_land(c))
                .flat_map(|c| c.colors.iter().copied())
                .collect();
            assert!(colors.len() >= 3, "36 draws from the whole pool span colors; got {colors:?}");
        }
    }

    /// `--deck-size` scales the nonland ratio and nothing else, and 60 is the
    /// identity — the same deck, card for card, that every recorded table was
    /// measured on. The Commander-scale board is 100: 60 nonlands, 40 lands,
    /// the mana base's two fixed tiers untouched and the fill tier absorbing
    /// the rest.
    #[test]
    fn deck_size_scales_the_nonland_ratio_and_sixty_is_the_identity() {
        let registry = CardRegistry::performance_pool();
        let mut a = StdRng::seed_from_u64(7);
        let mut b = StdRng::seed_from_u64(7);
        assert_eq!(
            random_deck(&registry, &mut a, &[], 1, 60)
                .iter()
                .map(|c| c.name.clone())
                .collect::<Vec<_>>(),
            random_deck(&registry, &mut b, &[], 1, 60)
                .iter()
                .map(|c| c.name.clone())
                .collect::<Vec<_>>(),
        );

        let mut rng = StdRng::seed_from_u64(7);
        for (size, nonlands) in [(60usize, 36usize), (100, 60)] {
            let deck = random_deck(&registry, &mut rng, &[], 1, size);
            assert_eq!(deck.len(), size);
            assert_eq!(deck.iter().filter(|c| !is_land(c)).count(), nonlands);
            let lands: Vec<&CardData> =
                deck.iter().map(|c| c.as_ref()).filter(|c| is_land(c)).collect();
            assert_eq!(lands.len(), size - nonlands);
            assert_eq!(
                lands.iter().filter(|c| c.supertypes.contains(&Supertype::Basic)).count(),
                BASIC_LANDS_PER_DECK,
                "the basics tier is a count, not a share"
            );
        }
    }

    #[test]
    fn percentile_uses_nearest_rank_and_never_indexes_past_the_end() {
        let xs: Vec<f64> = (1..=100).map(|n| n as f64).collect();
        assert_eq!(percentile(&xs, 0.50), 50.0);
        assert_eq!(percentile(&xs, 0.99), 99.0);
        assert_eq!(percentile(&xs, 1.00), 100.0, "p100 is the max, not an overrun");
    }

    #[test]
    fn p99_collapses_onto_max_below_a_hundred_samples() {
        // Documented in `percentile`'s comment and asserted here so nobody
        // "fixes" the duplicate reading at --games 50 by interpolating.
        let xs: Vec<f64> = (1..=50).map(|n| n as f64).collect();
        assert_eq!(percentile(&xs, 0.99), percentile(&xs, 1.00));
    }

    #[test]
    fn percentile_handles_the_degenerate_inputs() {
        assert_eq!(percentile(&[], 0.99), 0.0, "no games run");
        assert_eq!(percentile(&[7.0], 0.50), 7.0, "one game is every percentile");
        // p0 would round rank to 0; the clamp keeps it on the first element.
        assert_eq!(percentile(&[3.0, 9.0], 0.0), 3.0);
    }
}
