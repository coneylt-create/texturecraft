//! Bake Mode presentation; persisted settings live in core and edits use engine commands

<<<<<<< HEAD
pub(crate) mod bake_bar; // PLAN: bake_bar.rs is written by bake-w2; the furniture reaches `bar`, `status`, `warnings_line` and `card` through this line
pub(crate) mod bake_checks;
mod bake_paint_brush;
mod bake_paint_tool;
pub(crate) mod bake_visualization_panel;
=======
mod bake_checks;
mod bake_fields;
mod bake_map_checks;
mod bake_paint_brush;
mod bake_set_selection;
mod bake_setting_edits;
mod bake_visualization_panel;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
mod bake_visualization_toggles;
mod common_settings;
mod live_preview;
mod live_preview_target;
mod map_preview_fold;
mod preview_input;
mod running_preview;
pub use bake_paint_brush::BakePaintBrush;
pub(crate) use live_preview::LivePreview;
// PLAN: assumed `pub(crate) struct BakeStroke` in viewport-w10's bake_paint_tool.rs (decision 44: bake-w4 re-exports it)
pub(crate) use bake_paint_tool::{BakePaintMap, BakePaintTool, BakeStroke};
pub use bake_visualization_toggles::BakeVisualizationToggles;
mod map_settings;
mod map_thumbnails;
mod mesh_map_bakers;
pub(crate) use map_preview_fold::MapPreviewFold;
pub use map_thumbnails::MapThumbnails;
pub(crate) mod set_picker;
mod set_picker_purpose;
mod set_picker_row;

<<<<<<< HEAD
use std::cell::Cell;
use std::ops::RangeInclusive;

use craft::behavior::{EditEvent, EditEvents, IconId, Value as EditValue};
use craft::ui::bars::BreadcrumbBar;
use craft::ui::buttons::IconButton;
use craft::ui::choice::Checkbox;
use craft::ui::contract::{Bind, BodyCx, Entry, Props, Show as _, ShowContainer as _, TooltipSpec};
use craft::ui::form::{FieldDecimals, SliderField};
use craft::ui::layout_components::Row;
use craft::ui::pickers::Select;
use craft::ui::sections::{GroupBox, Panel};
use craft::ui::text::TextField;
use egui::Ui;
=======
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::RangeInclusive;

use bake_set_selection::BakeSetSelection;
use bake_setting_edits::BakeSettingEdits;
use egui::{Event, EventFilter, FocusDirection, Key, Modifiers, PointerButton, Ui, vec2};
use egui_phosphor::regular as icon;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
use serde_json::{Value, json};
use texturecraft_engine::Session;
use texturecraft_engine::bake::settings_patch;
use texturecraft_engine::core::{BakeSettings, BakeSyncGroup, BakedMap, CageType};

use crate::TextureCraftApp;
use crate::edit_merge;
use crate::i18n::tr;

/// Whether the high poly shows its matching error for `session`'s selected texture set: the automatic cage has no distances to fall short, as in the reference
pub(crate) fn matching_error_applies(session: &Session) -> bool {
    session.doc.project.texture_sets.get(session.ts()).is_none_or(|set| set.bake.cage.kind != CageType::Automatic)
}

<<<<<<< HEAD
/// What a pass of controls did to the live preview: a value moved, or a gesture ended
#[derive(Clone, Copy, Default)]
pub(super) struct Gesture {
    /// Some control reported an `Update`
    pub(super) updated: bool,
    /// Some control reported a `Commit` or `Cancel`
    pub(super) ended: bool,
}

/// The edits one pass of a settings panel's controls reported, and the rows' shared look.
/// Every settings row goes through here, so the merge rule, the live-preview hand-off and the greyed look each live once.
pub(super) struct Edits {
    /// Where the gestures' undo records live ([`edit_merge::merged`])
    ctx: egui::Context,
    /// The command `merge` flag of each value step of the pass
    merges: Vec<bool>,
    gesture: Gesture,
    /// While set, rows are disabled; the inner text is the reason their tooltip gives
    grey: Option<Option<&'static str>>,
=======
pub fn texture_sets(app: &mut TextureCraftApp, ui: &mut Ui) {
    let active = app.session.ts();
    let count = app.session.set_count();
    let selection = BakeSetSelection::range(ui.ctx(), &app.session);
    let mut chosen = None;
    let mut buttons = Vec::with_capacity(count);
    egui::ScrollArea::vertical().id_salt("bake_texture_sets").auto_shrink([false; 2]).show(ui, |ui| {
        if let Some(range) = &selection
            && let Some(set) = app.session.doc.project.texture_sets.get(active)
        {
            let count = range.clone().count().to_string();
            let status = ui.small(trf("Editing {count} texture sets. Showing settings for {set}.", &[("count", &count), ("set", &set.name)]));
            ui.ctx().accesskit_node_builder(status.id, |node| node.set_live(egui::accesskit::Live::Polite));
        }

        for set_index in 0..count {
            let Some(texture_set) = app.session.doc.project.texture_sets.get(set_index) else { continue };

            let name = texture_set.name.clone();
            let (resolution, height) = (texture_set.resolution, texture_set.height());
            let mut is_enabled = texture_set.bake.common.is_enabled;
            let visible = texture_set.visible;
            let tiles: Vec<_> = texture_set
                .uv_tiles
                .iter()
                .map(|tile| (*tile, texture_set.tile_resolutions.get(tile).copied(), !texture_set.bake_excluded_tiles.contains(tile)))
                .collect();

            // The selection status can appear above the rows without changing their focus IDs
            let row_id = ui.make_persistent_id(set_index);
            ui.scope_builder(egui::UiBuilder::new().scope_id(row_id), |ui| {
                let row = ui.horizontal(|ui| {
                    let button_size = ui.spacing().interact_size.y;
                    if icon_button(ui, if visible { icon::EYE } else { icon::EYE_SLASH }, tr("Show or hide the texture set"), false, button_size).clicked() {
                        app.run("textureSet.visible", json!({ "ts": set_index }));
                    }
                    if ui.checkbox(&mut is_enabled, "").on_hover_text(tr("Include in Bake")).changed() {
                        app.run("bake.settings", json!({ "ts": set_index, "enabled": is_enabled }));
                    }

                    // The name takes the room the resolution leaves, so it only shortens when the row is too narrow
                    let resolution_text = format!("{resolution}x{height}");
                    let name_width = (ui.available_width() - resolution_menu_width(ui, &resolution_text) - ui.spacing().item_spacing.x).max(0.0);
                    let name_size = egui::vec2(name_width, ui.spacing().interact_size.y);
                    let selected = selection.as_ref().map_or(set_index == active, |range| range.contains(&set_index));
                    let button = ui
                        .allocate_ui_with_layout(name_size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.set_min_width(name_width);
                            ui.add(egui::Button::selectable(selected, &name).truncate())
                        })
                        .inner
                        .on_hover_text(&name);
                    ui.ctx().accesskit_node_builder(button.id, |node| node.set_selected(selected));
                    let tokens = crate::theme::Tokens::get(ui.ctx());
                    crate::property_sheet::paint_keyboard_focus(ui, &button, &tokens);
                    buttons.push(button.id);
                    if button.clicked() {
                        let extend = ui.input(|input| {
                            input
                                .raw
                                .events
                                .iter()
                                .rev()
                                .find_map(|event| match event {
                                    Event::PointerButton { button: PointerButton::Primary, pressed: false, modifiers, .. } => Some(modifiers.shift),
                                    _ => None,
                                })
                                .unwrap_or(input.modifiers.shift)
                        });
                        chosen = Some((set_index, extend));
                    } else if button.has_focus()
                        && let Some(next) = texture_set_keyboard_target(ui, set_index, count)
                    {
                        chosen = Some(next);
                    }
                    if let Some(selected) = resolution_menu(ui, tr("Texture set resolution"), resolution_text, resolution, None)
                        && selected != resolution
                    {
                        app.start_resize(set_index, selected);
                    }
                });

                if ui.is_enabled() && ui.rect_contains_pointer(row.response.rect) {
                    app.next_hovered_texture_set = Some((app.session.project_id, set_index));
                }

                if !tiles.is_empty() {
                    egui::CollapsingHeader::new(format!("{} ({})", tr("UV tiles (UDIM)"), tiles.len())).default_open(true).show(ui, |ui| {
                        for (tile, override_resolution, enabled) in &tiles {
                            let mut enabled = *enabled;
                            ui.push_id(tile, |ui| {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut enabled, tile.to_string()).on_hover_text(tr("Include in Bake")).changed() {
                                        app.run("bake.tile.set", json!({"ts": set_index, "tile": tile, "enabled": enabled}));
                                    }
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let text = override_resolution.map(|value| format!("{value}x{value}*")).unwrap_or_default();
                                        let label = trf("UV tile {tile} resolution", &[("tile", &tile.to_string())]);
                                        if let Some(selected) = resolution_menu(
                                            ui,
                                            &label,
                                            text,
                                            override_resolution.unwrap_or(resolution),
                                            override_resolution.map(|_| resolution),
                                        ) {
                                            app.run("textureSet.tile.resolution", json!({"ts": set_index, "tile": tile, "resolution": selected}));
                                        }
                                    });
                                })
                            });
                        }
                    });
                }
            });
        }

        if let Some((index, extend)) = chosen {
            BakeSetSelection::select(app, ui.ctx(), index, extend);
            if let Some(&id) = buttons.get(index) {
                ui.memory_mut(|memory| {
                    memory.request_focus_with_filter(id, EventFilter { vertical_arrows: true, ..Default::default() });
                    memory.move_focus(FocusDirection::None);
                });
                if let Some(response) = ui.ctx().read_response(id) {
                    response.scroll_to_me(None);
                }
            }
        }
    });
}

/// Up and Down move within the list. Shift keeps the anchor while moving its active end
fn texture_set_keyboard_target(ui: &Ui, index: usize, count: usize) -> Option<(usize, bool)> {
    ui.input_mut(|input| {
        [Modifiers::SHIFT, Modifiers::NONE].into_iter().find_map(|modifiers| {
            let extend = modifiers.shift;
            if input.consume_key(modifiers, Key::ArrowUp) {
                Some((index.saturating_sub(1), extend))
            } else if input.consume_key(modifiers, Key::ArrowDown) {
                Some(((index + 1).min(count.saturating_sub(1)), extend))
            } else {
                None
            }
        })
    })
}

/// How wide [`resolution_menu`] draws `text`, with a button's padding on both sides
fn resolution_menu_width(ui: &Ui, text: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    ui.painter().layout_no_wrap(text.to_owned(), font, ui.visuals().text_color()).size().x + ui.spacing().button_padding.x * 2.0
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}

impl Edits {
    fn new(ctx: egui::Context) -> Self {
        Edits { ctx, merges: Vec::new(), gesture: Gesture::default(), grey: None }
    }

    /// Takes the value of `events` the pass ends with, noting its merge flags and gesture kinds
    pub(super) fn record<T: EditValue>(&mut self, events: &EditEvents<T>) -> Option<T> {
        let list: Vec<EditEvent<T>> = events.iter().cloned().collect();
        for event in &list {
            match event {
                EditEvent::Update { .. } => self.gesture.updated = true,
                EditEvent::Commit { .. } | EditEvent::Cancel { .. } => self.gesture.ended = true,
                _ => {}
            }
        }
        let steps = edit_merge::merged(&self.ctx, &list);
        self.merges.extend(steps.iter().map(|(_, merge)| *merge));
        steps.into_iter().last().map(|(value, _)| value)
    }

    /// Adds the merge flags of controls drawn elsewhere (the bakers list)
    pub(super) fn flags(&mut self, flags: impl IntoIterator<Item = bool>) {
        self.merges.extend(flags);
    }

    /// Draws `body` greyed while `applies` is false; the reason shows as the rows' disabled tooltip
    pub(super) fn greyed<R>(&mut self, applies: bool, reason: Option<&'static str>, body: impl FnOnce(&mut Self) -> R) -> R {
        let before = self.grey;
        if !applies && before.is_none() {
            self.grey = Some(reason);
        }
        let result = body(self);
        self.grey = before;
        result
    }

    /// Settings that belong to the one above: boxed under it, greyed while it rules them out
    pub(super) fn dependent(&mut self, ui: &mut Ui, applies: bool, title: &'static str, mut body: impl FnMut(&mut Edits, &mut Ui)) {
        self.greyed(applies, None, |edits| {
            GroupBox::new(title, None).show(ui, |ui, _| body(&mut *edits, ui));
        });
    }

    /// `control` with the greyed look in force
    pub(super) fn dress<C: Props>(&self, control: C) -> C {
        match self.grey {
            None => control,
            Some(None) => control.enabled(false),
            Some(Some(reason)) => control.enabled(false).tooltip(TooltipSpec::new(reason).disabled_text(reason)),
        }
    }

    /// A drop-down over `options`; whether the pick changed `value`
    pub(super) fn choice<T: EditValue>(&mut self, ui: &mut Ui, label: &'static str, value: &mut T, options: &[(T, &'static str)]) -> bool {
        let entries: Vec<Entry<T>> = options.iter().map(|(option, name)| Entry::new(option.clone(), *name)).collect();
        let events = self.dress(Select::new(label, Bind::given(value.clone()), &entries)).show(ui).events;
        self.take(&events, value)
    }

    /// A check box; whether the click changed `value`
    pub(super) fn check(&mut self, ui: &mut Ui, label: &'static str, value: &mut bool) -> bool {
        let events = self.dress(Checkbox::new(Bind::given(*value)).label(label)).show(ui).events;
        self.take(&events, value)
    }

    /// A text field; whether an edit changed `value`
    pub(super) fn text(&mut self, ui: &mut Ui, label: &'static str, value: &mut String) -> bool {
        let events = self.dress(TextField::new(label, Bind::given(value.clone()))).show(ui).events;
        self.take(&events, value)
    }

    /// A chain toggle; whether the click changed `linked`
    pub(super) fn link(&mut self, ui: &mut Ui, label: &'static str, linked: &mut bool, enabled: bool) -> bool {
        let toggle = craft::ui::text::link_toggle(label, Bind::given(*linked)).enabled(enabled);
        let events = self.dress(toggle).show(ui).edit.events;
        self.take(&events, linked)
    }

    /// A slider with a number field over `range`, which widens to hold `value`; `decimals` is also its step
    pub(super) fn slider(
        &self,
        ui: &mut Ui,
        label: &'static str,
        value: f64,
        range: RangeInclusive<f64>,
        decimals: usize,
        round_trip_f32: bool,
    ) -> EditEvents<f64> {
        let (first, last) = (*range.start(), *range.end());
        let track = first.min(last).min(value)..=first.max(last).max(value);
        let step = 10f64.powi(-i32::try_from(decimals).unwrap_or(0));
        let field = SliderField::new(label, Bind::given(value), track).step(step).field_decimals(FieldDecimals::Fixed(decimals)).round_trip_f32(round_trip_f32);
        self.dress(field).show(ui).edit.events
    }

    /// A decimal setting; whether the edit changed `value`
    pub(super) fn number(&mut self, ui: &mut Ui, label: &'static str, value: &mut f32, range: RangeInclusive<f32>, decimals: usize) -> bool {
        let range = f64::from(*range.start())..=f64::from(*range.end());
        let events = self.slider(ui, label, f64::from(*value), range, decimals, true);
        match self.record(&events) {
            Some(picked) => {
                *value = picked as f32;
                true
            }
            None => false,
        }
    }

    /// A whole-number setting; whether the edit changed `value`
    pub(super) fn integer(&mut self, ui: &mut Ui, label: &'static str, value: &mut u32, range: RangeInclusive<u32>) -> bool {
        let range = f64::from(*range.start())..=f64::from(*range.end());
        let events = self.slider(ui, label, f64::from(*value), range, 0, false);
        match self.record(&events) {
            Some(picked) => {
                *value = picked.round().max(0.0) as u32;
                true
            }
            None => false,
        }
    }

    fn take<T: EditValue>(&mut self, events: &EditEvents<T>, value: &mut T) -> bool {
        match self.record(events) {
            Some(picked) => {
                *value = picked;
                true
            }
            None => false,
        }
    }
}

/// A crumb of the Mesh Map Settings strip: a texture set or a map
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Crumb {
    Set(usize),
    Map(BakedMap),
}

/// The Mesh Map Bakers panel: which maps bake and which one Mesh Map Settings shows
pub fn mesh_map_bakers_panel(app: &mut TextureCraftApp, ui: &mut Ui) {
<<<<<<< HEAD
    let texture_set = json!(app.session.ts());
    edit_settings(app, ui, tr("Mesh Map Bakers"), texture_set, None, |app, ui, settings, edits| {
        edits.flags(mesh_map_bakers::show(app, ui, settings));
        None
    });
=======
    edit_settings(app, ui, "mesh_map_bakers", None, |app, ui, settings, range, _| mesh_map_bakers::show(app, ui, settings, range));
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}

/// The Mesh Map Settings panel: the breadcrumb, then the selected map's parameters
pub fn mesh_map_settings_panel(app: &mut TextureCraftApp, ui: &mut Ui) {
    let Some(texture_set) = app.session.doc.project.texture_sets.get(app.session.ts()) else { return };

    let selected = selected_map(app.ui.selected_baked_map, &texture_set.bake);
<<<<<<< HEAD
    let active = app.session.ts();
    let names: Vec<String> = app.session.doc.project.texture_sets.iter().map(|set| set.name.clone()).collect();
    let texture_sets = json!(app.session.doc.project.bake_synced_sets(active, BakeSyncGroup::Map(selected)));

    let crumbs = [
        Entry::new(Crumb::Set(active), names.get(active).cloned().unwrap_or_default()),
        Entry::new(Crumb::Map(selected), tr(crate::i18n::baked_map_label(selected))),
    ];
    let menus = vec![
        names.iter().enumerate().map(|(index, name)| Entry::new(Crumb::Set(index), name.clone())).collect::<Vec<_>>(),
        BakedMap::ALL.into_iter().map(|map| Entry::new(Crumb::Map(map), tr(crate::i18n::baked_map_label(map)))).collect::<Vec<_>>(),
    ];
    let has_parameters = map_settings::has_parameters(selected);
    let picked = Cell::new(None::<Crumb>);
    let restore = Cell::new(false);

    // The strip holds copies only: the body owns the app
    let mut strip = |ui: &mut Ui, _: &mut BodyCx<'_>| {
        Row::new().show(ui, |ui, _| {
            if let Some(crumb) = BreadcrumbBar::with_menus(tr("Mesh map"), &crumbs, &menus).show(ui).picked {
                picked.set(Some(crumb));
            }
            if has_parameters && IconButton::new(IconId::new("clock-counter-clockwise")).label(tr("Restore Defaults")).show(ui).response.clicked() {
                restore.set(true);
            }
        });
    };
    let gesture = edit_settings(app, ui, tr("Mesh Map Settings"), texture_sets, Some(&mut strip), |_, ui, settings, edits| {
        map_settings::show(ui, edits, selected, &mut settings.maps, restore.replace(false))
=======
    let restore = ui.horizontal(|ui| {
        ui.add_space(crate::property_sheet::SIDE_PADDING_POINTS);
        ui.vertical(|ui| {
            ui.set_width(ui.available_width() - crate::property_sheet::SIDE_PADDING_POINTS);
            breadcrumb::show(app, ui, selected, map_settings::has_parameters(selected))
        })
        .inner
    });

    let changed = edit_settings(app, ui, "mesh_map_settings", Some(BakeSyncGroup::Map(selected)), |app, ui, settings, range, edits| {
        if map_settings::has_parameters(selected) {
            edits.capture_other_sets(&app.session, range, |settings| settings.maps.parameters_json(selected));
        }

        PropertySheet::show(ui, ("mesh_map_settings_sheet", selected), |sheet| {
            sheet.set_draft_scope(bake_draft_scope(&app.session, range));
            map_settings::show(sheet, selected, &mut settings.maps, restore.inner, edits)
        })
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    });

    match picked.get() {
        Some(Crumb::Set(index)) => {
            app.run("textureSet.select", json!({ "ts": index }));
        }
        Some(Crumb::Map(map)) => app.ui.selected_baked_map = Some(map),
        None => {}
    }

    // Other changes reach the preview through its check of what its picture was made from
    if gesture.updated {
        live_preview::slider_dragged(app);
    }
    if gesture.ended {
        live_preview::gesture_ended(app);
    }
}

/// Once a frame: the map preview follows the selected map and takes its finished bakes
pub(crate) fn poll_live_preview(app: &mut TextureCraftApp) {
    live_preview::poll(app);
}

/// The Common Settings panel: output, high poly, cage and skew settings
pub fn common_settings_panel(app: &mut TextureCraftApp, ui: &mut Ui) {
<<<<<<< HEAD
    let texture_sets = json!(app.session.doc.project.bake_synced_sets(app.session.ts(), BakeSyncGroup::Common));
    edit_settings(app, ui, tr("Bake Settings"), texture_sets, None, |app, ui, settings, edits| common_settings::show(app, ui, edits, settings));
=======
    edit_settings(app, ui, "bake_common_settings", Some(BakeSyncGroup::Common), |app, ui, settings, range, edits| {
        edits.capture_other_sets(&app.session, range, common_settings::model);
        PropertySheet::show(ui, "bake_common_sheet", |sheet| {
            sheet.set_draft_scope(bake_draft_scope(&app.session, range));
            common_settings::show(app, sheet, settings, edits)
        })
    });
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}

fn bake_draft_scope(session: &Session, range: Option<&RangeInclusive<usize>>) -> u64 {
    // Keep selection-specific keys out of egui's debug ID registry
    let mut hasher = DefaultHasher::new();
    (session.project_id, session.mesh_id, session.set_count(), session.ts(), range).hash(&mut hasher);
    hasher.finish()
}

/// The map whose settings show: the chosen one, else the first enabled map, else Normal
pub(super) fn selected_map(selection: Option<BakedMap>, settings: &BakeSettings) -> BakedMap {
    selection.or_else(|| settings.maps.enabled().next()).unwrap_or(BakedMap::Normal)
}

/// The strip a settings panel draws above its sections (the Mesh Map Settings crumbs)
type SettingsStrip<'a> = &'a mut dyn FnMut(&mut Ui, &mut BodyCx<'_>);

/// Send changed fields and explicitly reset sections through the same undoable command. One drag is one undo step:
/// the command's `merge` is on only when every value step of the pass continues an open gesture. Returns what the
/// pass's controls did, for the live-preview hand-off.
fn edit_settings(
    app: &mut TextureCraftApp,
    ui: &mut Ui,
<<<<<<< HEAD
    title: &'static str,
    texture_sets: Value,
    strip: Option<SettingsStrip<'_>>,
    mut contents: impl FnMut(&mut TextureCraftApp, &mut Ui, &mut BakeSettings, &mut Edits) -> Option<Value>,
) -> Gesture {
=======
    scroll_id: &str,
    sync_group: Option<BakeSyncGroup>,
    contents: impl FnOnce(&mut TextureCraftApp, &mut Ui, &mut BakeSettings, Option<&RangeInclusive<usize>>, &mut BakeSettingEdits) -> Option<Value>,
) -> bool {
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    let set_index = app.session.ts();
    let Some(before) = app.session.doc.project.texture_sets.get(set_index).map(|texture_set| texture_set.bake.clone()) else { return Gesture::default() };

<<<<<<< HEAD
    // Kept across body runs, so a rerun of the pass shows and extends what the first run edited
    let mut settings = before.clone();
    let mut edits = Edits::new(ui.ctx().clone());
    let mut reset: Option<Value> = None;

    let mut panel = Panel::new(title);
    if let Some(strip) = strip {
        panel = panel.strip(strip);
    }
    panel.show(ui, |ui, _| {
        if let Some(fields) = contents(app, ui, &mut settings, &mut edits) {
            reset = Some(fields);
        }
    });

    if settings == before && reset.is_none() {
        return edits.gesture;
    }
=======
    let range = BakeSetSelection::range(ui.ctx(), &app.session);
    let mut edits = BakeSettingEdits::default();
    let mut settings = before.clone();
    let explicit = egui::ScrollArea::vertical()
        .id_salt(scroll_id)
        .auto_shrink([false; 2])
        .show(ui, |ui| contents(app, ui, &mut settings, range.as_ref(), &mut edits))
        .inner;

    // One drag is one undo step: a press's later changes continue its first one
    let changed = settings != before || explicit.is_some() || edits.has_edits();
    let Some(merge) = crate::widgets::press_edit(ui, ui.make_persistent_id((scroll_id, "press")), changed) else { return false };
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9

    let mut patch = settings_patch(&before, &settings);
    let position_one_axis = edits.position_one_axis;
    let output_size_linked = edits.output_size_linked;
    edits.apply(&mut patch);
    if let (Some(fields), Some(Value::Object(explicit))) = (patch.as_object_mut(), explicit) {
        fields.extend(explicit);
    }

<<<<<<< HEAD
    // A reset or a key press has no value step: it opens its own undo step
    let merge = !edits.merges.is_empty() && edits.merges.iter().all(|merge| *merge);
    app.run("bake.settings", json!({ "ts": texture_sets, "patch": patch, "merge": merge }));
    edits.gesture
=======
    let mut params = json!({ "merge": merge });
    params["patch"] = patch;
    if let Some(one_axis) = position_one_axis {
        params["positionOneAxis"] = json!(one_axis);
    }
    if let Some(linked) = output_size_linked {
        params["outputSizeLinked"] = json!(linked);
    }

    run_settings(app, range.as_ref(), sync_group, params)
}

/// A Shift range overrides the panel's usual sync group or active set
fn run_settings(app: &mut TextureCraftApp, range: Option<&RangeInclusive<usize>>, sync_group: Option<BakeSyncGroup>, mut params: Value) -> bool {
    if let Some(range) = range {
        params["ts"] = Value::Array(range.clone().map(Value::from).collect());
        params["exactTargets"] = Value::Bool(true);
    } else if let Some(group) = sync_group {
        params["ts"] = json!(app.session.doc.project.bake_synced_sets(app.session.ts(), group));
    }

    app.run("bake.settings", params).is_some()
}

/// What the 3D view shows while a bake runs: the newest finished map, one finished map or the material
fn preview_control(app: &mut TextureCraftApp, ui: &mut Ui) {
    use texturecraft_engine::PreviewShow;

    let Some(preview) = app.session.bake_preview.as_ref() else { return };

    let show = preview.show;

    // Finished maps of the set baking now can be pinned; the others are still neutral
    let rows: Vec<(BakedMap, bool)> =
        preview.current_set().map(|set| set.order.iter().map(|&map| (map, set.baked.maps.contains_key(&map))).collect()).unwrap_or_default();
    let text = match show {
        PreviewShow::Follow => tr("Follow Newest Map").to_owned(),
        PreviewShow::Material => tr("Material").to_owned(),
        PreviewShow::Pin(map) => trf("Mesh map: {map}", &[("map", &tr(crate::i18n::baked_map_label(map)))]),
    };

    let mut choice = None;
    egui::ComboBox::from_id_salt("bake_preview_show")
        .selected_text(text)
        .show_ui(ui, |ui| {
            if ui.selectable_label(show == PreviewShow::Follow, tr("Follow Newest Map")).clicked() {
                choice = Some(PreviewShow::Follow);
            }
            for (map, done) in rows {
                let label = trf("Mesh map: {map}", &[("map", &tr(crate::i18n::baked_map_label(map)))]);
                if ui.add_enabled(done, egui::Button::selectable(show == PreviewShow::Pin(map), label)).clicked() {
                    choice = Some(PreviewShow::Pin(map));
                }
            }
            if ui.selectable_label(show == PreviewShow::Material, tr("Material")).clicked() {
                choice = Some(PreviewShow::Material);
            }
        })
        .response
        .on_hover_text(tr(
            "What the 3D view shows while the bake runs: the newest finished map, one finished map, or the material. Maps not baked yet show a neutral value.",
        ));

    if let Some(show) = choice {
        app.run("bake.preview", json!({ "show": show.id() }));
    }
}

/// How many maps baking `texture_sets` makes, counted as the reference's Bake button counts them: checked maps × included UV tiles, per set
fn maps_to_bake(app: &TextureCraftApp, texture_sets: &[usize]) -> usize {
    texture_sets
        .iter()
        .filter_map(|index| app.session.doc.project.texture_sets.get(*index))
        .map(|set| {
            let tiles = if set.uv_tiles.is_empty() { 1 } else { set.uv_tiles.iter().filter(|tile| !set.bake_excluded_tiles.contains(tile)).count() };
            set.bake.maps.enabled().count() * tiles
        })
        .sum()
}

/// The bake bar's gap from the bottom of the 3D view, in points (the pre-bake warnings sit above it)
pub(super) const BAKE_BAR_MARGIN: f32 = 16.0;

pub(crate) fn bake_bar(app: &mut TextureCraftApp, ctx: &egui::Context, viewport: egui::Rect) {
    egui::Area::new(egui::Id::unique("bake_bar"))
        .constrain_to(viewport)
        .anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -BAKE_BAR_MARGIN))
        .default_width(0.0)
        .show(ctx, |ui| {
            if let Some(status) = app.bake_status() {
                ui.vertical_centered(|ui| ui.label(egui::RichText::new(status).strong()));
            }
            ui.horizontal(|ui| {
                if let Some(progress) = app.bake_progress() {
                    ui.add(egui::ProgressBar::new(progress).desired_width(220.0).show_percentage());
                    if ui.button(tr("Cancel")).clicked() {
                        app.cancel_bake();
                    }
                    preview_control(app, ui);
                } else {
                    let texture_sets: Vec<usize> = app
                        .session
                        .doc
                        .project
                        .texture_sets
                        .iter()
                        .enumerate()
                        .filter(|(_, texture_set)| texture_set.bake.common.is_enabled && texture_set.has_enabled_bake_tiles())
                        .map(|(index, _)| index)
                        .collect();
                    let maps = maps_to_bake(app, &texture_sets);
                    let label = trf("Bake ({n})", &[("n", &maps)]);
                    if ui.add_enabled(maps > 0, primary_button(ui, &label)).clicked() {
                        app.start_bake(texture_sets);
                    }
                }

                if ui.button(tr("Return to Painting Mode")).clicked() {
                    app.ui.mode = Mode::Painting;
                }
            });
        });
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}
