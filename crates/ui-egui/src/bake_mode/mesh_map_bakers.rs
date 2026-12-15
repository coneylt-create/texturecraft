<<<<<<< HEAD
use craft::behavior::{EditEvent, IconId, Mixed, Selection, SelectionChange, keyed};
use craft::theme::variant::Tone;
use craft::ui::buttons::{Button, IconButton, ToggleButton};
use craft::ui::choice::Checkbox;
use craft::ui::contract::overlay::Trigger;
use craft::ui::contract::{Bind, CollectionEvent, ColumnSpec, Entry, Props as _, SelectMode, Show as _, ShowCollection as _, ShowContainer as _, ToggleColumn};
use craft::ui::layout_components::Row;
use craft::ui::list::{CellStatus, List, ListRow, RowEvent, ThumbSize, ToggleCell, ToggleState, TrailingFace, TrailingPart};
use craft::ui::menu::Menu;
use craft::ui::popover::Popover;
use craft::ui::primitives::{ContentPainterCx, IconSpec};
use craft::ui::text::TextField;
use egui::{Rect, Stroke, Ui};
=======
use std::ops::RangeInclusive;

use egui::{Align, Align2, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Role, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use egui_phosphor::regular as icon;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
use serde_json::{Value, json};
use texturecraft_engine::ViewMode;
use texturecraft_engine::core::{BakeSettings, BakeSyncGroup, BakedMap};

<<<<<<< HEAD
use super::set_picker;
=======
use super::bake_map_checks::BakeMapChecks;
use super::glyph_look::GlyphLook;
use super::row_click::RowClick;
use super::set_picker::SetPicker;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
use super::set_picker_purpose::SetPickerPurpose;
use crate::TextureCraftApp;
use crate::docking::Panel;
use crate::i18n::{bake_change_reason, baked_map_label, tr, trf};

/// The map rows' one toggle column: whether the map is included in the bake.
const INCLUDE: craft::behavior::ColumnKey = craft::behavior::ColumnKey::new("include");

/// The trailing parts of a map row.
const SYNC: TrailingPart = TrailingPart::new(0);
const AUTO: TrailingPart = TrailingPart::new(1);
const BAKE: TrailingPart = TrailingPart::new(2);
const SHOW: TrailingPart = TrailingPart::new(3);

/// The trailing part of a preset row.
const DELETE: TrailingPart = TrailingPart::new(0);

<<<<<<< HEAD
/// What a menu entry of the bakers does.
#[derive(Clone, Debug, PartialEq, Eq)]
enum MapAction {
    CheckAll,
    UncheckAll,
    Invert,
    /// Copies `what` of `map` (or of every map) to other texture sets: the set picker when `more`, else all sets.
    Copy {
        what: &'static str,
        map: Option<BakedMap>,
        more: bool,
    },
    Sync(BakeSyncGroup),
}

/// The Common Settings button (with the sync toggle when there are several texture sets), Check All with the list menu, and one row per map.
/// Returns the merge flag of each edit step of the pass, in order, which `edit_settings` sends as one `bake.settings` each.
pub(super) fn show(app: &mut TextureCraftApp, ui: &mut Ui, settings: &mut BakeSettings) -> Vec<bool> {
    let mut steps = Vec::new();
=======
/// The Common Settings button (with the sync icon when there are several texture sets), Check All with the list menu, and one row per map (checkbox enables, click selects, a hover icon toggles Auto-rebake)
pub(super) fn show(app: &mut TextureCraftApp, ui: &mut Ui, settings: &mut BakeSettings, range: Option<&RangeInclusive<usize>>) -> Option<Value> {
    let mut checks = BakeMapChecks::new(&app.session, settings, range);
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    let several_sets = app.session.doc.project.texture_sets.len() > 1;
    header(app, ui, settings, several_sets);
    let mut actions = Vec::new();
    check_all_row(ui, settings, several_sets, &mut steps, &mut actions);
    map_list(app, ui, settings, several_sets, &mut steps, &mut actions);
    for action in actions {
        apply_action(app, settings, action, &mut steps);
    }
    steps
}

/// An icon of the framework's icon set.
fn glyph(name: &'static str) -> IconSpec<'static> {
    IconId::new(name).into()
}

/// The header row: Common Settings, the common sync toggle, the presets.
fn header(app: &mut TextureCraftApp, ui: &mut Ui, settings: &BakeSettings, several_sets: bool) {
    let shares = settings.sync.shares(BakeSyncGroup::Common);
    Row::new().show(ui, |ui, _| {
        if Button::new(tr("Common Settings")).icon(IconId::new("gear")).show(ui).clicks > 0 {
            app.ui.dock.focus(Panel::CommonSettings);
        }
        if several_sets {
            let sync = ToggleButton::new(tr("Synchronize Common Settings"), Bind::given(shares))
                .icon(IconId::new("link_break"))
                .on_icon(IconId::new("link"))
                .icon_only()
                .show(ui);
            if sync.clicks > 0 {
                set_picker::open(app, SetPickerPurpose::Sync(BakeSyncGroup::Common));
            }
<<<<<<< HEAD
=======
            presets_menu(app, ui, settings, range);
        });
    });

    SetPicker::show(app, &ui.ctx().clone());

    ui.add_space(RULE_AIR);
    check_all_row(app, ui, &mut checks, range);
    ui.add_space(RULE_AIR);
    let rule = ui.available_rect_before_wrap();
    ui.painter().hline(rule.x_range(), rule.top(), Stroke::new(1.0, Tokens::get(ui.ctx()).separator));
    ui.add_space(RULE_AIR);

    let selected = super::selected_map(app.ui.selected_baked_map, settings);
    let check_drag_id = ui.scope_id().with("check_drag");
    let drag_from_id = ui.scope_id().with("check_drag_from");
    let mut check_drag: Option<bool> = ui.data(|data| data.get_temp(check_drag_id));
    let drag_from: Option<Pos2> = ui.data(|data| data.get_temp(drag_from_id));
    let texture_set = app.session.ts();
    let out_of_date = app.session.out_of_date_maps(texture_set);

    for map in BakedMap::ALL {
        let changes = out_of_date.get(&map).map_or(&[][..], Vec::as_slice);
        match ui.push_id(map, |ui| row(app, ui, (map, changes), &mut checks, map == selected, &mut check_drag, drag_from)).inner {
            Some(RowClick::Row) => {
                app.ui.selected_baked_map = Some(map);
                app.ui.dock.focus(Panel::MeshMapSettings);
            }
            Some(RowClick::AutoRebake) => {
                let selection = if auto_rebake_map(app, texture_set) == Some(map) { Value::Null } else { json!(map.id()) };
                app.run("bake.autoRebake", json!({ "ts": texture_set, "map": selection }));
            }
            None => {}
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        }
        let opener = IconButton::new(IconId::new("sliders_horizontal")).label(tr("Presets")).show(ui);
        if opener.clicks > 0 {
            app.ui.bake_presets_open = !app.ui.bake_presets_open;
        }
        presets(app, ui, settings, &opener);
    });

    checks.patch()
}

<<<<<<< HEAD
/// The presets popover: save the active set's settings under a name, load or delete a saved one, copy to all sets.
fn presets(app: &mut TextureCraftApp, ui: &mut Ui, settings: &BakeSettings, opener: &egui::Response) {
    let mut save = false;
    let mut load: Option<usize> = None;
    let mut delete: Option<usize> = None;
    let mut apply_all = false;
    let presets = &app.ui.bake_presets;
    let name = &mut app.ui.bake_preset_name;
    Popover::new(tr("Mesh Map Bakers Presets"), Bind::bound(&mut app.ui.bake_presets_open)).opened_by(opener).show(ui, |ui, _| {
        let can_save = !name.trim().is_empty();
        Row::new().show(ui, |ui, _| {
            let field = TextField::new(tr("Preset name"), Bind::bound(&mut *name)).placeholder(tr("Preset name")).submits().show(ui);
            let button = Button::new(tr("Save Preset")).enabled(can_save).show(ui);
            save = can_save && (button.clicks > 0 || field.submitted);
        });

        let indexes: Vec<usize> = (0..presets.len()).collect();
        let source = keyed(&indexes, |index| *index);
        // Inline rows between the name field and Apply to All: the popover's body scrolls them all
        // Only a primary click loads a preset, as in production
        let out = List::<usize>::new(tr("Saved presets"))
            .select(SelectMode::Single)
            .primary_picks(true)
            .empty(tr("No saved presets"))
            .natural_height(true)
            .show_items(ui, &source, &mut |index, _| {
                let preset = &presets[*index];
                ListRow::new(preset.name.clone()).tooltip(tr("Load this preset into the active texture set")).trailing_part(
                    DELETE,
                    TrailingFace::Icon(glyph("trash")),
                    trf("Delete preset {name}", &[("name", &preset.name)]),
                )
            });
        for event in out.events {
            match event {
                CollectionEvent::Selection { change: SelectionChange::Set(keys), .. } => load = keys.last().copied().or(load),
                CollectionEvent::Picked { key, .. } | CollectionEvent::Activate(key) => load = Some(key),
                CollectionEvent::Item(key, RowEvent::Trailing { part, .. }) if part == DELETE => delete = Some(key),
                _ => {}
=======
/// Save the active settings, load a preset into the selection, or explicitly copy to all sets
fn presets_menu(app: &mut TextureCraftApp, ui: &mut Ui, settings: &BakeSettings, range: Option<&RangeInclusive<usize>>) {
    let (slot, _) = ui.allocate_exact_size(vec2(ROW_BUTTON_SIZE, ROW_BUTTON_SIZE), Sense::hover());
    let button = glyph_button(ui, slot, icon::SLIDERS_HORIZONTAL, tr("Presets"), GlyphLook::Plain);
    egui::Popup::menu(&button).align(egui::RectAlign::BOTTOM_END).align_alternatives(&[egui::RectAlign::BOTTOM_START]).show(|ui| {
        ui.set_min_width(PRESETS_MENU_MIN_WIDTH);
        ui.horizontal(|ui| {
            let name_edit = egui::TextEdit::singleline(&mut app.ui.bake_preset_name).hint_text(tr("Preset name")).desired_width(PRESET_NAME_FIELD_WIDTH);
            let enter = ui.add(name_edit).lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            let can_save = !app.ui.bake_preset_name.trim().is_empty();
            if (ui.add_enabled(can_save, egui::Button::new(tr("Save Preset"))).clicked() || (enter && can_save))
                && app.ui.save_bake_preset(&app.ui.bake_preset_name.clone(), settings)
            {
                app.ui.bake_preset_name.clear();
            }
        });

        ui.separator();
        if app.ui.bake_presets.is_empty() {
            ui.weak(tr("No saved presets"));
        }

        let load_hint =
            if range.is_some() { tr("Load this preset into the selected texture sets") } else { tr("Load this preset into the active texture set") };
        let mut load = None;
        let mut delete = None;
        for preset in &app.ui.bake_presets {
            ui.horizontal(|ui| {
                if ui.button(&preset.name).on_hover_text(load_hint).clicked() {
                    load = Some(crate::bake_presets::apply_params(json!(app.session.ts()), &preset.settings));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = trf("Delete preset {name}", &[("name", &preset.name)]);
                    if crate::widgets::icon_button(ui, icon::TRASH, &label, false, ui.spacing().interact_size.y).clicked() {
                        delete = Some(preset.name.clone());
                    }
                });
            });
        }

        if let Some(params) = load {
            super::run_settings(app, range, None, params);
            ui.close();
        }
        if let Some(name) = delete {
            app.ui.delete_bake_preset(&name);
        }

        ui.separator();
        if ui
            .button(tr("Apply to All Texture Sets"))
            .on_hover_text(tr("Copy the active texture set's bake settings to every texture set. Each keeps its Include in Bake choice."))
            .clicked()
        {
            app.run("bake.settings", crate::bake_presets::apply_params(json!("all"), settings));
            ui.close();
        }
    });
}

/// Check All (mixed while only some maps are checked; a click checks them all, or unchecks them when all are) with the ≡ menu at the right
fn check_all_row(app: &mut TextureCraftApp, ui: &mut Ui, checks: &mut BakeMapChecks, range: Option<&RangeInclusive<usize>>) {
    let tokens = Tokens::get(ui.ctx());
    let all_enabled = BakedMap::ALL.into_iter().all(|map| checks.state(map) == Some(true));
    let all_disabled = BakedMap::ALL.into_iter().all(|map| checks.state(map) == Some(false));
    let state = (all_enabled || all_disabled).then_some(all_enabled);

    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
    let label = tr("Check All");
    let galley = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(NAME_SIZE), tokens.text);
    let check = Rect::from_center_size(pos2(rect.left() + ROW_INSET + CHECK_SIZE / 2.0, rect.center().y), vec2(CHECK_SIZE, CHECK_SIZE));
    let hit = Rect::from_min_max(pos2(rect.left(), rect.top()), pos2(check.right() + THUMBNAIL_AIR + galley.size().x, rect.bottom()));
    let response = ui.interact(hit, ui.scope_id().with("check_all"), Sense::click());
    response.widget_info(|| match state {
        Some(on) => egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), on, label),
        None => egui::WidgetInfo::labeled(egui::Role::CheckBox, ui.is_enabled(), label),
    });
    if state.is_none() {
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_toggled(egui::accesskit::Toggled::Mixed));
    }

    paint_check(ui.painter(), &tokens, check, state, response.hovered());
    ui.painter().galley(pos2(check.right() + THUMBNAIL_AIR, rect.center().y - galley.size().y / 2.0), galley, tokens.text);
    crate::property_sheet::paint_keyboard_focus(ui, &response, &tokens);
    if response.clicked() {
        checks.set_all(!all_enabled);
    }

    let menu = Rect::from_center_size(pos2(rect.right() - ROW_BUTTON_SIZE / 2.0, rect.center().y), vec2(ROW_BUTTON_SIZE, ROW_BUTTON_SIZE));
    let mut menu_ui = ui.new_child(UiBuilder::new().max_rect(menu));
    list_menu(app, &mut menu_ui, checks, range);
}

/// The ≡ menu beside Check All: check states, and copying them or every setting to other texture sets
fn list_menu(app: &mut TextureCraftApp, ui: &mut Ui, checks: &mut BakeMapChecks, range: Option<&RangeInclusive<usize>>) {
    let button = glyph_button(ui, ui.max_rect(), icon::LIST, tr("Mesh Map Bakers Menu"), GlyphLook::Plain);
    egui::Popup::menu(&button).align(egui::RectAlign::BOTTOM_END).align_alternatives(&[egui::RectAlign::BOTTOM_START]).show(|ui| {
        if ui.button(tr("Check All Mesh Maps")).clicked() {
            checks.set_all(true);
        }
        if ui.button(tr("Uncheck All Mesh Maps")).clicked() {
            checks.set_all(false);
        }
        if ui.button(tr("Invert Checked Mesh Maps")).clicked() {
            super::run_settings(app, range, None, json!({ "invertMaps": true }));
        }

        copy_items(app, ui, &button, "checked", None, [tr("Apply Checked to More Texture Sets..."), tr("Apply Checked to All Texture Sets")]);
        ui.separator();
        copy_items(app, ui, &button, "settings", None, [tr("Sync All Settings to More Texture Sets..."), tr("Sync All Settings to All Texture Sets")]);
    });
}

/// A copy's two menu items: "...more Texture Sets..." opens the set picker, "...all Texture Sets" copies to every set
fn copy_items(app: &mut TextureCraftApp, ui: &mut Ui, opener: &egui::Response, what: &'static str, map: Option<BakedMap>, [more, all]: [&str; 2]) {
    // With one texture set there is nothing to copy to
    let several_sets = app.session.doc.project.texture_sets.len() > 1;
    if ui.add_enabled(several_sets, egui::Button::new(more)).clicked() {
        SetPicker::open(app, opener, SetPickerPurpose::Copy { what, map });
        ui.close();
    }
    if ui.add_enabled(several_sets, egui::Button::new(all)).clicked() {
        let from = app.session.ts();
        app.run("bake.copy", json!({ "what": what, "map": map.map(BakedMap::id), "from": from, "ts": "all" }));
        ui.close();
    }
}

/// One baker row: its hover icons end in the Auto-rebake toggle, which stays while on, and an out-of-date map's thumbnail carries a clock naming its `changes` (`check_drag`: the state a pressed check gives those the pointer then crosses; `drag_from`: where that drag's pointer was last frame); returns what was clicked, if not the check
fn row(
    app: &mut TextureCraftApp,
    ui: &mut Ui,
    (map, changes): (BakedMap, &[BakeChange]),
    checks: &mut BakeMapChecks,
    is_selected: bool,
    check_drag: &mut Option<bool>,
    drag_from: Option<Pos2>,
) -> Option<RowClick> {
    let several_sets = app.session.doc.project.texture_sets.len() > 1;
    let tokens = Tokens::get(ui.ctx());
    let name = tr(baked_map_label(map));
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_selected, name));

    let hovered = ui.rect_contains_pointer(rect);
    if is_selected {
        ui.painter().rect_filled(rect, CornerRadius::same(ROW_RADIUS), tokens.row_hover);
    } else if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(ROW_RADIUS), tokens.row_hover.gamma_multiply(HOVER_FACE_OPACITY));
    }

    // Register the checkbox after the row so it gets first chance at clicks
    let check = Rect::from_center_size(pos2(rect.left() + ROW_INSET + CHECK_SIZE / 2.0, rect.center().y), vec2(CHECK_SIZE, CHECK_SIZE));
    let checkbox = ui.interact(check.expand(CHECK_HIT_AIR), ui.scope_id().with("include"), Sense::click()).on_hover_text(tr("Include in Bake"));
    let state = checks.state(map);
    checkbox.widget_info(|| match state {
        Some(on) => egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), on, name),
        None => egui::WidgetInfo::labeled(egui::Role::CheckBox, ui.is_enabled(), name),
    });
    if state.is_none() {
        ui.ctx().accesskit_node_builder(checkbox.id, |node| node.set_toggled(egui::accesskit::Toggled::Mixed));
    }

    let is_dragged_over = drag_check(ui, &checkbox, rect, state == Some(true), check_drag, drag_from);
    if let Some(value) = check_drag.filter(|_| is_dragged_over) {
        checks.set(map, value);
    } else if checkbox.clicked() && check_drag.is_none() {
        checks.set(map, state != Some(true));
    }

    paint_check(ui.painter(), &tokens, check, checks.state(map), checkbox.hovered());
    crate::property_sheet::paint_keyboard_focus(ui, &checkbox, &tokens);

    let texture = app.bake_map_thumbnails.texture(ui.ctx(), &app.session, app.session.ts(), map);
    let thumbnail_rect = Rect::from_min_size(pos2(check.right() + THUMBNAIL_AIR, rect.center().y - THUMBNAIL_SIZE / 2.0), vec2(THUMBNAIL_SIZE, THUMBNAIL_SIZE));
    thumbnail(ui, thumbnail_rect, texture.as_ref());

    let texture_set = app.session.ts();
    if !changes.is_empty() {
        out_of_date_mark(ui, thumbnail_rect, name, changes);
    }

    let focus_in_row = || {
        ui.memory(|memory| memory.focused())
            .and_then(|id| ui.ctx().read_response(id))
            .is_some_and(|widget| widget.layer_id == ui.layer_id() && rect.contains(widget.rect.center()))
    };
    let is_active = is_selected || hovered || focus_in_row();
    let is_auto_rebake = auto_rebake_map(app, texture_set) == Some(map);

    // Reserve Auto-rebake's slot before placing the hover-only icons
    let mut icons_left = rect.right();
    let mut next_icon = || icon_slot(&mut icons_left, rect.center().y);
    let sync_slot = several_sets.then(&mut next_icon);
    let toggle = next_icon();
    let mut toggled = false;

    if is_active {
        if let Some(slot) = sync_slot {
            let shares = app.session.doc.project.texture_sets.get(texture_set).is_some_and(|set| set.bake.sync.shares(BakeSyncGroup::Map(map)));
            let look = if shares { GlyphLook::Lit } else { GlyphLook::Plain };
            let glyph = if shares { icon::LINK } else { icon::LINK_BREAK };
            let sync = glyph_button(ui, slot, glyph, &trf("Synchronize {map} Settings", &[("map", &name)]), look);
            if sync.clicked() {
                SetPicker::open(app, &sync, SetPickerPurpose::Sync(BakeSyncGroup::Map(map)));
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
            }
        }

        apply_all = Button::new(tr("Apply to All Texture Sets"))
            .tooltip(tr("Copy the active texture set's bake settings to every texture set. Each keeps its Include in Bake choice."))
            .show(ui)
            .clicks
            > 0;
    });

    if save {
        let name = app.ui.bake_preset_name.clone();
        if app.ui.save_bake_preset(&name, settings) {
            app.ui.bake_preset_name.clear();
            app.ui.bake_presets_open = false;
        }
    }
    if let Some(preset) = delete.and_then(|index| app.ui.bake_presets.get(index)).map(|preset| preset.name.clone()) {
        app.ui.delete_bake_preset(&preset);
    }
    if let Some(preset) = load.and_then(|index| app.ui.bake_presets.get(index)).map(|preset| preset.settings.clone()) {
        app.run("bake.settings", crate::bake_presets::apply_params(json!(app.session.ts()), &preset));
        app.ui.bake_presets_open = false;
    }
    if apply_all {
        app.run("bake.settings", crate::bake_presets::apply_params(json!("all"), settings));
        app.ui.bake_presets_open = false;
    }
}

/// Check All (mixed while only some maps are checked; a click checks them all, or unchecks them when all are) with the ≡ menu beside it
fn check_all_row(ui: &mut Ui, settings: &mut BakeSettings, several_sets: bool, steps: &mut Vec<bool>, actions: &mut Vec<MapAction>) {
    let enabled_count = BakedMap::ALL.into_iter().filter(|map| settings.maps.is_enabled(*map)).count();
    let shown = match enabled_count {
        0 => Mixed::Same(false),
        count if count == BakedMap::ALL.len() => Mixed::Same(true),
        _ => Mixed::Mixed,
    };
    Row::new().show(ui, |ui, _| {
        let check = Checkbox::new(Bind::given(shown)).label(tr("Check All")).show(ui);
        let events: Vec<EditEvent<bool>> = check.events.iter().cloned().collect();
        // PLAN: assumed `crate::edit_merge::merged` (ct.A1, controls-w9)
        for (all, merge) in crate::edit_merge::merged(ui.ctx(), &events) {
            BakedMap::ALL.into_iter().for_each(|map| settings.maps.set_enabled(map, all));
            steps.push(merge);
        }

        let button = IconButton::new(IconId::new("list")).label(tr("Mesh Map Bakers Menu")).show(ui);
        let entries = list_entries(several_sets);
        actions.extend(Menu::new(tr("Mesh Map Bakers Menu")).opened_by(&button, Trigger::Press).pick(ui, &entries).picked);
    });
}

/// The ≡ menu's entries: check states, and copying them or every setting to other texture sets
fn list_entries(several_sets: bool) -> Vec<Entry<MapAction>> {
    let copy = |what, more, label: &str| Entry::new(MapAction::Copy { what, map: None, more }, label.to_owned()).enabled(several_sets);
    vec![
        Entry::new(MapAction::CheckAll, tr("Check All Mesh Maps")),
        Entry::new(MapAction::UncheckAll, tr("Uncheck All Mesh Maps")),
        Entry::new(MapAction::Invert, tr("Invert Checked Mesh Maps")),
        copy("checked", true, tr("Apply Checked to More Texture Sets...")),
        copy("checked", false, tr("Apply Checked to All Texture Sets")),
        Entry::separator(),
        copy("settings", true, tr("Sync All Settings to More Texture Sets...")),
        copy("settings", false, tr("Sync All Settings to All Texture Sets")),
    ]
}

/// A map row's context menu entries: copying its check or its settings to other texture sets, and syncing them
fn map_entries(map: BakedMap, several_sets: bool) -> Vec<Entry<MapAction>> {
    let name = tr(baked_map_label(map));
    let copy = |what, more, label: &str| Entry::new(MapAction::Copy { what, map: Some(map), more }, trf(label, &[("map", &name)])).enabled(several_sets);
    vec![
        copy("check", true, "Check {map} for More Texture Sets..."),
        copy("check", false, "Check {map} for All Texture Sets"),
        Entry::separator(),
        copy("settings", true, "Apply {map} Settings to More Texture Sets..."),
        copy("settings", false, "Apply {map} Settings to All Texture Sets"),
        Entry::separator(),
        Entry::new(MapAction::Sync(BakeSyncGroup::Map(map)), tr("Sync Settings...")).enabled(several_sets),
    ]
}

/// Runs what a picked menu entry does
fn apply_action(app: &mut TextureCraftApp, settings: &mut BakeSettings, action: MapAction, steps: &mut Vec<bool>) {
    match action {
        MapAction::CheckAll => {
            BakedMap::ALL.into_iter().for_each(|map| settings.maps.set_enabled(map, true));
            steps.push(false);
        }
        MapAction::UncheckAll => {
            BakedMap::ALL.into_iter().for_each(|map| settings.maps.set_enabled(map, false));
            steps.push(false);
        }
        MapAction::Invert => {
            BakedMap::ALL.into_iter().for_each(|map| settings.maps.set_enabled(map, !settings.maps.is_enabled(map)));
            steps.push(false);
        }
        MapAction::Copy { what, map, more: true } => set_picker::open(app, SetPickerPurpose::Copy { what, map }),
        MapAction::Copy { what, map, more: false } => {
            let from = app.session.ts();
            app.run("bake.copy", json!({ "what": what, "map": map.map(BakedMap::id), "from": from, "ts": "all" }));
        }
        MapAction::Sync(group) => set_picker::open(app, SetPickerPurpose::Sync(group)),
    }
}

/// One row per map: the toggle includes it in the bake, a click selects it, the hover parts sync, auto-rebake, bake and show it
fn map_list(app: &mut TextureCraftApp, ui: &mut Ui, settings: &mut BakeSettings, several_sets: bool, steps: &mut Vec<bool>, actions: &mut Vec<MapAction>) {
    let texture_set = app.session.ts();
    let selected = super::selected_map(app.ui.selected_baked_map, settings);
    let out_of_date = app.session.out_of_date_maps(texture_set);
    let auto_rebake = auto_rebake_map(app, texture_set);
    let baking = app.bake_progress().is_some();
    let viewed = app.session.view;
    let maps = BakedMap::ALL;
    let columns = vec![ColumnSpec::toggle(INCLUDE, tr("Include"), ToggleColumn::sweepable())];

    let out = {
        let session = &app.session;
        let thumbnails = &app.bake_map_thumbnails;
        let settings = &*settings;
        // The include column flips from what the source says is on
        let source = keyed(&maps[..], |map| *map).with_toggled(move |map, _| settings.maps.is_enabled(*map));
        // One row per map, a short fixed list: it scrolls with the header and Check All above it
        List::<BakedMap>::new(tr("Mesh Map Bakers"))
            .columns(columns)
            .select(SelectMode::Single)
            .selection(Bind::given(Selection::single(selected)))
            .natural_height(true)
            .show_items(ui, &source, &mut |map, icx| {
                let map = *map;
                let name = tr(baked_map_label(map));
                let mut row = ListRow::new(name)
                    .cells(icx.cells())
                    .toggle(
                        ToggleCell::check(INCLUDE, ToggleState::of(settings.maps.is_enabled(map)), trf("Include {map}", &[("map", &name)]))
                            .tooltip(tr("Include in Bake")),
                    )
                    .thumb(ThumbSize::Small, move |cx, rect| {
                        if !thumbnails.paint(cx, rect, session, texture_set, map) {
                            paint_unbaked(cx, rect);
                        }
                    });
                if let Some(changes) = out_of_date.get(&map).filter(|changes| !changes.is_empty()) {
                    let reasons = changes.iter().map(|change| tr(bake_change_reason(*change))).collect::<Vec<_>>().join("\n");
                    row = row.thumb_status(CellStatus::new(Tone::Warn, trf("Out of date: {map}", &[("map", &name)])).tip(reasons));
                }

                // Parts lay out in reading order, so the end edge's sync part comes last
                let shown = viewed == ViewMode::MeshMap(map);
                row = row
                    .trailing_part_revealed(SHOW, TrailingFace::toggle(glyph("eye"), shown), trf("Show {map} in the Viewport", &[("map", &name)]))
                    .trailing_part_revealed(BAKE, TrailingFace::Icon(glyph("lightning")), trf("Bake {map} Only", &[("map", &name)]))
                    .part_enabled(BAKE, !baking)
                    .trailing_part_revealed(
                        AUTO,
                        TrailingFace::toggle(glyph("arrows_clockwise"), auto_rebake == Some(map)),
                        trf("Auto-rebake {map}", &[("map", &name)]),
                    );
                if several_sets {
                    let shared = settings.sync.shares(BakeSyncGroup::Map(map));
                    row = row.trailing_part_revealed(
                        SYNC,
                        TrailingFace::toggle_icons(glyph("link_break"), glyph("link"), shared),
                        trf("Synchronize {map} Settings", &[("map", &name)]),
                    );
                }
                row
            })
    };

    let mut toggles = Vec::new();
    for event in out.events {
        match event {
            CollectionEvent::Toggle(edit) => toggles.push(edit),
            CollectionEvent::Selection { change: SelectionChange::Set(keys), .. } => {
                if let Some(map) = keys.last() {
                    select_map(app, *map);
                }
            }
            CollectionEvent::Picked { key, .. } => select_map(app, key),
            CollectionEvent::Item(map, RowEvent::Trailing { part, .. }) => {
                if part == SYNC {
                    set_picker::open(app, SetPickerPurpose::Sync(BakeSyncGroup::Map(map)));
                } else if part == AUTO {
                    let selection = if auto_rebake == Some(map) { Value::Null } else { json!(map.id()) };
                    app.run("bake.autoRebake", json!({ "ts": texture_set, "map": selection }));
                } else if part == BAKE {
                    app.start_bake_of(vec![texture_set], Some(map));
                } else if part == SHOW {
                    let mode = if viewed == ViewMode::MeshMap(map) { "material".to_owned() } else { format!("map:{}", map.id()) };
                    app.run("viewport.view", json!({ "mode": mode }));
                }
            }
            _ => {}
        }
    }
    // PLAN: assumed `crate::edit_merge::merged` (ct.A1, controls-w9)
    for (edit, merge) in crate::edit_merge::merged(ui.ctx(), &toggles) {
        settings.maps.set_enabled(edit.key, edit.on);
        steps.push(merge);
    }

    if let Some(request) = out.menu {
        let entries = map_entries(request.key, several_sets);
        actions.extend(Menu::context(tr("Map actions"), &out.response).pick(ui, &entries).picked);
    }
}

/// Makes `map` the one Mesh Map Settings shows
fn select_map(app: &mut TextureCraftApp, map: BakedMap) {
    app.ui.selected_baked_map = Some(map);
    app.ui.dock.focus(Panel::MeshMapSettings);
}

/// The map texture set `texture_set` rebakes on its own, if any
fn auto_rebake_map(app: &TextureCraftApp, texture_set: usize) -> Option<BakedMap> {
    app.session.doc.project.texture_sets.get(texture_set).and_then(|set| set.auto_rebake)
}

/// A map not baked yet: an empty square crossed by a diagonal
fn paint_unbaked(cx: &ContentPainterCx<'_>, rect: Rect) {
    let stroke = Stroke::new(1.0, cx.ink());
    cx.painter.line_segment([rect.left_bottom(), rect.right_top()], stroke);
    cx.painter.rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
}
