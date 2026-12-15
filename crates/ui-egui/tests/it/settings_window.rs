//! Edit > Settings: the General, Shortcuts and Libraries pages, OK and Cancel.

use egui::{Event, Key, Modifiers, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use texturecraft_engine::Session;
use texturecraft_ui_egui::settings_window::{DEFAULT_LIBRARY_NOTE, GPU_RAYTRACING_UNAVAILABLE, PROJECT_OPEN_NOTE, gpu_raytracing_check};
use texturecraft_ui_egui::state::{LibraryLocation, Prefs, UiState};
<<<<<<< HEAD
=======
use texturecraft_ui_egui::ui_state_store::UiStateStore;
use texturecraft_ui_egui::unavailable::NOT_AVAILABLE;
use texturecraft_ui_egui::zoom_axis::ZoomAxis;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
use texturecraft_ui_egui::{TextureCraftApp, menus};

use crate::memory_storage::MemoryStorage;

fn harness(session: Session) -> Harness<'static, TextureCraftApp> {
    let mut h = Harness::builder()
        .with_size(egui::vec2(1600.0, 960.0))
        .with_context_setup(texturecraft_ui_egui::framework::install_headless)
        .build_eframe(|cc| TextureCraftApp::new(cc, session));

    // The exact-text checks need English, whatever the OS language is
    h.state_mut().ui.prefs.language = "en".into();
    h.run_steps(4);
    h
}

fn open_settings(h: &mut Harness<'_, TextureCraftApp>) {
    let ctx = h.ctx.clone();
    menus::invoke(h.state_mut(), &ctx, "ui.settings");
    h.run_steps(4);
}

/// Scroll the page to the widget labelled `label`, then click it.
fn click(h: &mut Harness<'_, TextureCraftApp>, label: &str) {
    h.get_by_label(label).scroll_to_me();
    h.run_steps(3);
    h.get_by_label(label).click();
    h.run_steps(4);
}

/// Opens the Settings page `name` from the page list (an open page is also a group named after it).
fn open_page(h: &mut Harness<'_, TextureCraftApp>, name: &str) {
    h.get_by_role_and_label(Role::ListItem, name).click();
    h.run_steps(4);
}

fn toggled(h: &Harness<'_, TextureCraftApp>, label: &str) -> bool {
    h.get_by_label(label).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)
}

/// The text field labelled `label`, focused and given `text`.
fn type_into(h: &mut Harness<'_, TextureCraftApp>, label: &str, text: &str) {
    h.get_by_role_and_label(Role::TextInput, label).focus();
    h.run_steps(2);
    h.get_by_role_and_label(Role::TextInput, label).type_text(text);
    h.run_steps(2);
}

<<<<<<< HEAD
fn press(h: &mut Harness<'_, TextureCraftApp>, modifiers: Modifiers, key: Key) {
    h.event(Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
=======
#[test]
fn the_zoom_axis_is_committed_by_ok_and_restored_from_ui_storage() {
    let mut harness = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    let mut storage = MemoryStorage::default();
    open_settings(&mut harness);

    let zoom_axis = harness.get_by_role_and_label(Role::ComboBox, "Zoom axis");
    assert_eq!(zoom_axis.value().as_deref(), Some("Vertical"));
    zoom_axis.scroll_to_me();
    harness.run_steps(3);
    harness.get_by_role_and_label(Role::ComboBox, "Zoom axis").focus();
    harness.run_steps(2);
    press_key(&mut harness, Key::Enter);
    click(&mut harness, "Horizontal");

    assert_eq!(harness.get_by_role_and_label(Role::ComboBox, "Zoom axis").value().as_deref(), Some("Horizontal"));
    assert_eq!(harness.state().ui.prefs.zoom_axis, ZoomAxis::Vertical);

    click(&mut harness, "OK");
    UiStateStore::new(None).save(&harness.state().ui, &mut storage);
    let reloaded = UiStateStore::new(None).load(Some(&storage)).expect("stored UI state");

    assert_eq!(reloaded.prefs.zoom_axis, ZoomAxis::Horizontal);
}

#[test]
fn the_left_column_switches_between_the_three_pages() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);

    let tab_center = |label| h.get_by_role_and_label(Role::Tab, label).rect().center();
    let [general, shortcuts, libraries] = ["General", "Shortcuts", "Libraries"].map(tab_center);
    assert_eq!(general.x, shortcuts.x);
    assert_eq!(shortcuts.x, libraries.x);
    assert!(general.y < shortcuts.y && shortcuts.y < libraries.y);

    assert_eq!(page(&h), Some(SettingsPage::General));
    assert!(toggled(&h, "General"), "the chosen page is highlighted");
    assert!(!toggled(&h, "Shortcuts"));
    assert!(h.query_by_label("INTERFACE OPTIONS").is_some());

    click(&mut h, "Shortcuts");
    assert_eq!(page(&h), Some(SettingsPage::Shortcuts));
    assert!(h.query_by_label("ACTIONS").is_some());
    assert!(h.query_by_label("INTERFACE OPTIONS").is_none());

    click(&mut h, "Libraries");
    assert_eq!(page(&h), Some(SettingsPage::Libraries));
    assert!(h.query_by_label("LIBRARY LOCATIONS").is_some());
    assert!(h.query_by_label(PROJECT_OPEN_NOTE).is_some());

    click(&mut h, "General");
    assert_eq!(page(&h), Some(SettingsPage::General));
}

#[test]
fn the_general_page_starts_at_the_reference_defaults() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);

    // Keep the app in English while the draft displays first-run defaults
    h.state_mut().ui.windows.settings_draft.as_mut().unwrap().prefs = Prefs::default();
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    h.run_steps(3);
}

/// The number field labelled `label`, its text replaced by `text` (empty: cleared) and committed by leaving it with
/// Tab. Enter would also press the window's OK.
fn edit_number(h: &mut Harness<'_, TextureCraftApp>, label: &str, text: &str) {
    h.get_by_role_and_label(Role::SpinButton, label).scroll_to_me();
    h.run_steps(3);
    h.get_by_role_and_label(Role::SpinButton, label).focus();
    h.run_steps(2);
    press(h, Modifiers::COMMAND, Key::A);
    press(h, Modifiers::NONE, Key::Backspace);
    if !text.is_empty() {
        h.get_by_role_and_label(Role::SpinButton, label).type_text(text);
        h.run_steps(2);
    }
    press(h, Modifiers::NONE, Key::Tab);
}

#[test]
fn gpu_budget_can_be_set_and_restored_to_auto() {
    let mut h = harness(Session::closed().unwrap());
    open_settings(&mut h);
    let budget = |h: &Harness<'_, TextureCraftApp>| h.state().ui.windows.settings_draft.as_ref().unwrap().prefs.gpu_memory_budget_mb;

    click(&mut h, "Auto GPU memory budget");
    assert!(budget(&h) > 0, "unticking Auto starts a size");

    edit_number(&mut h, "GPU memory budget", "256");
    assert_eq!(budget(&h), 256, "a typed size is the budget");

    click(&mut h, "Auto GPU memory budget");
    assert_eq!(budget(&h), 0, "ticking Auto stores 0");
}

#[test]
fn plus_leaves_a_saved_auto_cache_budget_for_a_cap() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    h.state_mut().ui.windows.settings_draft.as_mut().unwrap().prefs.cache_budget_mib = Some(0);
    h.run_steps(3);

    click(&mut h, "+, Larger cache budget");

    let cap = h.state().ui.windows.settings_draft.as_ref().unwrap().prefs.cache_budget_mib;
    assert!(cap.is_some_and(|mib| mib > 0), "a saved 0 is Auto, and + starts a cap from it: {cap:?}");
}

#[test]
fn minus_halves_the_cache_budget_and_returns_to_auto_below_one_megabyte() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    let cap = |h: &Harness<'_, TextureCraftApp>| h.state().ui.windows.settings_draft.as_ref().unwrap().prefs.cache_budget_mib;
    h.state_mut().ui.windows.settings_draft.as_mut().unwrap().prefs.cache_budget_mib = Some(3);
    h.run_steps(3);

    click(&mut h, "−, Smaller cache budget");
    let halved = cap(&h);
    click(&mut h, "−, Smaller cache budget");
    let below_one = cap(&h);
    click(&mut h, "−, Smaller cache budget");

    assert!(halved.is_some_and(|mib| (1..3).contains(&mib)), "3 MB halves to a smaller cap of at least 1 MB: {halved:?}");
    assert_eq!(below_one, None, "half of 1 MB is below 1 MB, which is Auto");
    assert_eq!(cap(&h), None, "Auto stays Auto");
}

#[test]
fn confirming_settings_keeps_a_texture_resolution_chosen_in_display_settings() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    let old_display = h.state().session.doc.project.display.clone();
    let ctx = h.ctx.clone();
    menus::invoke(h.state_mut(), &ctx, "ui.view.display");
    h.run_steps(4);

    let by_width = |left: &egui_kittest::Node<'_>, right: &egui_kittest::Node<'_>| left.rect().width().total_cmp(&right.rect().width());
    h.get_all_by_label("Render settings").max_by(by_width).unwrap().scroll_to_me();
    h.run_steps(3);
    h.get_all_by_label("Render settings").max_by(by_width).unwrap().click();
    h.run_steps(10);

    // The resolution changes in Display Settings first; Settings then opens and OK refreshes its draft over the prefs
    click(&mut h, "Half");
    assert_eq!(h.state().ui.prefs.viewport_texture, 1, "Display Settings applies the resolution immediately");
    open_settings(&mut h);
    click(&mut h, "OK");

    assert_eq!(h.state().ui.prefs.viewport_texture, 1, "Settings leaves the Display Settings choice in place");
    assert_eq!(h.state().session.doc.project.display, old_display, "viewport resolution is an app preference");
}

#[test]
fn show_world_axes_draws_the_3d_view_axes_and_off_hides_them() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    let painted_z = |h: &Harness<'_, TextureCraftApp>| {
        h.output().shapes.iter().filter(|clipped| matches!(&clipped.shape, egui::Shape::Text(text) if text.galley.text() == "Z")).count()
    };

    h.state_mut().ui.prefs.show_world_axes = true;
    h.run_steps(3);
    let shown = painted_z(&h);

    h.state_mut().ui.prefs.show_world_axes = false;
    h.run_steps(3);
    let hidden = painted_z(&h);

    assert_eq!(shown, hidden + 1, "the 3D view's Z axis letter is drawn only while Show world axes is on");
}

#[test]
fn the_local_cache_directory_takes_a_folder_and_r_goes_back_to_the_default() {
    let mut h = harness(Session::closed().unwrap());
    open_settings(&mut h);
    let folder = std::env::temp_dir().join("tc-settings-local-cache").display().to_string();
    let stored = |h: &Harness<'_, TextureCraftApp>| h.state().ui.windows.settings_draft.as_ref().unwrap().prefs.local_cache_directory.clone();

    type_into(&mut h, "Local cache directory", &folder);
    let typed = stored(&h);
    click(&mut h, "R, Reset to the default folder");
    let reset = stored(&h);

    assert_eq!(typed, folder);
    assert!(reset.is_empty(), "R goes back to the default folder");
}

#[test]
fn cancel_drops_the_changes_and_ok_applies_and_keeps_them() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    let before = h.state().ui.prefs.clone();
    open_settings(&mut h);
    h.get_by_role_and_label(Role::SpinButton, "Autosave every").set_value_accesskit(25.0);
    click(&mut h, "Show world axes");
    h.run_steps(2);

    assert_eq!(h.state().ui.prefs, before, "edits wait for OK");

    click(&mut h, "Cancel");

    assert!(!h.state().ui.windows.settings && h.state().ui.windows.settings_draft.is_none(), "Cancel closes the window");
    assert_eq!(h.state().ui.prefs, before, "Cancel drops the edits");

    open_settings(&mut h);
    assert_eq!(
        h.get_by_role_and_label(Role::SpinButton, "Autosave every").accesskit_node().numeric_value(),
        Some(f64::from(before.autosave_minutes)),
        "a new window starts from the settings in use"
    );

    h.get_by_role_and_label(Role::SpinButton, "Autosave every").set_value_accesskit(25.0);
    h.get_by_role_and_label(Role::SpinButton, "Max CPU threads for work").set_value_accesskit(1.0);
    h.get_by_role_and_label(Role::SpinButton, "Max project size on open").set_value_accesskit(12.0);
    h.run_steps(2);
    h.query_all_by_label("Inverse direction").next().unwrap().scroll_to_me();
    h.run_steps(3);
    h.query_all_by_label("Inverse direction").next().unwrap().click();
    h.run_steps(2);
    click(&mut h, "Show world axes");
    click(&mut h, "OK");

    let prefs = h.state().ui.prefs.clone();
    assert!(!h.state().ui.windows.settings, "OK closes the window");

    // The slider's end stores 0, which is the only step on a one-core machine
    let (cores, _) = texturecraft_engine::formats::available_save_resources();
    let expected_work_threads = if cores <= 1 { 0 } else { 1 };
    assert_eq!((prefs.autosave_minutes, prefs.work_threads, prefs.project_open_limit_gib), (25, expected_work_threads, 12));
    assert!(prefs.zoom_inverse && !prefs.wheel_inverse && !prefs.show_world_axes);
    assert!(prefs.drag_zoom_scale() < 0.0, "inverted zoom runs the other way");

    let mut storage = MemoryStorage::default();
    eframe::App::save(h.state_mut(), &mut storage);
    let restored: UiState = serde_json::from_str(&storage.values["ui.json"]).unwrap();
    assert_eq!(restored.prefs, prefs, "the settings are kept between runs");
}

#[test]
fn a_shortcut_edited_on_the_shortcuts_page_applies_on_ok() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    let settings_ok = h.get_by_role_and_label(Role::Button, "OK").rect();
    click(&mut h, "Edit Shortcuts...");

    // The dialog's chip for Save project's shortcut starts recording a replacement; F7 is free
    let save = texturecraft_ui_egui::keymap::bindings().iter().find(|b| b.id == "file.save").unwrap();
    let chip = format!("{}: ", save.label);
    let chip = h
        .get_all_by_role(Role::Button)
        .find(|node| node.accesskit_node().label().as_deref().is_some_and(|name| name.starts_with(&chip)))
        .expect("the chip of Save project's shortcut");
    chip.click();
    h.run_steps(3);
    press(&mut h, Modifiers::NONE, Key::F7);

    // Both windows have an OK; the dialog's is not where the Settings window's is
    let dialog_ok =
        h.get_all_by_role(Role::Button).filter(|node| node.accesskit_node().label().as_deref() == Some("OK")).find(|node| node.rect() != settings_ok);
    dialog_ok.expect("the Keyboard Shortcuts dialog's OK").click();
    h.run_steps(4);
    let edited = h.state().ui.windows.settings_draft.as_ref().unwrap().keymap.get("file.save").cloned();
    assert_eq!(edited.as_deref(), Some("F7"), "the dialog's OK puts the recorded key in the working copy");
    assert!(!h.state().ui.keymap.contains_key("file.save"), "the shortcut waits for the Settings window's OK");

    // Help > Shortcuts rebinds another item while Settings is open
    h.state_mut().ui.keymap.insert("ui.about".into(), "F9".into());

    click(&mut h, "OK");
    assert_eq!(h.state().ui.keymap.get("file.save").map(String::as_str), Some("F7"));
    assert_eq!(h.state().ui.keymap.get("ui.about").map(String::as_str), Some("F9"), "OK keeps a shortcut changed elsewhere");
}

#[test]
fn a_covered_shortcut_recorder_leaves_escape_to_the_top_dialog() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    let save = texturecraft_ui_egui::keymap::bindings().iter().find(|binding| binding.id == "file.save").unwrap();
    click(&mut h, &format!("Edit the shortcut of {}", save.label));
    assert!(h.query_by_label("Press a key...").is_some());

    h.state_mut().ui.windows.confirm_reset_ui = true;
    h.run_steps(3);
    h.key_press(Key::Escape);
    h.run_steps(3);

    assert!(!h.state().ui.windows.confirm_reset_ui, "Escape answers the top question");
    assert!(h.query_by_label("Press a key...").is_some(), "the covered recorder keeps waiting");
}

#[test]
fn a_library_location_is_added_removed_and_kept() {
    let mut h = harness(Session::closed().unwrap());
    let folder = std::env::temp_dir().join(format!("tc-settings-library-{}", std::process::id()));
    open_settings(&mut h);
    open_page(&mut h, "Libraries");
    for name in ["your_assets", "starter_assets"] {
        assert!(h.query_by_label(name).is_some(), "{name} is listed");
        assert!(h.get_by_label(&format!("Remove {name}")).accesskit_node().is_disabled(), "{name} is built in");
    }

    type_into(&mut h, "Name", "my_assets");
    type_into(&mut h, "Path", &folder.display().to_string());
    click(&mut h, "Add the location");
    assert!(h.query_by_label("my_assets").is_some(), "the new location is listed");
    click(&mut h, "OK");
    let added = LibraryLocation { name: "my_assets".into(), path: folder.display().to_string() };
    assert_eq!(h.state().ui.prefs.libraries, vec![added]);

    let mut storage = MemoryStorage::default();
    eframe::App::save(h.state_mut(), &mut storage);
    let restored: UiState = serde_json::from_str(&storage.values["ui.json"]).unwrap();
    assert_eq!(restored.prefs.libraries, h.state().ui.prefs.libraries, "added locations are kept between runs");

    open_settings(&mut h);
    open_page(&mut h, "Libraries");
    click(&mut h, "Remove my_assets");
    click(&mut h, "OK");
    assert!(h.state().ui.prefs.libraries.is_empty());
}

#[test]
fn library_locations_cannot_change_while_a_project_is_open() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    open_page(&mut h, "Libraries");
    assert!(h.query_by_role_and_label(Role::TextInput, "Name").is_none());
    assert!(h.query_by_label("Add the location").is_none());
    assert!(h.get_by_label("Remove your_assets").accesskit_node().is_disabled());
}

#[test]
fn changing_the_layout_through_control_keeps_pending_edits() {
    let mut harness = harness(texturecraft_engine::Session::closed().unwrap());
    open_settings(&mut harness);
    open_page(&mut harness, "Libraries");
    type_into(&mut harness, "Name", "Studio");
    harness.state_mut().ui.bake_preset_name = "Fast preview".into();
    let context = harness.ctx.clone();

    let parameters = serde_json::json!({"layout": "Only3D"});
    let reply = texturecraft_ui_egui::control::handle(harness.state_mut(), &context, "ui.set", &parameters);
    harness.run_steps(2);

    assert_eq!(reply["ok"], true);
    let draft = harness.state().ui.windows.settings_draft.as_ref().unwrap();
    assert_eq!(draft.library_name, "Studio");
    assert_eq!(harness.state().ui.bake_preset_name, "Fast preview");
}

#[test]
<<<<<<< HEAD
=======
fn closing_the_window_from_elsewhere_stops_waiting_for_a_key() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    let save = texturecraft_ui_egui::keymap::bindings().iter().find(|b| b.id == "file.save").unwrap();
    click(&mut h, &format!("Edit the shortcut of {}", save.label));
    assert!(texturecraft_ui_egui::keymap::capturing(&h.ctx), "the row waits for a key");

    // Reset UI, a layout or the control channel can close the window
    h.state_mut().ui.windows.settings = false;
    h.state_mut().ui.windows.settings_draft = None;
    h.run_steps(3);

    assert!(!texturecraft_ui_egui::keymap::capturing(&h.ctx), "shortcuts work again");
    assert!(h.state().ui.windows.settings_draft.is_none());
}

fn draft_keymap(h: &Harness<'_, TextureCraftApp>) -> texturecraft_ui_egui::keymap::Keymap {
    h.state().ui.windows.settings_draft.as_ref().unwrap().keymap.clone()
}

fn press_key(h: &mut Harness<'_, TextureCraftApp>, key: Key) {
    h.event(Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
}

#[test]
fn the_shortcuts_page_has_editable_sections_a_reference_and_reset_all_to_default() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    for text in ["ACTIONS", "MOUSE SHORTCUTS", "MODIFIERS SHORTCUTS", "REFERENCE"] {
        assert!(h.query_by_label(text).is_some(), "{text} is a section");
    }

    let left = h.get_by_role_and_label(Role::Label, "Hide UI").rect().left();
    for action in ["Camera rotate", "Rotate environment"] {
        assert_eq!(h.get_by_role_and_label(Role::Label, action).rect().left(), left);
        assert!(!h.get_by_label(&format!("Edit the shortcut of {action}")).accesskit_node().is_disabled());
    }
    for action in ["Use tool", "Context menu", "Snap stencil rotation", "Move the stencil"] {
        assert!(!h.get_by_label(&format!("Edit the shortcut of {action}")).accesskit_node().is_disabled());
    }
    assert!(h.query_by_role_and_label(Role::Label, "Camera zoom (wheel)").is_some());
    assert!(h.query_by_label("Edit the shortcut of Camera zoom (wheel)").is_none(), "wheel controls have no edit affordance");

    assert!(h.query_by_label("Remove shortcut 1 for Switch to baking mode").is_none());
    click(&mut h, "Remove shortcut 2 for Switch to baking mode");
    assert_eq!(draft_keymap(&h)["ui.mode.bake"], "F8");
    assert!(h.query_by_label("Remove shortcut 2 for Switch to baking mode").is_none());
    click(&mut h, "Reset shortcut for Switch to baking mode");
    assert!(h.query_by_label("Remove shortcut 2 for Switch to baking mode").is_some());

    click(&mut h, "Edit the shortcut of Transform stencil");
    press_key(&mut h, Key::K);
    assert_eq!(draft_keymap(&h).get("ui.hold.stencil").map(String::as_str), Some("K"));
    assert!(!h.state().ui.keymap.contains_key("ui.hold.stencil"));

    h.state_mut().ui.keymap.insert("ui.about".into(), "F9".into());
    let save = texturecraft_ui_egui::keymap::bindings().iter().find(|b| b.id == "file.save").unwrap();
    click(&mut h, &format!("Edit the shortcut of {}", save.label));
    press_key(&mut h, Key::F7);
    assert_eq!(draft_keymap(&h).get("file.save").map(String::as_str), Some("F7"));

    click(&mut h, "Reset all to default");
    assert!(draft_keymap(&h).is_empty(), "every shortcut is back to its default");
    assert_eq!(h.state().ui.keymap.get("ui.about").map(String::as_str), Some("F9"), "the app's shortcuts wait for OK");
    click(&mut h, "OK");
    assert!(!h.state().ui.keymap.contains_key("file.save"), "OK keeps the default");
    assert_eq!(h.state().ui.keymap.get("ui.about").map(String::as_str), Some("F9"), "a shortcut changed elsewhere stays");
}

#[test]
fn delete_clears_the_binding_that_waits_for_a_key() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    let save = texturecraft_ui_egui::keymap::bindings().iter().find(|b| b.id == "file.save").unwrap();
    click(&mut h, &format!("Edit the shortcut of {}", save.label));
    press_key(&mut h, Key::Delete);
    assert_eq!(draft_keymap(&h).get("file.save").map(String::as_str), Some(""), "the shortcut is cleared");
    click(&mut h, "OK");
    assert_eq!(texturecraft_ui_egui::keymap::shortcut_of(&h.state().ui.keymap, "file.save"), None);
}

#[test]
fn a_shared_shortcut_warns_by_name_and_keeps_ok_disabled_until_it_is_gone() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    h.ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    assert!(h.query_by_label(SHORTCUT_ERRORS).is_none() && !h.get_by_label("OK").accesskit_node().is_disabled());

    // "Ctrl+Z" is Undo's
    let save = texturecraft_ui_egui::keymap::bindings().iter().find(|b| b.id == "file.save").unwrap();
    click(&mut h, &format!("Edit the shortcut of {}", save.label));
    h.event(Event::Key { key: Key::Z, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND });
    h.run_steps(4);
    assert!(h.query_by_label_contains(SHORTCUT_ERRORS).is_some(), "the footer names the errors");
    assert!(h.get_by_label("OK").accesskit_node().is_disabled(), "OK waits for the conflict to go");
    h.get_by_label("OK").click();
    h.run_steps(3);
    assert!(h.state().ui.windows.settings, "a disabled OK keeps the window open");

    let warnings = h.query_all_by_label(egui_phosphor::regular::WARNING).count();
    assert!(warnings >= 2, "both rows carry a warning: {warnings}");

    // Hovering a warning shows the other action's name next to its own row
    let names = |h: &Harness<'_, TextureCraftApp>| h.query_all_by_label("Undo").count() + h.query_all_by_label(save.label).count();
    let before = names(&h);
    h.query_all_by_label(egui_phosphor::regular::WARNING).next().unwrap().hover();
    h.run_steps(6);
    assert_eq!(names(&h), before + 1, "the tooltip names the other action");

    // Clearing the new binding ends the conflict
    click(&mut h, &format!("Edit the shortcut of {}", save.label));
    press_key(&mut h, Key::Delete);
    assert!(h.query_by_label_contains(SHORTCUT_ERRORS).is_none());
    assert!(!h.get_by_label("OK").accesskit_node().is_disabled());
}

#[test]
fn the_window_reopens_on_the_page_that_was_open() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    click(&mut h, "Libraries");
    click(&mut h, "Cancel");
    open_settings(&mut h);
    assert_eq!(page(&h), Some(SettingsPage::Libraries));
    click(&mut h, "Shortcuts");
    click(&mut h, "OK");
    open_settings(&mut h);
    assert_eq!(page(&h), Some(SettingsPage::Shortcuts));
}

#[test]
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
fn the_libraries_page_hides_the_add_row_with_a_project_open_and_explains_the_default_library() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    h.ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
    open_settings(&mut h);
    open_page(&mut h, "Libraries");
    assert!(h.query_by_label(PROJECT_OPEN_NOTE).is_some());
    assert!(h.query_by_role_and_label(Role::TextInput, "Name").is_none(), "no add row while a project is open");
    assert!(h.query_by_label("Add the location").is_none());

    // Without a project the add row is back and the note is gone
    let mut h = harness(Session::closed().unwrap());
    h.ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
    open_settings(&mut h);
    open_page(&mut h, "Libraries");
    assert!(h.query_by_label(PROJECT_OPEN_NOTE).is_none());
    assert!(h.query_by_role_and_label(Role::TextInput, "Name").is_some());
    h.get_by_label("Remove your_assets").hover();
    h.run_steps(6);
    assert!(h.query_by_label(DEFAULT_LIBRARY_NOTE).is_some(), "the default library's minus says why it is off");
}

#[test]
fn gpu_raytracing_is_on_and_checkable_with_a_gpu_and_off_and_disabled_without() {
    let with_gpu = !cfg!(target_arch = "wasm32");
    assert_eq!(gpu_raytracing_check(true, true), (with_gpu, with_gpu), "supported hardware keeps it on and checkable");
    assert_eq!(gpu_raytracing_check(true, false), (with_gpu, false), "supported hardware shows the stored choice");
    assert_eq!(gpu_raytracing_check(false, true), (false, false), "without support it is off and disabled");
    assert!(texturecraft_ui_egui::settings_window::gpu_note_shown(None));

    // The baker selects its own adapter independently of the window
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    let supported = texturecraft_render::gpu_bake::raytracing_available();

    let check = h.get_by_label("Enable GPU raytracing");
    assert_eq!(!check.accesskit_node().is_disabled(), supported, "it can be changed exactly when there is a GPU");
    assert_eq!(toggled(&h, "Enable GPU raytracing"), supported, "it is on exactly when there is a GPU");
    assert_eq!(h.query_by_label(GPU_RAYTRACING_UNAVAILABLE).is_some(), !supported, "the note shows with no GPU and only then");
}

#[test]
fn recent_project_limit_applies_on_ok_and_persists() {
    let mut h = harness(Session::closed().unwrap());
    h.state_mut().ui.recent = (0..8).map(|i| format!("/projects/{i}.tcraft")).collect();
    open_settings(&mut h);
    h.get_by_label("Recent projects limit").scroll_to_me();
    h.run_steps(3);
    assert!(!h.get_by_label("Recent projects limit").accesskit_node().is_disabled());
    h.state_mut().ui.windows.settings_draft.as_mut().unwrap().prefs.recent_projects_limit = 3;
    click(&mut h, "Cancel");
    assert_eq!(h.state().ui.recent.len(), 8);
    open_settings(&mut h);
    h.state_mut().ui.windows.settings_draft.as_mut().unwrap().prefs.recent_projects_limit = 3;
    click(&mut h, "OK");
    assert_eq!(h.state().ui.recent, ["/projects/0.tcraft", "/projects/1.tcraft", "/projects/2.tcraft"]);
    texturecraft_ui_egui::windows::remember(h.state_mut(), "/projects/new.tcraft");
    assert_eq!(h.state().ui.recent, ["/projects/new.tcraft", "/projects/0.tcraft", "/projects/1.tcraft"]);
    let mut storage = MemoryStorage::default();
    eframe::App::save(h.state_mut(), &mut storage);
    let restored: UiState = serde_json::from_str(&storage.values["ui.json"]).unwrap();
    assert_eq!(restored.prefs.recent_projects_limit, 3);
    let ctx = h.ctx.clone();
    let reply = texturecraft_ui_egui::control::handle(h.state_mut(), &ctx, "ui.set", &serde_json::json!({"prefs":{"recent_projects_limit":0}}));
    assert_eq!(reply["ok"], true);
    texturecraft_ui_egui::windows::remember(h.state_mut(), "/projects/another.tcraft");
    assert!(h.state().ui.recent.is_empty());
}

#[test]
<<<<<<< HEAD
fn settings_general_has_a_working_background_color_with_two_eyedroppers() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);

    for side in ["Top background", "Bottom background"] {
        assert!(h.query_by_label(side).is_some(), "the {side} well is on the General page");
        let name = format!("Pick the {side} Color from the Screen");
        let eyedropper = h.get_by_role_and_label(Role::Button, &name);
        assert!(!eyedropper.accesskit_node().is_disabled(), "the {side} eyedropper works");
    }
    assert_eq!(h.state().ui.prefs.background, Prefs::default().background, "a first run shows the default background");
    let [_, bottom] = h.state().ui.prefs.background;

    // A colour picked from the screen for the top side lands in the draft, applies with OK, and only to its own side
    // The screen gives an sRGB sample; the draft holds its linear value
    let sample = craft::theme::Srgba::rgb(0.5, 0.2, 0.1);
    let top = sample.to_linear_rgb();
    h.get_by_role_and_label(Role::Button, "Pick the Top background Color from the Screen").click();
    h.run_steps(2);
    assert!(h.state_mut().screen_pick.answer_armed(sample), "the Top eyedropper waits for a colour");
    h.run_steps(3);
    assert_eq!(h.state().ui.windows.settings_draft.as_ref().unwrap().prefs.background[0], top, "the picked colour is in the draft");
    assert_ne!(h.state().ui.prefs.background[0], top, "the colour waits for OK");
    click(&mut h, "OK");

    assert_eq!(h.state().ui.prefs.background[0], top);
    assert_eq!(h.state().ui.prefs.background[1], bottom, "the bottom color is its own");
=======
fn shortcuts_are_suspended_throughout_settings() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    let initial = h.state().ui.layout;
    press_key(&mut h, Key::F2);
    assert_eq!(h.state().ui.layout, initial);
    click(&mut h, "Shortcuts");
    press_key(&mut h, Key::F3);
    press_key(&mut h, Key::Tab);
    assert_eq!(h.state().ui.layout, initial);
    assert!(!h.state().ui.hide_ui);
    click(&mut h, "Edit the shortcut of Save project");
    press_key(&mut h, Key::F3);
    assert_eq!(h.state().ui.layout, initial);
    assert_eq!(draft_keymap(&h).get("file.save").map(String::as_str), Some("F3"));
    click(&mut h, "Cancel");
}

#[test]
fn clicking_ok_while_recording_keeps_save_and_the_paint_gesture() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    let original = h.state().ui.keymap.clone();
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    click(&mut h, "Edit the shortcut of Save project");

    let pos = h.get_by_label("OK").rect().center();
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        h.run_steps(2);
    }

    assert!(!h.state().ui.windows.settings, "OK should work on the first click");
    assert_eq!(h.state().ui.keymap, original);
}

#[test]
fn mac_shortcuts_render_in_settings() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    h.ctx.set_os(egui::os::OperatingSystem::Mac);
    open_settings(&mut h);
    click(&mut h, "Shortcuts");

    assert!(h.query_by_label("⌘S").is_some() || h.query_by_label("Cmd+S").is_some());
}

#[test]
fn keyboard_and_mouse_alternatives_can_be_edited_separately() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    click(&mut h, "Add shortcut for Save project");
    let pos = h.get_by_label("OK").rect().center();
    let button = |h: &mut Harness<'_, TextureCraftApp>, modifiers| {
        for pressed in [true, false] {
            h.event(Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers });
            h.run_steps(2);
        }
    };
    button(&mut h, Modifiers::SHIFT);
    assert!(h.state().ui.windows.settings, "recording over OK must not click through");
    let draft = draft_keymap(&h);
    assert_eq!(draft["file.save"].lines().collect::<Vec<_>>(), ["Ctrl+S", "Shift+LMB"]);
    assert!(draft["mouse.line"].is_empty(), "the new action owns this shortcut");
    click(&mut h, "Reset shortcut for Paint a straight line");
    assert_eq!(draft_keymap(&h)["file.save"], "Ctrl+S");
    assert!(!draft_keymap(&h).contains_key("mouse.line"));
    click(&mut h, "Add shortcut for Save project");
    button(&mut h, Modifiers::SHIFT);
    click(&mut h, "Edit shortcut 2 for Save project");
    press_key(&mut h, Key::Delete);
    assert_eq!(draft_keymap(&h)["file.save"], "Ctrl+S");
    click(&mut h, "OK");
    assert_eq!(h.state().ui.keymap["file.save"], "Ctrl+S");
}

#[test]
fn the_mouse_recorder_waits_for_a_button_and_rejects_a_fourth_input() {
    let mut h = harness(texturecraft_engine::sample_session(128, 32).unwrap());
    open_settings(&mut h);
    click(&mut h, "Shortcuts");
    click(&mut h, "Edit the shortcut of Snap stencil rotation");
    press_key(&mut h, Key::ShiftLeft);
    press_key(&mut h, Key::K);
    let pos = h.get_by_label("OK").rect().center();
    for modifiers in [Modifiers::ALT | Modifiers::SHIFT, Modifiers::SHIFT] {
        for pressed in [true, false] {
            h.event(Event::PointerButton { pos, button: egui::PointerButton::Middle, pressed, modifiers });
            h.run_steps(2);
        }
        if modifiers.alt {
            assert!(h.query_by_label("Up to 3 inputs").is_some());
            assert!(draft_keymap(&h).is_empty());
        }
    }
    assert_eq!(draft_keymap(&h)["mouse.stencil.snap"], "Shift+K+MMB");
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}
