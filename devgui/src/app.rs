//! The egui drawing: lays out what `view_model` and `editor` built and hands
//! each click to the `Session`. It decides nothing, so it is reviewed by
//! running it.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;

use crate::boards::{Folders, ListedFile};
use crate::editor::{
    CardButton, CardEdit, EditButton, EditorInput, EditorView, SaveAsView, SearchView, SeatEdit, Stepper, TextLine, Typed, TypedLineView,
};
use crate::launch::Start;
use crate::session::Session;
use crate::view_model::{
    Amount, BoardView, DIVERGED, Input, Item, Key, Mode, ModeControl, ModeRow, NO_SAVESTATES, NumberField, OptionButton, PromptView,
    SeatButton, ToolButton, ToolsView, TypeLineView, TypeWordView, WhyView, WindowState, ZoneView,
};

/// Every scroll area fills its panel's width, so its bar stays at the
/// panel's edge: one that shrinks to its content follows the widest row on
/// screen, which under `show_rows` changes as the list scrolls.
const FILL_THE_WIDTH: [bool; 2] = [false, true];

pub struct DevGui {
    session: Session,
}

impl DevGui {
    pub fn new(start: Start, wake: Arc<dyn Fn() + Send + Sync>) -> DevGui {
        DevGui { session: Session::start(start, Folders::default(), wake) }
    }
}

impl eframe::App for DevGui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.session.tick(ui.ctx().input(|input| input.time));
        self.session.receive();
        let session = &self.session;
        let header = SessionHeader {
            mode: session.mode,
            line: &session.start_line,
            log: session.log_path.as_deref(),
            playing: session.setup.is_some() || session.state.refused.is_some(),
            reloadable: session.setup.as_ref().is_some_and(|setup| setup.scenario.is_some()),
            message: session.message.as_ref().map(|message| message.as_ref().map(String::as_str).map_err(String::as_str)),
            files: &session.files,
            tools: session.setup.is_some().then(|| session.state.tools_view()),
        };
        let editor = (session.mode == Mode::Edit).then(|| session.editor.view());
        for input in draw(ui, &session.state, &header, editor.as_ref()) {
            self.session.input(input);
        }
    }
}

/// What the header says of the session, beside the board.
pub struct SessionHeader<'a> {
    pub mode: Mode,
    /// The game's seed and start.
    pub line: &'a str,
    /// The game's decision log.
    pub log: Option<&'a Path>,
    /// A game has started, or was refused: the header says which.
    pub playing: bool,
    /// A scenario's game, which Reload builds again from its file.
    pub reloadable: bool,
    /// The last save or open: where it went, or why it could not.
    pub message: Option<Result<&'a str, &'a str>>,
    /// The boards and scenarios the header's list opens.
    pub files: &'a [ListedFile],
    /// The game's tools, once a game has started.
    pub tools: Option<ToolsView>,
}

/// The whole window, the game's or the editor's; the inputs the player made
/// this frame.
pub fn draw(ui: &mut egui::Ui, state: &WindowState, header: &SessionHeader, editor: Option<&EditorView>) -> Vec<Input> {
    // A shortcut answers the game's prompt, so the editor takes none.
    let mut inputs = if editor.is_none() { keys(ui.ctx()) } else { Vec::new() };
    for left in [state.settling_for(), state.board_settling_for()].into_iter().flatten() {
        // What a beat greys comes back when it ends, mouse or no mouse.
        ui.ctx().request_repaint_after(Duration::from_secs_f64(left));
    }
    if state.replaying.is_some() {
        // The replay's count moves with no message to wake the window.
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }
    let board = editor.is_none().then(|| state.board_view()).flatten();
    egui::Panel::top("header").show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [(Mode::Play, "Play"), (Mode::Edit, "Edit")] {
                if ui.selectable_label(header.mode == mode, label).clicked() && header.mode != mode {
                    inputs.push(Input::Mode(mode));
                }
            }
            // Beside the switch, where the mode's own controls never move it.
            ui.push_id("open", |ui| {
                ui.menu_button("Open…", |ui| {
                    for (i, file) in header.files.iter().enumerate() {
                        if ui.button(&file.label).clicked() {
                            inputs.push(Input::Editor(EditorInput::Open(i)));
                            ui.close();
                        }
                    }
                })
            });
            ui.separator();
            match editor {
                Some(view) => editor_header(ui, view, &mut inputs),
                None => game_header(ui, state, board.as_ref(), header, &mut inputs),
            }
            match header.message {
                Some(Ok(done)) => {
                    ui.weak(done);
                }
                Some(Err(failed)) => {
                    ui.colored_label(ui.visuals().error_fg_color, failed);
                }
                None => {}
            }
        });
    });
    match editor {
        Some(view) => editor_panels(ui, view, &mut inputs),
        None => game_panels(ui, state, board.as_ref(), header, &mut inputs),
    }
    inputs
}

fn game_header(ui: &mut egui::Ui, state: &WindowState, board: Option<&BoardView>, header: &SessionHeader, inputs: &mut Vec<Input>) {
    if !header.playing {
        ui.weak("No game yet: the editor's Play starts its board.");
        return;
    }
    // Every button first, each drawn whether or not it can act, where nothing
    // before it changes width: a replay's status and a board's line come and
    // go, and a double click's second half would land on whatever moved
    // under it.
    if header.reloadable && ui.button("Reload").clicked() {
        inputs.push(Input::Reload);
    }
    if let Some(tools) = &header.tools {
        tool_button(ui, &tools.undo, inputs);
        tool_button(ui, &tools.savestate, inputs);
        ui.push_id("savestates", |ui| {
            ui.menu_button("Savestates", |ui| {
                if tools.menu.is_empty() {
                    ui.weak(NO_SAVESTATES);
                }
                for entry in &tools.menu {
                    if ui.add_enabled(entry.live, egui::Button::new(&entry.label)).clicked() {
                        inputs.push(entry.input.clone());
                        ui.close();
                    }
                }
            })
        });
    }
    let mut full_control = state.full_control;
    if ui.checkbox(&mut full_control, "Full control").changed() {
        inputs.push(Input::FullControl(full_control));
    }
    if header.reloadable && ui.button("Edit the scenario").clicked() {
        inputs.push(Input::EditTheScenario);
    }
    let at_a_board = state.board.is_some();
    if ui.add_enabled(at_a_board, egui::Button::new("Save board as scenario")).clicked() {
        inputs.push(Input::SaveBoard);
    }
    if ui.add_enabled(at_a_board, egui::Button::new("Edit this board")).clicked() {
        inputs.push(Input::EditThisBoard);
    }
    if let Some(why) = header.tools.as_ref().and_then(|tools| tools.undo_off) {
        ui.weak(why);
    }
    ui.separator();
    ui.strong(state.status());
    if let Some(board) = board {
        ui.separator();
        ui.label(&board.header);
    }
    ui.separator();
    match header.log {
        Some(log) => ui.weak(format!("{} · decision log {}", header.line, log.display())),
        None => ui.weak(header.line),
    };
    if let Some(failed) = &state.unwritten {
        ui.colored_label(ui.visuals().error_fg_color, failed);
    }
}

fn game_panels(ui: &mut egui::Ui, state: &WindowState, board: Option<&BoardView>, header: &SessionHeader, inputs: &mut Vec<Input>) {
    egui::Panel::bottom("prompt").show(ui, |ui| {
        if let Some((refusal, message)) = &state.refused {
            ui.colored_label(ui.visuals().error_fg_color, format!("{}:", refusal.heading()));
            ui.monospace(message);
            ui.weak(refusal.hint());
        } else if let Some(message) = &state.panic {
            ui.colored_label(ui.visuals().error_fg_color, "The engine thread panicked:");
            ui.monospace(message);
            if let Some(log) = header.log {
                ui.weak(format!("The decision log {} holds this game's seed and every answer up to here: attach it to the report.", log.display()));
            }
            if header.reloadable {
                ui.weak("Reload starts the scenario again.");
            }
        } else if let Some(prompt) = state.prompt_view() {
            if let Some(message) = &state.diverged {
                ui.colored_label(ui.visuals().warn_fg_color, DIVERGED[0]);
                ui.monospace(message);
                ui.weak(DIVERGED[1]);
                ui.separator();
            }
            ui.push_id(prompt.serial, |ui| prompt_panel(ui, &prompt, inputs));
        } else if header.playing {
            ui.weak(state.status());
        }
    });
    egui::Panel::right("side").default_size(380.0).show(ui, |ui| {
        if let Some(board) = board {
            side_panel(ui, board, inputs);
        }
        ui.separator();
        ui.strong("Log");
        let row_height = ui.text_style_height(&egui::TextStyle::Body);
        egui::ScrollArea::vertical().auto_shrink(FILL_THE_WIDTH).stick_to_bottom(true).show_rows(ui, row_height, state.log.len(), |ui, rows| {
            // One text line a row, as `show_rows` counts them; the whole line on hover.
            for line in &state.log[rows] {
                let response = ui.add(egui::Label::new(&line.text).truncate().sense(egui::Sense::click()));
                if response.secondary_clicked() {
                    inputs.push(Input::WhyEvent(line.event));
                }
                if let Some(hint) = state.log_hint() {
                    response.on_hover_text(hint);
                }
            }
        });
    });
    if let Some(why) = state.why_view() {
        // A panel widens to whatever inside it cannot wrap, so everything in
        // it wraps; a drag on its edge widens it as far as half the room the
        // log leaves, and the board keeps the rest.
        let half = ui.available_width() / 2.0;
        egui::Panel::left("why").default_size(400.0).max_size(half).show(ui, |ui| why_panel(ui, &why, inputs));
    }
    egui::CentralPanel::default().show(ui, |ui| {
        let Some(board) = board else {
            ui.weak(if header.playing { state.no_board() } else { "No game yet." });
            return;
        };
        // Both ways: a zone wraps first, and what cannot wrap scrolls.
        egui::ScrollArea::both().auto_shrink(FILL_THE_WIDTH).show(ui, |ui| {
            for seat in &board.seats {
                // A collapsing header's id is its label, and every seat has a "Creatures".
                ui.push_id(seat.player.target, |ui| {
                    item(ui, &seat.player, inputs);
                    for zone in &seat.zones {
                        zone_view(ui, zone, inputs);
                    }
                });
                ui.separator();
            }
        });
    });
}

fn editor_header(ui: &mut egui::Ui, view: &EditorView, inputs: &mut Vec<Input>) {
    // The buttons before the source, whose words change at the first Save.
    for button in [&view.undo, &view.play, &view.save] {
        edit_button(ui, button, inputs);
    }
    save_as(ui, &view.save_as, inputs);
    if ui.button("Copy as text").clicked() {
        ui.ctx().copy_text(view.text.to_string());
    }
    edit_button(ui, &view.advanced, inputs);
    ui.weak(&view.source);
    for why in view.unsaid.into_iter().chain(view.save_as.refusal) {
        ui.colored_label(ui.visuals().warn_fg_color, why);
    }
}

/// Save as's field, which keeps its width whatever is typed, so nothing
/// after it moves, and its button, which Enter presses too.
fn save_as(ui: &mut egui::Ui, save_as: &SaveAsView, inputs: &mut Vec<Input>) {
    let mut name = save_as.name.to_string();
    let field = egui::TextEdit::singleline(&mut name).id_salt("save as").desired_width(170.0).hint_text("a new board's name");
    let response = ui.add(field);
    let entered = response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    let typed = name != save_as.name;
    if typed {
        inputs.push(Input::Editor(EditorInput::SaveAsName(name)));
    }
    let clicked = ui.add_enabled(save_as.save.live, egui::Button::new(&save_as.save.label)).clicked();
    // A name typed and entered in one frame goes too, though the view was
    // built before it: the session checks the name either way.
    if (clicked && save_as.save.live) || (entered && (save_as.save.live || typed)) {
        inputs.push(Input::Editor(save_as.save.input.clone()));
    }
}

/// The board editor: the names to search on the right, the loader's verdict
/// and the card being edited below, and the board between them.
fn editor_panels(ui: &mut egui::Ui, view: &EditorView, inputs: &mut Vec<Input>) {
    egui::Panel::right("search").default_size(300.0).show(ui, |ui| search_panel(ui, &view.search, inputs));
    egui::Panel::bottom("card").default_size(330.0).show(ui, |ui| {
        match &view.refusal {
            Some(refusal) => {
                ui.colored_label(ui.visuals().error_fg_color, "The loader refuses this board:");
                ui.monospace(refusal);
                ui.weak("What it names is outlined. Play waits for a board the loader accepts; Save keeps this one.");
            }
            None => {
                ui.weak("The loader accepts this board.");
            }
        }
        ui.separator();
        match &view.card {
            Some(card) => card_panel(ui, card, inputs),
            None => {
                ui.weak("Click a card to edit its words. Choose a name in the search, and a zone's + puts it there.");
            }
        }
    });
    egui::CentralPanel::default().show(ui, |ui| {
        // Both ways: a row wraps first, and what cannot wrap scrolls.
        egui::ScrollArea::both().id_salt("board").auto_shrink(FILL_THE_WIDTH).show(ui, |ui| {
            if !view.comments.is_empty() {
                egui::CollapsingHeader::new("The file's comments, kept on every save").id_salt("comments").show(ui, |ui| {
                    for line in view.comments {
                        ui.monospace(line);
                    }
                });
            }
            facts(ui, view, inputs);
            if let Some(typed) = &view.typed_line {
                typed_line(ui, typed, inputs);
            }
            ui.separator();
            for seat in &view.seats {
                ui.push_id(("seat", seat.seat), |ui| seat_edit(ui, seat, inputs));
                ui.separator();
            }
            if !view.texts.is_empty() {
                ui.strong("Shown as text: kept on every save, changed in the file");
                for text in &view.texts {
                    text_line(ui, text, inputs);
                }
            }
        });
    });
}

fn facts(ui: &mut egui::Ui, view: &EditorView, inputs: &mut Vec<Input>) {
    ui.horizontal_wrapped(|ui| {
        for stepper in &view.facts {
            stepper_ui(ui, stepper, inputs);
            ui.separator();
        }
        ui.label("Seed");
        // Text, since a seed is any u64 and a drag value holds an f64, which
        // rounds a clock's seed; what does not read as one is not sent.
        let mut seed = view.seed.to_string();
        ui.add(egui::TextEdit::singleline(&mut seed).id_salt("seed").desired_width(170.0));
        if let Ok(typed) = seed.trim().parse::<u64>()
            && typed != view.seed
        {
            inputs.push(Input::Editor(EditorInput::Seed(typed)));
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Active");
        for button in &view.active {
            edit_button(ui, button, inputs);
        }
        ui.separator();
        ui.label("Step");
        let current = view.steps.iter().find(|step| step.on).map_or("", |step| step.label.as_str());
        egui::ComboBox::from_id_salt("step").width(170.0).selected_text(current).show_ui(ui, |ui| {
            for step in &view.steps {
                if ui.selectable_label(step.on, &step.label).clicked() && step.live {
                    inputs.push(Input::Editor(step.input.clone()));
                }
            }
        });
    });
}

/// The typed field and its Add, which Enter presses too, with why the line
/// in it was not added.
fn typed_line(ui: &mut egui::Ui, typed: &TypedLineView, inputs: &mut Vec<Input>) {
    ui.horizontal(|ui| {
        ui.label("A line of the file");
        let mut line = typed.line.to_string();
        let field = egui::TextEdit::singleline(&mut line).id_salt("typed line").desired_width(420.0).hint_text("player 1: poison 3");
        let response = ui.add(field);
        let entered = response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        if entered {
            // The next line goes in the same field.
            response.request_focus();
        }
        // A line pasted and entered in one frame is added, though the view
        // was built before it.
        let can_enter = typed.add.live || (line != typed.line && !line.trim().is_empty());
        if line != typed.line {
            inputs.push(Input::Editor(EditorInput::TypedLine(line)));
        }
        let added = ui.add_enabled(typed.add.live, egui::Button::new(&typed.add.label)).clicked();
        if (added && typed.add.live) || (entered && can_enter) {
            inputs.push(Input::Editor(typed.add.input.clone()));
        }
    });
    if let Some(refusal) = typed.refusal {
        ui.colored_label(ui.visuals().error_fg_color, refusal);
    }
}

fn seat_edit(ui: &mut egui::Ui, seat: &SeatEdit, inputs: &mut Vec<Input>) {
    ui.horizontal_wrapped(|ui| {
        if seat.refused {
            ui.colored_label(ui.visuals().error_fg_color, &seat.title);
        } else {
            ui.strong(&seat.title);
        }
        stepper_ui(ui, &seat.life, inputs);
        for word in &seat.words {
            text_line(ui, word, inputs);
        }
    });
    for row in &seat.rows {
        ui.horizontal_wrapped(|ui| {
            if !row.label.is_empty() {
                ui.label(row.label);
            }
            for button in &row.buttons {
                edit_button(ui, button, inputs);
            }
            // Each whole, wherever the row wraps.
            for stepper in &row.steppers {
                ui.horizontal(|ui| stepper_ui(ui, stepper, inputs));
            }
        });
    }
    for zone in &seat.zones {
        ui.horizontal_wrapped(|ui| {
            ui.label(&zone.title);
            edit_button(ui, &zone.put, inputs);
            if let Some(shuffled) = &zone.shuffled {
                edit_button(ui, shuffled, inputs);
            }
            for card in &zone.cards {
                card_button(ui, card, inputs);
            }
        });
    }
}

/// A card's line: outlined when the loader's refusal names it, filled while
/// it is edited. One widget, so a zone's row wraps before it.
fn card_button(ui: &mut egui::Ui, card: &CardButton, inputs: &mut Vec<Input>) {
    let text = if card.detail.is_empty() { card.title.clone() } else { format!("{}\n{}", card.title, card.detail) };
    let visuals = ui.visuals();
    let stroke = if card.refused {
        egui::Stroke::new(2.5, visuals.error_fg_color)
    } else if card.live {
        egui::Stroke::new(1.5, visuals.selection.stroke.color)
    } else {
        egui::Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color)
    };
    let sense = if card.live { egui::Sense::click() } else { egui::Sense::hover() };
    if ui.add(egui::Button::new(text).selected(card.edited).stroke(stroke).sense(sense)).clicked() && card.live {
        inputs.push(Input::Editor(card.input.clone()));
    }
}

fn card_panel(ui: &mut egui::Ui, card: &CardEdit, inputs: &mut Vec<Input>) {
    ui.monospace(&card.text);
    egui::ScrollArea::vertical().id_salt("card").auto_shrink(FILL_THE_WIDTH).show(ui, |ui| {
        for row in &card.rows {
            ui.horizontal_wrapped(|ui| {
                if !row.label.is_empty() {
                    ui.strong(row.label);
                }
                if let Some(note) = &row.note {
                    ui.label(note);
                }
                for button in &row.buttons {
                    edit_button(ui, button, inputs);
                }
                if let [stepper] = row.steppers.as_slice() {
                    stepper_ui(ui, stepper, inputs);
                }
            });
            // The counter kinds: a grid, so each stays whole.
            if row.steppers.len() > 1 {
                egui::Grid::new(row.label).show(ui, |ui| {
                    for (i, stepper) in row.steppers.iter().enumerate() {
                        ui.horizontal(|ui| stepper_ui(ui, stepper, inputs));
                        if i % 6 == 5 {
                            ui.end_row();
                        }
                    }
                });
            }
        }
    });
}

fn search_panel(ui: &mut egui::Ui, search: &SearchView, inputs: &mut Vec<Input>) {
    ui.strong("Search");
    let mut query = search.query.to_string();
    ui.add(egui::TextEdit::singleline(&mut query).id_salt("search").hint_text("part of a card's name"));
    if query != search.query {
        inputs.push(Input::Editor(EditorInput::Search(query)));
    }
    match search.chosen {
        Some(name) => ui.label(format!("{name}: a zone's + puts it there")),
        None => ui.weak("Choose a name; a zone's + puts it there."),
    };
    // One button a row, as `show_rows` counts them; a long name truncated.
    let row_height = ui.spacing().interact_size.y;
    egui::ScrollArea::vertical().id_salt("results").auto_shrink(FILL_THE_WIDTH).show_rows(ui, row_height, search.results.len(), |ui, rows| {
        for result in &search.results[rows] {
            if ui.add(egui::Button::selectable(result.on, result.label.as_str()).truncate()).clicked() && result.live {
                inputs.push(Input::Editor(result.input.clone()));
            }
        }
    });
}

/// A word or line shown as its text, with the button that removes it.
fn text_line(ui: &mut egui::Ui, text: &TextLine, inputs: &mut Vec<Input>) {
    ui.horizontal(|ui| {
        if text.refused {
            ui.colored_label(ui.visuals().error_fg_color, &text.text);
        } else {
            ui.monospace(&text.text);
        }
        if ui.small_button("×").on_hover_text("Remove").clicked() {
            inputs.push(Input::Editor(text.remove.clone()));
        }
    });
}

/// A number between "−" and "+", and a field to type it into when it has one.
fn stepper_ui(ui: &mut egui::Ui, stepper: &Stepper, inputs: &mut Vec<Input>) {
    if !stepper.label.is_empty() {
        ui.label(&stepper.label);
    }
    if ui.add_enabled(stepper.lower.is_some(), egui::Button::new("−")).clicked()
        && let Some(input) = &stepper.lower
    {
        inputs.push(Input::Editor(input.clone()));
    }
    match stepper.typed {
        Some(Typed { field, value, min, max }) => {
            let mut typed = value;
            // Kept as the board says it, even out of the field's range.
            ui.push_id(field, |ui| ui.add(egui::DragValue::new(&mut typed).range(min..=max).clamp_existing_to_range(false)));
            if typed != value {
                inputs.push(Input::Editor(EditorInput::NumberTyped(field, typed)));
            }
        }
        None => {
            ui.strong(&stepper.value);
        }
    }
    if ui.add_enabled(stepper.raise.is_some(), egui::Button::new("+")).clicked()
        && let Some(input) = &stepper.raise
    {
        inputs.push(Input::Editor(input.clone()));
    }
}

/// A button whose click sends its input while that changes something; a
/// current choice shows selected.
fn edit_button(ui: &mut egui::Ui, button: &EditButton, inputs: &mut Vec<Input>) {
    let clicked = ui.add_enabled(button.live || button.on, egui::Button::new(&button.label).selected(button.on)).clicked();
    if clicked && button.live {
        inputs.push(Input::Editor(button.input.clone()));
    }
}

/// The stack, empty or not, then each other shared zone that holds anything,
/// then what is waiting, if anything, under a header that starts closed.
fn side_panel(ui: &mut egui::Ui, board: &BoardView, inputs: &mut Vec<Input>) {
    ui.strong("Stack, top first");
    if board.stack.is_empty() {
        ui.weak("empty");
    }
    for entry in &board.stack {
        item(ui, entry, inputs);
    }
    let others = [
        ("Triggered, waiting to be put on the stack", &board.pending_triggers),
        ("Exile", &board.exile),
        ("Command zone", &board.command),
    ];
    for (name, items) in others.into_iter().filter(|(_, items)| !items.is_empty()) {
        ui.strong(name);
        for entry in items {
            item(ui, entry, inputs);
        }
    }
    if let Some(waiting) = &board.waiting {
        zone_view(ui, waiting, inputs);
    }
}

fn zone_view(ui: &mut egui::Ui, zone: &ZoneView, inputs: &mut Vec<Input>) {
    egui::CollapsingHeader::new(&zone.name).id_salt(zone.key).default_open(zone.open).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            for entry in &zone.items {
                item(ui, entry, inputs);
            }
        });
    });
}

/// A card, permanent, stack object or player: a button when an option names
/// it, outlined when the prompt is about it, filled when chosen.
fn item(ui: &mut egui::Ui, item: &Item, inputs: &mut Vec<Input>) {
    let mut text = egui::RichText::new(if item.detail.is_empty() {
        item.title.clone()
    } else {
        format!("{}\n{}", item.title, item.detail)
    });
    if item.tapped {
        text = text.weak();
    }
    let visuals = ui.visuals();
    let stroke = if item.is_referenced_object {
        egui::Stroke::new(2.5, visuals.warn_fg_color)
    } else if item.clickable {
        egui::Stroke::new(1.5, visuals.selection.stroke.color)
    } else {
        egui::Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color)
    };
    let sense = if item.clickable { egui::Sense::click() } else { egui::Sense::hover() };
    let button = egui::Button::new(text).selected(item.chosen).stroke(stroke).sense(sense);
    let mut response = ui.add(button);
    // Read before the hover's tooltip takes the response: a right-click asks
    // why, on any item, clickable or not.
    let asked_why = response.hovered() && ui.input(|input| input.pointer.secondary_clicked());
    if !item.hover.is_empty() || item.printed.is_some() {
        response = response.on_hover_ui(|ui| hover(ui, item));
    }
    if response.clicked()
        && let Some(target) = item.target
    {
        inputs.push(Input::Board(target));
    }
    if asked_why && let Some(target) = item.target {
        inputs.push(Input::Why(target));
    }
}

/// The why panel: the engine's lines, each indented under the one it says
/// more about, its rule beside it and a link for each object it names.
fn why_panel(ui: &mut egui::Ui, why: &WhyView, inputs: &mut Vec<Input>) {
    // Wrapped: an event's title is its whole log line.
    ui.horizontal_wrapped(|ui| {
        if ui.add_enabled(why.back, egui::Button::new("Back")).clicked() {
            inputs.push(Input::WhyBack);
        }
        if ui.button("×").on_hover_text("Close").clicked() {
            inputs.push(Input::WhyClose);
        }
        ui.strong(format!("Why: {}", why.title));
    });
    if let Some(note) = why.note {
        ui.weak(note);
    }
    egui::ScrollArea::vertical().id_salt("why").auto_shrink(FILL_THE_WIDTH).show(ui, |ui| {
        for section in &why.sections {
            ui.separator();
            ui.strong(&section.heading);
            for line in &section.lines {
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(18.0 * f32::from(line.depth));
                    ui.label(&line.text);
                    if let Some(rule) = &line.rule {
                        ui.weak(rule);
                    }
                    for link in &line.links {
                        if ui.add_enabled(link.live, egui::Link::new(&link.label)).clicked() {
                            inputs.push(link.input.clone());
                        }
                    }
                });
            }
        }
    });
}

/// What a hover shows: the item as it is now, its type line under its first
/// line as a card prints one, beside each face as printed.
fn hover(ui: &mut egui::Ui, item: &Item) {
    let faces: &[String] = item.printed.as_deref().unwrap_or_default();
    let now = usize::from(!item.hover.is_empty());
    // Equal columns: a wrapped label takes all the width it is offered, so
    // laid out in a row the first column's text left the next a sliver.
    // `columns` cannot lay out none.
    ui.columns((now + faces.len()).max(1), |columns| {
        if let [column, ..] = columns
            && now == 1
        {
            column.strong("Now");
            let (first, rest) = item.hover.split_once('\n').unwrap_or((&item.hover, ""));
            column.label(first);
            if let Some(line) = &item.type_line {
                type_line(column, line);
            }
            if !rest.is_empty() {
                column.label(rest);
            }
        }
        for (column, face) in columns[now..].iter_mut().zip(faces) {
            column.strong("As printed");
            column.label(face);
        }
    });
    if let Some(hint) = item.why_hint {
        ui.weak(hint);
    }
}

/// A type line a word at a time, a word an effect took away greyed in place.
fn type_line(ui: &mut egui::Ui, line: &TypeLineView) {
    ui.horizontal_wrapped(|ui| {
        // About a space's width, so the words read as one line.
        ui.spacing_mut().item_spacing.x = 4.0;
        let word = |ui: &mut egui::Ui, word: &TypeWordView| {
            if word.faded {
                ui.weak(&word.text);
            } else {
                ui.label(&word.text);
            }
        };
        line.front.iter().for_each(|w| word(ui, w));
        if !line.subtypes.is_empty() {
            ui.label("—");
            line.subtypes.iter().for_each(|w| word(ui, w));
        }
    });
}

fn prompt_panel(ui: &mut egui::Ui, prompt: &PromptView, inputs: &mut Vec<Input>) {
    ui.heading(&prompt.question);
    if let Some(rejection_reason) = &prompt.rejection_reason {
        ui.colored_label(ui.visuals().warn_fg_color, rejection_reason);
    }
    ui.weak(&prompt.rule);
    // Words beside a button need the width, so a prompt with any gives each
    // option a row, in the order the digit keys count.
    if prompt.options.iter().any(|option| option.what_it_does.is_some()) {
        for (i, option) in prompt.options.iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                option_control(ui, i, option, inputs);
                if let Some(words) = option.what_it_does {
                    ui.weak(words);
                }
            });
        }
    } else {
        ui.horizontal_wrapped(|ui| {
            for (i, option) in prompt.options.iter().enumerate() {
                option_control(ui, i, option, inputs);
            }
        });
    }
    // A row per mode, in the order the digit keys count.
    for row in &prompt.modes {
        ui.horizontal(|ui| mode_control(ui, row, inputs));
    }
    for not_yet in &prompt.not_offered_yet {
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled(false, egui::Button::new(&not_yet.label));
            ui.weak(&not_yet.why);
            if let Some(rule) = &not_yet.rule {
                ui.weak(rule);
            }
        });
    }
    ui.horizontal(|ui| {
        if let Some(NumberField { min, max, value, live }) = prompt.number {
            let mut number = value;
            ui.add_enabled(live, egui::DragValue::new(&mut number).range(min..=max));
            if number != value {
                inputs.push(Input::Number(number));
            }
        }
        if let Some(done) = &prompt.done
            && ui.add_enabled(done.live, egui::Button::new(&done.label)).clicked()
        {
            inputs.push(Input::Done);
        }
        if prompt.can_reset && ui.button("Start over").clicked() {
            inputs.push(Input::Reset);
        }
    });
    if !prompt.yields.is_empty() || prompt.yielding.is_some() {
        ui.horizontal_wrapped(|ui| {
            for button in &prompt.yields {
                seat_button(ui, button, inputs);
            }
            if let Some((words, stop)) = &prompt.yielding {
                ui.weak(words);
                seat_button(ui, stop, inputs);
            }
        });
    }
    ui.weak(prompt.keys);
}

fn option_control(ui: &mut egui::Ui, i: usize, option: &OptionButton, inputs: &mut Vec<Input>) {
    match option.amount {
        Some(Amount { value, can_lower, can_raise }) => {
            ui.group(|ui| {
                ui.label(&option.label);
                if ui.add_enabled(can_lower, egui::Button::new("−")).clicked() {
                    inputs.push(Input::OneFewer(i));
                }
                ui.strong(value.to_string());
                if ui.add_enabled(can_raise, egui::Button::new("+")).clicked() {
                    inputs.push(Input::OneMore(i));
                }
            });
        }
        None => {
            let label = match option.place {
                Some(place) => format!("{place}. {}", option.label),
                None => option.label.clone(),
            };
            if ui.add_enabled(option.live, egui::Button::new(label).selected(option.chosen)).clicked() {
                inputs.push(Input::OptionButton(i));
            }
        }
    }
}

fn mode_control(ui: &mut egui::Ui, row: &ModeRow, inputs: &mut Vec<Input>) {
    match &row.control {
        ModeControl::Checkbox { ticked, click, live } => {
            // A copy for egui to flip: the tick is the view model's, from the click.
            let mut shown = *ticked;
            if ui.add_enabled(*live, egui::Checkbox::new(&mut shown, &row.label)).clicked() {
                inputs.push(click.clone());
            }
        }
        ModeControl::Count(Amount { value, can_lower, can_raise }) => {
            ui.label(&row.label);
            if ui.add_enabled(*can_lower, egui::Button::new("−")).clicked() {
                inputs.push(Input::UntickMode(row.mode));
            }
            ui.strong(value.to_string());
            if ui.add_enabled(*can_raise, egui::Button::new("+")).clicked() {
                inputs.push(Input::TickMode(row.mode));
            }
        }
    }
}

/// The shortcut keys pressed this frame, taken out of egui's input so that a
/// focused button does not act on them too; none while a field is typed
/// into, or while a menu is open, whose keys they are: Escape closes it.
fn keys(ctx: &egui::Context) -> Vec<Input> {
    if ctx.egui_wants_keyboard_input() || egui::Popup::is_any_open(ctx) {
        return Vec::new();
    }
    ctx.input_mut(|input| {
        let mut keys = Vec::new();
        input.events.retain(|event| match event {
            egui::Event::Key { key, pressed: true, repeat, modifiers, .. } if modifiers.is_none() => match shortcut(*key) {
                Some(key) => {
                    keys.push(Input::Key { key, repeat: *repeat });
                    false
                }
                None => true,
            },
            _ => true,
        });
        keys
    })
}

fn shortcut(key: egui::Key) -> Option<Key> {
    let digit = [
        egui::Key::Num1, egui::Key::Num2, egui::Key::Num3, egui::Key::Num4, egui::Key::Num5,
        egui::Key::Num6, egui::Key::Num7, egui::Key::Num8, egui::Key::Num9,
    ]
    .iter()
    .position(|digit| *digit == key);
    Some(match key {
        _ if digit.is_some() => Key::Digit(digit.map_or(0, |at| at as u8 + 1)),
        egui::Key::Enter => Key::Enter,
        egui::Key::Space => Key::Space,
        egui::Key::Escape => Key::Escape,
        egui::Key::F2 => Key::F2,
        egui::Key::F4 => Key::F4,
        egui::Key::F6 => Key::F6,
        _ => return None,
    })
}

fn tool_button(ui: &mut egui::Ui, button: &ToolButton, inputs: &mut Vec<Input>) {
    if ui.add_enabled(button.live, egui::Button::new(&button.label)).clicked() {
        inputs.push(button.input.clone());
    }
}

fn seat_button(ui: &mut egui::Ui, button: &SeatButton, inputs: &mut Vec<Input>) {
    if ui.add_enabled(button.live, egui::Button::new(&button.label)).clicked() {
        inputs.push(button.input.clone());
    }
}
