//! The window drawn offscreen at the boards the review scenarios under
//! `tests/scenarios/` reach, as pictures to review: each board is set up for
//! its prompts, so no seed is hunted for them. `UPDATE_SNAPSHOTS=true cargo
//! test --test screenshots` redraws them. A plain run compares against the
//! committed PNGs, which holds on the machine that drew them: another GPU
//! draws a few pixels differently. `SKIP_SNAPSHOTS=true` plays every board
//! and runs the window to each picture's frame without drawing it, which is
//! how CI runs this: its runner has no GPU, and egui_kittest asks for one
//! only to draw.

#[path = "support/games.rs"]
mod games;
#[path = "support/window_by_rule.rs"]
mod window_by_rule;
#[path = "support/modes_asked.rs"]
mod modes_asked;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use devgui::app::{SessionHeader, draw};
use devgui::boards::Folders;
use devgui::bridge::{EngineHandle, GameSetup, ToWindow};
use devgui::editor::EditorInput;
use devgui::launch::Start;
use devgui::prompt::{Answer, BoardRef, Prompt, Reply};
use devgui::save::{Destination, Tools};
use devgui::session::Session;
use devgui::view_model::{Amount, Input, Key, Mode, ModeControl, Progress, WindowState};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResult, SnapshotResults};
use games::{from_board, next, play, spawn};

/// Each picture: the first prompt of a kind any review board reaches, with
/// any clicks made before it is drawn. Kept to what a review needs, since
/// each redraw commits every PNG again.
const PICTURES: [(&str, &str); 6] = [
    ("ChoosePriorityAction", "priority"),
    ("ManaAbilityWindow", "mana_window"),
    ("SelectRecipients", "targets"),
    ("DeclareAttackers", "attackers"),
    ("DeclareBlockers", "blockers"),
    ("AssignCombatDamage", "combat_damage"),
];

/// The review boards, in the order their prompts are taken.
const BOARDS: [&str; 3] = ["main.scenario", "blocks.scenario", "damage.scenario"];

/// The header's line and decision log for a review board.
fn header(board: &str) -> (String, PathBuf) {
    let stem = board.trim_end_matches(".scenario");
    (format!("scenario tests/scenarios/{board} · seed 0"), PathBuf::from(format!("boards/{stem}/seed-0.log")))
}

#[test]
fn the_window_at_each_kind_of_prompt_the_review_boards_reach() {
    let mut first: BTreeMap<&str, (WindowState, &str)> = BTreeMap::new();
    for board in BOARDS {
        window_by_rule::play_by_rule(play(from_board(board)), |state| {
            let Some(prompt) = &state.prompt else { return };
            let Some((_, name)) = PICTURES.iter().find(|(kind, _)| *kind == prompt.kind) else { return };
            // A priority prompt with a spell in reach, and blocks with two
            // blockers to choose between: with every seat the window's, a lone
            // block's yes or no comes first. Since MA-1's exact check no review
            // board offers two spells at once.
            let worth_it = match prompt.kind.as_str() {
                "ChoosePriorityAction" => prompt.options.len() >= 2,
                "DeclareBlockers" => prompt.options.len() >= 2,
                _ => true,
            };
            if worth_it && !first.contains_key(name) {
                first.insert(name, (clicked_once(state), board));
            }
        });
    }
    let mut results = SnapshotResults::new();
    for (name, (state, board)) in &first {
        results.add(picture(&partway(state.clone()), &header(board), None, name));
    }
    results.add(picture(&partway(panicked()), &header("main.scenario"), None, "engine_panic"));
    results.add(picture(&refused(), &header("refused.scenario"), None, "scenario_refused"));
    // The window's first question, after the setup actions: nothing to undo.
    let sample = "../mtgsim/scenarios/bolt-into-giant-growth.scenario";
    let line = (format!("scenario {sample} · seed 0"), PathBuf::from("boards/bolt-into-giant-growth/seed-0.log"));
    results.add(picture(&setup_stack(sample), &line, None, "setup_stack"));
    results.add(picture(&partway(blocks_rejected()), &header("reask.scenario"), None, "blocks_rejected"));
    let (state, board) = &first["priority"];
    let saved = Some(Ok("saved boards/main-turn-3/main-turn-3.scenario"));
    results.add(picture(&partway(state.clone()), &header(board), saved, "board_saved"));
    results.add(picture(&replaying(), &header("main.scenario"), None, "replaying"));
    results.add(clicked_picture(&with_savestates(state.clone()), &header(board), "Savestates", "savestates_menu"));
    let (state, board) = &first["targets"];
    let diverged = "the log diverges at answer 12: it chose player 7, which is not offered".to_string();
    results.add(picture(&WindowState { diverged: Some(diverged), ..partway(state.clone()) }, &header(board), None, "diverged"));
    let sample = "../mtgsim/scenarios/humility-opalescence.scenario";
    let line = (format!("scenario {sample} · seed 0"), PathBuf::from("boards/humility-opalescence/seed-0.log"));
    results.add(picture(&partway(why_open(sample)), &line, None, "why_panel"));
    let (blocks, mana) = (edited("blocks.scenario", "", ANGEL), edited("main.scenario", "Five-Color Land Fixture", "Mountain"));
    let line = |board: &str, edit: &str| (format!("scenario tests/scenarios/{board}, {edit} · seed 0"), PathBuf::new());
    let wall = why_on(&blocks, "Wall of Stone");
    results.add(picture(&partway(wall), &line("blocks.scenario", "Serra Angel edited in"), None, "why_blocks"));
    let bears = why_on(&mana, "Grizzly Bears");
    results.add(picture(&partway(bears), &line("main.scenario", "the five-color land edited to a Mountain"), None, "why_mana"));
    let sample = "../mtgsim/scenarios/bolt-into-giant-growth.scenario";
    let line = (format!("scenario {sample} · seed 0"), PathBuf::from("boards/bolt-into-giant-growth/seed-0.log"));
    results.add(picture(&partway(why_event(sample)), &line, None, "why_event"));
    results.add(picture(&partway(fizzled()), &header("fizzle.scenario"), None, "fizzle_log"));
    results.add(picture(&partway(not_offered_yet()), &header("hydra.scenario"), None, "mana_not_yet"));
    results.add(picture(&partway(why_long_title()), &header("hydra.scenario"), None, "why_long_title"));
    results.add(picture(&partway(why_prevented()), &header("hydra.scenario"), None, "why_prevented"));
    let waiting = partway(waiting());
    results.add(clicked_picture(&waiting, &header("waiting.scenario"), "Waiting (4)", "waiting"));
    results.add(hovered_picture(&waiting, &header("waiting.scenario"), "Flickerwisp", "hover"));
    results.add(picture(&partway(divided_on_the_stack()), &header("division.scenario"), None, "division_on_stack"));
    results.add(picture(&partway(division_resolving()), &header("division-resolving.scenario"), None, "division_resolving"));
    results.add(picture(&partway(finality_counter_row()), &header("finality-counter.scenario"), None, "finality_counter_words"));
    results.add(picture(&partway(cryptic_command_ticked()), &header("modes.scenario"), None, "modes"));
    results.add(picture(&partway(do_or_die_separating()), &header("piles.scenario"), None, "piles_separating"));
    results.add(picture(&partway(do_or_die_until(|prompt| prompt.kind == "ChoosePile")), &header("piles.scenario"), None, "piles_choosing"));
    let fixture = ("Pawprint Parade, a fixture, cast on a board the test builds".to_string(), PathBuf::new());
    results.add(picture(&partway(pawprint_parade_counted()), &fixture, None, "modes_counted"));
    results.add(editor_picture("four-seats-commander.scenario", &["Isamaru, Hound of Konda"], &[], 800.0, "editor"));
    results.add(editor_picture("holy-strength.scenario", &["precombat main", "Grizzly Bears [a]"], &[], 800.0, "editor_refused"));
    // Taller, to reach the third seat's commander damage.
    let refused_line = [EditorInput::Advanced(true), EditorInput::TypedLine("player 0: poison three".to_string()), EditorInput::AddTypedLine];
    results.add(editor_picture("four-seats-commander.scenario", &[], &refused_line, 1050.0, "editor_advanced"));
    let missing: Vec<&str> = PICTURES.iter().map(|(_, name)| *name).filter(|name| !first.contains_key(name)).collect();
    assert!(missing.is_empty(), "the review boards no longer reach {missing:?}");
}

/// The tools as a game partway through shows them: a question before this
/// one to go back to, and no savestate yet.
fn partway(state: WindowState) -> WindowState {
    WindowState { tools: Tools { undo_open: true, undo_answered: true, ..Tools::default() }, ..state }
}

/// Two savestates set, and a line left since: what the menu lists.
fn with_savestates(state: WindowState) -> WindowState {
    let destinations = vec![
        Destination::Savestate { at: 4, name: "Turn 2 · Precombat Main".to_string() },
        Destination::Savestate { at: 11, name: "Turn 3 · Declare Blockers".to_string() },
        Destination::Left(19),
    ];
    let state = partway(state);
    WindowState { tools: Tools { destinations, current: 23, ..state.tools.clone() }, ..state }
}

/// A rebuild on its way to a question: no board, the answers counted.
fn replaying() -> WindowState {
    let replaying = Progress { done: Arc::new(AtomicUsize::new(120)), of: 341 };
    partway(WindowState { replaying: Some(replaying), ..WindowState::default() })
}

/// The first click the rule would make, when it does not answer the prompt,
/// so a choice in progress shows.
fn clicked_once(state: &WindowState) -> WindowState {
    let mut after = state.clone();
    if let Some(input) = window_by_rule::inputs_by_rule(state).into_iter().find(|input| *input != Input::Done)
        && after.clone().input(input.clone()).is_none()
    {
        after.input(input);
    }
    after
}

/// What the window shows when the engine panics: an answer the validators refuse.
fn panicked() -> WindowState {
    let engine = spawn(from_board("main.scenario"));
    let mut state = WindowState::default();
    state.receive(next(&engine));
    engine.answers.send(Reply::Answer(Answer::Picks(vec![99]))).unwrap();
    state.receive(next(&engine));
    state
}

/// The window's first prompt on §5.3's sample: the stack its setup actions
/// built, player 0 holding priority over it with a Bolt left to cast.
fn setup_stack(sample: &str) -> WindowState {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let engine = spawn(GameSetup { scenario: Some(path), ..from_board("main.scenario") });
    let mut state = WindowState::default();
    state.receive(next(&engine));
    assert_eq!(state.board.as_ref().map(|board| board.stack.len()), Some(3), "the setup actions' stack");
    finish(engine);
    state
}

/// The why panel open on Serra Angel at the sample's first question: what
/// each layer did to it under Humility, and what reached it and did not
/// apply (`setup-architecture.md` §7c).
fn why_open(sample: &str) -> WindowState {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let engine = spawn(GameSetup { scenario: Some(path), ..from_board("main.scenario") });
    let mut state = WindowState::default();
    state.receive(next(&engine));
    let board = state.board.as_ref().expect("a board at the first question");
    let permanents = board.players.iter().flat_map(|player| &player.battlefield);
    let angel = permanents.map(|p| &p.card).find(|card| card.name == "Serra Angel").map(|card| card.id).expect("the Angel");
    engine.answers.send(state.input(Input::Why(BoardRef::Object(angel))).expect("a why at an open question")).unwrap();
    state.receive(next(&engine));
    assert!(state.why_view().is_some(), "the panel shows");
    finish(engine);
    state
}

/// The line SU-7's click script adds to `blocks.scenario`.
const ANGEL: &str = "battlefield: Serra Angel | controller 1, attacking player 0\n";

/// A review board with `from` replaced by `to`, or `to` added at its end when
/// `from` is empty: the edit a click script makes in the editor, written to a
/// file of its own.
fn edited(board: &str, from: &str, to: &str) -> PathBuf {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenarios").join(board)).unwrap();
    let text = if from.is_empty() { format!("{text}{to}") } else { text.replace(from, to) };
    let file = std::env::temp_dir().join(format!("devgui-picture-{}", board.replace(".scenario", "-edited.scenario")));
    std::fs::write(&file, text).unwrap();
    file
}

/// The why panel open on the card called `name` at the board's first
/// question: SU-7's section first, then what the layers did.
fn why_on(board: &Path, name: &str) -> WindowState {
    let engine = spawn(GameSetup { scenario: Some(board.to_path_buf()), ..from_board("main.scenario") });
    let mut state = WindowState::default();
    state.receive(next(&engine));
    let board = state.board.as_ref().expect("a board at the first question");
    let cards = board.players.iter().flat_map(|player| player.battlefield.iter().map(|p| &p.card).chain(&player.hand));
    let id = cards.into_iter().find(|card| card.name == name).map(|card| card.id).unwrap_or_else(|| panic!("no {name}"));
    engine.answers.send(state.input(Input::Why(BoardRef::Object(id))).expect("a why at an open question")).unwrap();
    state.receive(next(&engine));
    assert!(state.why_view().is_some_and(|view| view.sections[0].heading == "At this question"), "the panel shows");
    finish(engine);
    state
}

/// The why panel open on the event where Lightning Bolt deals its damage, on
/// §5.3's sample once its stack has resolved: read from a replay's trace,
/// stopped at the question then open (`setup-architecture.md` §7c, SU-8).
fn why_event(sample: &str) -> WindowState {
    let root = std::env::temp_dir().join("devgui-picture-why-event");
    let _ = std::fs::remove_dir_all(&root);
    let folders = Folders { logs: root.join("logs"), boards: root.join("boards"), ..Folders::default() };
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let start = Start::Game(GameSetup { scenario: Some(path), ..from_board("main.scenario") });
    let mut session = Session::start(start, folders, Arc::new(|| {}));
    let until = |session: &mut Session, done: &dyn Fn(&Session) -> bool| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !done(session) {
            assert!(std::time::Instant::now() < deadline, "{}", session.state.status());
            std::thread::sleep(std::time::Duration::from_millis(5));
            session.receive();
        }
    };
    let damage = loop {
        until(&mut session, &|session| session.state.prompt.is_some());
        if let Some(line) = session.state.log.iter().find(|line| line.text.starts_with("DamageDealt: Lightning Bolt")) {
            break line.event;
        }
        let pass = session.state.prompt.as_ref().and_then(|prompt| prompt.pass).expect("a priority question");
        session.input(Input::OptionButton(pass));
    };
    session.input(Input::WhyEvent(damage));
    until(&mut session, &|session| session.state.why_view().is_some_and(|view| view.title.starts_with("DamageDealt")));
    session.state.clone()
}

/// The why panel open on the log line where Protean Hydra enters with its
/// counters, on `hydra.scenario` once it has resolved: a title as long as
/// its line, which wraps in the panel rather than widening it over the board.
fn why_long_title() -> WindowState {
    why_on_hydra_line("ZoneChange: Protean Hydra (#1) [P0] Stack -> Battlefield", false)
}

/// The why panel open on the log line where the Hydra's effect prevents
/// Lightning Bolt's damage (CR 615.13), once player 1 has bolted it: the
/// batch the Bolt proposed its damage in, the prevention applied, and the
/// damage not performed. The counters coming off follow it in the log.
fn why_prevented() -> WindowState {
    why_on_hydra_line("DamagePrevented: 3 to Protean Hydra (#1)", true)
}

/// `hydra.scenario` played by the click script: Protean Hydra cast at X = 9,
/// paid with the five-color lands for green and then the Cubes, and, when `bolt`,
/// player 1's Lightning Bolt at it once it has resolved. Stops at the first
/// question whose log has a line starting `line`, and opens that line's why.
fn why_on_hydra_line(line: &str, bolt: bool) -> WindowState {
    let root = std::env::temp_dir().join(format!("devgui-picture-hydra-{bolt}"));
    let _ = std::fs::remove_dir_all(&root);
    let folders = Folders { logs: root.join("logs"), boards: root.join("boards"), ..Folders::default() };
    let mut session = Session::start(Start::Game(from_board("hydra.scenario")), folders, Arc::new(|| {}));
    let until = |session: &mut Session, done: &dyn Fn(&Session) -> bool| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !done(session) {
            assert!(std::time::Instant::now() < deadline, "{}", session.state.status());
            std::thread::sleep(std::time::Duration::from_millis(5));
            session.receive();
        }
    };
    let found = loop {
        until(&mut session, &|session| session.state.prompt.is_some());
        if let Some(found) = session.state.log.iter().find(|logged| logged.text.starts_with(line)) {
            break found.event;
        }
        let resolved = session.state.log.iter().any(|logged| logged.text.starts_with("ZoneChange: Protean Hydra (#1) [P0] Stack -> Battlefield"));
        let prompt = session.state.prompt.as_ref().expect("a question");
        let labeled = |label: &str| prompt.options.iter().position(|option| option.label.contains(label));
        let input = match prompt.kind.as_str() {
            "ChoosePriorityAction" if bolt && resolved && prompt.player == 1 => labeled("Cast Lightning Bolt").map(Input::OptionButton),
            "ChoosePriorityAction" => labeled("Cast Protean Hydra").or(prompt.pass).map(Input::OptionButton),
            "ChooseXValue" => {
                session.input(Input::Number(9));
                Some(Input::Done)
            }
            "ManaAbilityWindow" => labeled("Add {G}").or(labeled("Doubling Cube")).or(labeled("Mountain")).map(Input::OptionButton),
            "SelectRecipients" => labeled("Protean Hydra").map(Input::OptionButton),
            _ => None,
        };
        session.input(input.unwrap_or_else(|| panic!("nothing to take at {}", session.state.status())));
    };
    session.input(Input::WhyEvent(found));
    until(&mut session, &|session| session.state.why_view().is_some_and(|view| view.title.starts_with(line)));
    session.state.clone()
}

/// The window as Cryptoplasm's upkeep trigger doesn't resolve, on
/// `fizzle.scenario`: every seat passes, but player 0 bolts the trigger's
/// target, the Blood Artist, and the Artist's own trigger takes player 1.
/// The log says what each spell and ability targeted, and names the one
/// that didn't resolve by its source (CR 608.2b).
fn fizzled() -> WindowState {
    let engine = spawn(from_board("fizzle.scenario"));
    let mut state = WindowState::default();
    let mut bolted = false;
    loop {
        state.receive(next(&engine));
        if state.log.iter().any(|line| line.text.starts_with("AbilityFizzled")) {
            break;
        }
        let prompt = state.prompt.as_ref().unwrap_or_else(|| panic!("{}", state.status()));
        let labeled = |label: &str| prompt.options.iter().position(|option| option.label.contains(label));
        let stacked = state.board.as_ref().is_some_and(|board| !board.stack.is_empty());
        let pick = match prompt.kind.as_str() {
            "ChoosePriorityAction" if prompt.player == 0 && stacked && !bolted => {
                bolted = true;
                labeled("Lightning Bolt")
            }
            "SelectRecipients" => labeled("Blood Artist").or(labeled("Player 1")),
            "ManaAbilityWindow" => labeled("Mountain"),
            _ => None,
        };
        let input = Input::OptionButton(pick.or(prompt.pass).unwrap_or_else(|| panic!("nothing to take at {}", state.status())));
        engine.answers.send(state.input(input).expect("one option answers")).unwrap();
    }
    assert!(bolted, "the Bolt was cast");
    finish(engine);
    state
}

/// The click script's board, `hydra.scenario`: Protean Hydra cast with X =
/// 9, at the payment's first question. The window offers the seven
/// five-color lands, and shows the two Doubling Cubes greyed, not offered until
/// the pool holds their {3}.
fn not_offered_yet() -> WindowState {
    let engine = spawn(from_board("hydra.scenario"));
    let mut state = WindowState::default();
    loop {
        state.receive(next(&engine));
        let prompt = state.prompt.as_ref().unwrap_or_else(|| panic!("{}", state.status()));
        let input = match prompt.kind.as_str() {
            "ChoosePriorityAction" => Input::OptionButton(prompt.options.iter().position(|o| o.label.contains("Protean Hydra")).expect("the Hydra")),
            "ChooseXValue" => {
                state.input(Input::Number(9));
                Input::Done
            }
            "ManaAbilityWindow" => break,
            kind => panic!("{kind} before the payment"),
        };
        engine.answers.send(state.input(input).expect("one input answers")).unwrap();
    }
    assert_eq!(state.prompt_view().map(|view| view.not_offered_yet.len()), Some(2), "both Cubes, greyed");
    finish(engine);
    state
}

/// The click script's board, `waiting.scenario`: player 0 casts Blessed
/// Wine, then Banishing Light, its trigger targeting the Bears, then Final
/// Fortune, each passed to resolution, and the window stops at player 0's
/// next priority with the stack empty.
fn waiting() -> WindowState {
    let engine = spawn(from_board("waiting.scenario"));
    let mut state = WindowState::default();
    let mut to_cast = vec!["Blessed Wine", "Banishing Light", "Final Fortune"];
    loop {
        state.receive(next(&engine));
        let prompt = state.prompt.as_ref().unwrap_or_else(|| panic!("{}", state.status()));
        let stacked = state.board.as_ref().is_some_and(|board| !board.stack.is_empty());
        let ours = prompt.kind == "ChoosePriorityAction" && prompt.player == 0 && !stacked;
        if ours && to_cast.is_empty() {
            break;
        }
        let labeled = |label: &str| prompt.options.iter().position(|option| option.label.contains(label));
        let pick = match prompt.kind.as_str() {
            "ChoosePriorityAction" if ours => labeled(to_cast.remove(0)),
            "ManaAbilityWindow" => labeled("Plains").or(labeled("Mountain")),
            "SelectRecipients" => labeled("Grizzly Bears"),
            _ => None,
        };
        let input = Input::OptionButton(pick.or(prompt.pass).unwrap_or_else(|| panic!("nothing to take at {}", state.status())));
        engine.answers.send(state.input(input).expect("one option answers")).unwrap();
    }
    let shown = state.board_view().and_then(|board| board.waiting).map(|waiting| waiting.name);
    assert_eq!(shown.as_deref(), Some("Waiting (4)"), "{}", state.log.iter().map(|line| line.text.as_str()).collect::<Vec<_>>().join("
"));
    finish(engine);
    state
}

/// The click script's board, `division.scenario`: the window stopped at
/// player 1's priority over the spell, the question the split is for.
fn divided_on_the_stack() -> WindowState {
    let state = arc_lightning_until("division.scenario", |prompt| prompt.player == 1);
    let stack = state.board_view().map(|board| board.stack).expect("a board at the question");
    assert!(stack[0].detail.ends_with(" for 2, Player 1 for 1"), "{}", stack[0].detail);
    state
}

/// The click script's board, `division-resolving.scenario`: the question its
/// damage asks as it resolves, with the spell's row whole.
fn division_resolving() -> WindowState {
    let state = arc_lightning_until("division-resolving.scenario", |prompt| prompt.kind == "ChooseReplacementEffectToApply");
    let stack = state.board_view().map(|board| board.stack).expect("a board at the question");
    assert!(stack[0].title.starts_with("Arc Lightning") && !stack[0].title.contains("being cast"), "{}", stack[0].title);
    assert!(stack[0].detail.ends_with(" for 2, Player 1 for 1"), "{}", stack[0].detail);
    state
}

/// `board` played to the first question `stop` takes, with Arc Lightning cast
/// at the Bears for 2 and player 1 for 1 and every other priority passed.
fn arc_lightning_until(board: &str, stop: fn(&Prompt) -> bool) -> WindowState {
    let engine = spawn(from_board(board));
    let mut state = WindowState::default();
    loop {
        state.receive(next(&engine));
        let prompt = state.prompt.as_ref().unwrap_or_else(|| panic!("{}", state.status()));
        if stop(prompt) {
            break;
        }
        let labeled = |label: &str| prompt.options.iter().position(|option| option.label.contains(label));
        let (bears, player) = (labeled("Grizzly Bears"), labeled("Player 1"));
        let input = match prompt.kind.as_str() {
            "ChoosePriorityAction" => labeled("Arc Lightning").or(prompt.pass).map(Input::OptionButton),
            "ManaAbilityWindow" => labeled("Mountain").map(Input::OptionButton),
            "SelectRecipients" => {
                state.input(Input::OptionButton(bears.expect("the Bears are offered")));
                state.input(Input::OptionButton(player.expect("player 1 is offered")));
                Some(Input::Done)
            }
            "DivideAmong" => {
                state.input(Input::OneMore(bears.expect("the Bears are a bucket")));
                Some(Input::Done)
            }
            _ => None,
        };
        let input = input.unwrap_or_else(|| panic!("nothing to take at {}", state.status()));
        engine.answers.send(state.input(input).expect("one input answers")).unwrap();
    }
    finish(engine);
    state
}

/// The click script's board, `finality-counter.scenario`: the Bolt at the
/// Bears resolves and they die, and player 0 is asked which exile applies.
fn finality_counter_row() -> WindowState {
    let engine = spawn(from_board("finality-counter.scenario"));
    let mut state = WindowState::default();
    loop {
        state.receive(next(&engine));
        let prompt = state.prompt.as_ref().unwrap_or_else(|| panic!("{}", state.status()));
        if prompt.kind == "ChooseReplacementEffectToApply" {
            break;
        }
        let labeled = |label: &str| prompt.options.iter().position(|option| option.label.contains(label));
        let pick = match prompt.kind.as_str() {
            "ChoosePriorityAction" => labeled("Lightning Bolt"),
            "SelectRecipients" => labeled("Grizzly Bears"),
            "ManaAbilityWindow" => labeled("Mountain"),
            _ => None,
        };
        let input = Input::OptionButton(pick.or(prompt.pass).unwrap_or_else(|| panic!("nothing to take at {}", state.status())));
        engine.answers.send(state.input(input).expect("one option answers")).unwrap();
    }
    let view = state.prompt_view().expect("the question is open");
    let words = |label: &str| view.options.iter().find(|option| option.label.contains(label)).map(|option| option.what_it_does);
    assert_eq!(words("Rest in Peace"), Some(None), "a printed ability's label says it all");
    assert!(words("its finality counter").flatten().is_some_and(|words| words.contains("exile it instead")), "the counter's row");
    finish(engine);
    state
}

/// CR 509.1a's re-ask: the window declared its one Wall of Stone blocking
/// both Bears, and is asked again, told why.
fn blocks_rejected() -> WindowState {
    let engine = spawn(from_board("reask.scenario"));
    let mut state = WindowState::default();
    state.receive(next(&engine));
    state.input(Input::OptionButton(0));
    state.input(Input::OptionButton(1));
    engine.answers.send(state.input(Input::Done).expect("both blocks declared")).unwrap();
    state.receive(next(&engine));
    assert!(state.prompt.as_ref().is_some_and(|prompt| prompt.rejection_reason.is_some()), "the re-ask says why");
    finish(engine);
    state
}

/// The click script's board, `modes.scenario`: Cryptic Command cast in answer
/// to the Bolt, its first and third modes ticked, so the other two are greyed
/// and Done is live.
fn cryptic_command_ticked() -> WindowState {
    let engine = spawn(from_board("modes.scenario"));
    let mut state = WindowState::default();
    loop {
        state.receive(next(&engine));
        let prompt = state.prompt.as_ref().unwrap_or_else(|| panic!("{}", state.status()));
        if prompt.kind == "ChooseModes" {
            break;
        }
        let cryptic = prompt.options.iter().position(|option| option.label.contains("Cryptic Command"));
        let input = Input::OptionButton(cryptic.or(prompt.pass).unwrap_or_else(|| panic!("nothing to take at {}", state.status())));
        engine.answers.send(state.input(input).expect("one option answers")).unwrap();
    }
    tick(&mut state, &[1, 3]);
    let view = state.prompt_view().expect("the question is open");
    let live: Vec<bool> = view.modes.iter().map(|row| matches!(row.control, ModeControl::Checkbox { live: true, .. })).collect();
    assert_eq!(live, [true, false, true, false], "a ticked mode can be unticked; a third cannot be ticked");
    assert!(view.done.is_some_and(|done| done.live));
    finish(engine);
    state
}

/// The click script's board, `piles.scenario`: player 0 separating player
/// 1's creatures, the Hill Giant ticked for the first pile, so Done is live.
fn do_or_die_separating() -> WindowState {
    let mut state = do_or_die_until(|prompt| prompt.kind == "SeparateIntoPiles");
    let giant = state.prompt.as_ref().and_then(|prompt| prompt.options.iter().position(|option| option.label.contains("Hill Giant")));
    assert_eq!(state.input(Input::OptionButton(giant.expect("the Giant is offered"))), None, "a tick answers nothing yet");
    assert!(state.prompt_view().expect("the question is open").done.is_some_and(|done| done.live));
    state
}

/// `piles.scenario` played to the first question `stop` takes, every priority
/// passed, and the Hill Giant alone put in the first pile.
fn do_or_die_until(stop: fn(&Prompt) -> bool) -> WindowState {
    let engine = spawn(from_board("piles.scenario"));
    let mut state = WindowState::default();
    loop {
        state.receive(next(&engine));
        let prompt = state.prompt.as_ref().unwrap_or_else(|| panic!("{}", state.status()));
        if stop(prompt) {
            break;
        }
        let giant = prompt.options.iter().position(|option| option.label.contains("Hill Giant"));
        let input = match prompt.kind.as_str() {
            "ChoosePriorityAction" => prompt.pass.map(Input::OptionButton),
            "SeparateIntoPiles" => {
                state.input(Input::OptionButton(giant.expect("the Giant is offered")));
                Some(Input::Done)
            }
            _ => None,
        };
        let input = input.unwrap_or_else(|| panic!("nothing to take at {}", state.status()));
        engine.answers.send(state.input(input).expect("one input answers")).unwrap();
    }
    finish(engine);
    state
}

/// The Pawprint Parade fixture's question, its first mode ticked twice: two
/// pawprints spent of three, so the two-pawprint mode is greyed and each
/// one-pawprint count can take one more.
fn pawprint_parade_counted() -> WindowState {
    let mut state = modes_asked::pawprint_parade().window();
    tick(&mut state, &[1, 1]);
    let view = state.prompt_view().expect("the question is open");
    let controls: Vec<&ModeControl> = view.modes.iter().map(|row| &row.control).collect();
    assert!(matches!(controls[..], [
        ModeControl::Count(Amount { value: 2, can_raise: true, .. }),
        ModeControl::Checkbox { ticked: false, live: false, .. },
        ModeControl::Count(Amount { value: 0, can_raise: true, .. }),
    ]), "{controls:?}");
    state
}

/// The modes printed at `places` ticked in order, each by its digit key, which
/// is that mode's click.
fn tick(state: &mut WindowState, places: &[u8]) {
    for &place in places {
        let before = state.selection.clone();
        assert_eq!(state.input(Input::Key { key: Key::Digit(place), repeat: false }), None);
        assert_ne!(state.selection, before, "mode {place} was not ticked");
    }
}

/// Close a game waiting on the window and let its thread end, so none is
/// still unwinding when the test process exits.
fn finish(engine: EngineHandle) {
    let EngineHandle { answers, thread, .. } = engine;
    drop(answers);
    thread.join().expect("a superseded game's thread ends without panicking");
}

/// What the window shows when the file does not load.
fn refused() -> WindowState {
    let path = std::env::temp_dir().join("devgui-picture-refused.scenario");
    std::fs::write(&path, "turn 3\nstep precombat main\nbattlefield: Grizzly Bears | controller 0, attacking player 1\n").unwrap();
    let engine = spawn(GameSetup { scenario: Some(path), ..from_board("main.scenario") });
    let message = next(&engine);
    assert!(matches!(message, ToWindow::Refused { .. }), "{message:?}");
    let mut state = WindowState::default();
    state.receive(message);
    state
}

/// The picture `harness` shows, unless `SKIP_SNAPSHOTS` is set.
fn snapshot(harness: &mut Harness<'_>, name: &str) -> SnapshotResult {
    if std::env::var_os("SKIP_SNAPSHOTS").is_some() {
        return Ok(());
    }
    harness.try_snapshot(name)
}

fn picture(state: &WindowState, line: &(String, PathBuf), saved: Option<Result<&str, &str>>, name: &str) -> SnapshotResult {
    let mut harness = game_window(state, line, saved);
    if state.replaying.is_some() {
        // A replay's count repaints on a timer, so its window never settles.
        harness.run_steps(4);
    } else {
        harness.run();
    }
    snapshot(&mut harness, name)
}

/// The game's window with the button or header called `label` clicked
/// open: the header's menu of savestates, the Waiting panel.
fn clicked_picture(state: &WindowState, line: &(String, PathBuf), label: &str, name: &str) -> SnapshotResult {
    let mut harness = game_window(state, line, None);
    harness.run();
    harness.get_by_label(label).click();
    harness.run();
    snapshot(&mut harness, name)
}

/// The game's window with the pointer resting on the one thing whose label
/// has `label` in it, so its hover is open: the card now beside it as printed.
fn hovered_picture(state: &WindowState, line: &(String, PathBuf), label: &str, name: &str) -> SnapshotResult {
    let mut harness = game_window(state, line, None);
    harness.run();
    harness.get_by_label_contains(label).hover();
    harness.run();
    snapshot(&mut harness, name)
}

fn game_window<'a>(state: &'a WindowState, (line, log): &'a (String, PathBuf), saved: Option<Result<&'a str, &'a str>>) -> Harness<'a> {
    let tools = Some(state.tools_view());
    let header = SessionHeader { mode: Mode::Play, line, log: Some(log), playing: true, reloadable: true, message: saved, files: &[], tools };
    Harness::builder().with_size([1280.0, 800.0]).build_ui(move |ui| {
        draw(ui, state, &header, None);
    })
}

/// The editor on a sample, after a click on each named step or card, then
/// `inputs`, and "bear" typed into the search with Grizzly Bears chosen. The
/// session reads the file and writes nothing.
fn editor_picture(sample: &str, clicks: &[&str], inputs: &[EditorInput], height: f32, name: &str) -> SnapshotResult {
    // As `cargo run -- --edit ../mtgsim/scenarios/<sample>` names it, from `devgui/`.
    let path = Path::new("../mtgsim/scenarios").join(sample);
    let mut session = Session::start(Start::Edit(Some(path)), Folders::default(), Arc::new(|| {}));
    for clicked in clicks {
        let view = session.editor.view();
        let step = view.steps.iter().find(|step| step.label == *clicked).map(|step| step.input.clone());
        let cards = view.seats.iter().flat_map(|seat| seat.zones.iter().flat_map(|zone| &zone.cards));
        let card = cards.filter(|card| card.title.ends_with(*clicked)).map(|card| card.input.clone()).next();
        let input = step.or(card).unwrap_or_else(|| panic!("{sample} shows no {clicked}"));
        session.input(Input::Editor(input));
    }
    for input in inputs {
        session.input(Input::Editor(input.clone()));
    }
    session.input(Input::Editor(EditorInput::Search("bear".to_string())));
    let bears = session.editor.view().search.results.into_iter().find(|result| result.label == "Grizzly Bears").map(|result| result.input);
    session.input(Input::Editor(bears.unwrap_or_else(|| panic!("no Grizzly Bears to choose"))));
    let view = session.editor.view();
    let header = SessionHeader { mode: Mode::Edit, line: "", log: None, playing: false, reloadable: false, message: None, files: &session.files, tools: None };
    let mut harness = Harness::builder().with_size([1280.0, height]).build_ui(|ui| {
        draw(ui, &WindowState::default(), &header, Some(&view));
    });
    harness.run();
    snapshot(&mut harness, name)
}
