//! File > Import resources...: a modeless dialog to collect files, set what each is for, and import them
//! together. Images become project resources; materials load as smart materials and MaterialX
//! documents as fill layers.
//!
//! The dialog's keys follow the framework: Escape closes it and Enter imports while the focus is inside
//! it and no field takes the key.

<<<<<<< HEAD
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};

use craft::behavior::{ColumnKey, ColumnWidth, Selection, keyed};
use craft::host::PickRequest;
use craft::theme::variant::Tone;
use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, ColumnSpec, Entry, Props as _, Show as _, ShowCollection as _, ShowContainer as _, TooltipSpec};
use craft::ui::dialog::Dialog;
use craft::ui::display::Text;
use craft::ui::layout_components::Row;
use craft::ui::list::ListRow;
use craft::ui::notices::{Notice, NoticeLayout};
use craft::ui::pickers::Select;
use craft::ui::sections::{DialogRole, FooterButton};
use craft::ui::table::Table;
use craft::ui::text::TextField;
=======
use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use egui::text_edit::TextEditState;
use egui::{Key, Modifiers};
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
use serde_json::json;

use crate::TextureCraftApp;
use crate::file_dialogs::Bound;
use crate::i18n::{tr, trf};
use crate::state::{ImportResources, ImportRow, ResourceUsage};
use crate::web_files::{IMAGE_EXTS, MATERIAL_EXTS};
use crate::windows::MATERIALX_EXT;

<<<<<<< HEAD
const NAME: ColumnKey = ColumnKey::new("name");
const PREFIX: ColumnKey = ColumnKey::new("prefix");
const USAGE: ColumnKey = ColumnKey::new("usage");

/// Rows the list shows before it scrolls.
const LIST_ROWS: u16 = 8;

/// Where the imported resources go; only the open project is available.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Destination {
    OpenProject,
    AssetLibrary,
}

/// An edit a row's field reports, applied after the table has run.
enum RowEdit {
    Prefix(String),
    Usage(ResourceUsage),
}

/// Opens the dialog with an empty list (an open dialog stays as it is) and closes Project Configuration.
pub(crate) fn open(app: &mut TextureCraftApp, ctx: &egui::Context) {
    static NEXT_OPENING_ID: AtomicU64 = AtomicU64::new(1);

    app.framework_dialogs.cancel::<crate::project_config::ProjectConfigDialog>(ctx);
    if app.ui.windows.import_resources.is_none() {
        app.ui.windows.import_resources = Some(ImportResources {
            project: app.session.project_id,
            opening_id: NEXT_OPENING_ID.fetch_add(1, Ordering::Relaxed),
            ..ImportResources::default()
        });
=======
type PrefixEditors = egui::cache::FramePublisher<egui::Id, TextEditState>;

/// Width of the window
const WINDOW_WIDTH_POINTS: f32 = 640.0;
/// Height of the file list
const LIST_HEIGHT_POINTS: f32 = 300.0;
// Initial space for the title, file controls, destination and footer
const WINDOW_CHROME_HEIGHT_POINTS: f32 = 200.0;
/// Width of a row's prefix field and usage dropdown
const PREFIX_WIDTH_POINTS: f32 = 160.0;
const USAGE_WIDTH_POINTS: f32 = 110.0;
/// Width of the destination dropdown
const TARGET_WIDTH_POINTS: f32 = 190.0;
/// Keep space for the file name in a narrow row
const MIN_NAME_WIDTH_POINTS: f32 = 40.0;
const CONTROL_GAP_POINTS: f32 = 4.0;
const SECTION_GAP_POINTS: f32 = 8.0;

/// Opens the window with an empty list (an open window stays as it is)
pub(crate) fn open(app: &mut TextureCraftApp) {
    app.ui.windows.project_config = None;
    dialog_for_project(app);
}

fn dialog_for_project(app: &mut TextureCraftApp) -> &mut ImportResources {
    static NEXT_OPENING_ID: AtomicU64 = AtomicU64::new(1);

    let project = app.session.project_id;
    let dialog = &mut app.ui.windows.import_resources;
    if dialog.as_ref().is_some_and(|window| window.project != project) {
        *dialog = None;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    }

    dialog.get_or_insert_with(|| ImportResources { project, opening_id: NEXT_OPENING_ID.fetch_add(1, Ordering::Relaxed), ..ImportResources::default() })
}

/// Queue loose desktop images, announcing at most one rejection across the drop's image groups
pub(crate) fn queue_dropped_images(app: &mut TextureCraftApp, paths: Vec<PathBuf>, rejection_announced: &mut bool) {
    if paths.is_empty() {
        return;
    }

    if !app.session.project_open {
        if !*rejection_announced {
            app.toast(tr("No project is open"), true);
            app.announce_latest_toast();
            *rejection_announced = true;
        }

        return;
    }

    let window = dialog_for_project(app);
    window.filter = None;
    add_paths(window, paths, ResourceUsage::Texture);
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn announce_drop_additions(app: &mut TextureCraftApp, queue_before_drop: Option<(u64, usize)>) {
    let Some(window) = app.ui.windows.import_resources.as_ref().filter(|window| window.project == app.session.project_id) else { return };

    // A replacement dialog starts with an empty queue for this count
    let previous_row_count = queue_before_drop.filter(|(opening_id, _)| *opening_id == window.opening_id).map_or(0, |(_, row_count)| row_count);
    let message = match window.rows.len().saturating_sub(previous_row_count) {
        0 => return,
        1 => tr("Queued 1 file for import").to_owned(),
        count => trf("Queued {count} files for import", &[("count", &count)]),
    };

    app.toast(message, false);
    app.announce_latest_toast();
}

fn add_paths(window: &mut ImportResources, paths: Vec<PathBuf>, usage: ResourceUsage) {
    // For one or two paths, scanning the rows costs less than building an index
    const LINEAR_LOOKUP_LIMIT: usize = 2;
    if paths.len() <= LINEAR_LOOKUP_LIMIT {
        for path in paths {
            if !window.rows.iter().any(|row| row.path == path) {
                push_row(window, path, usage);
            }
        }

        return;
    }

    // The index borrows paths so the new rows can take ownership without cloning them
    let mut seen_paths: HashSet<_> = window.rows.iter().map(|row| row.path.as_path()).collect();
    let new_path_flags: Vec<_> = paths.iter().map(|path| seen_paths.insert(path.as_path())).collect();
    drop(seen_paths);

    let new_paths: Vec<_> = paths.into_iter().zip(new_path_flags).filter_map(|(path, is_new)| is_new.then_some(path)).collect();
    window.rows.reserve(new_paths.len());
    for path in new_paths {
        push_row(window, path, usage);
    }
}

fn push_row(window: &mut ImportResources, path: PathBuf, usage: ResourceUsage) {
    window.rows.push(ImportRow { id: window.next_row, path, prefix: String::new(), usage });
    window.next_row += 1;
}

<<<<<<< HEAD
=======
/// The keys of the open window: Escape closes it, Enter imports unless a text field or button had
/// the keyboard. An open dropdown takes both first.
pub(crate) fn keys_in(app: &mut TextureCraftApp, input: &mut egui::InputState, nothing_focused: bool, popup_open: bool) {
    if popup_open || app.pbr_import.is_some() {
        return;
    }

    let escape = input.consume_key(Modifiers::NONE, Key::Escape);
    let enter = input.consume_key(Modifiers::NONE, Key::Enter);
    if escape {
        app.ui.windows.import_resources = None;
    } else if enter
        && nothing_focused
        && let Some(window) = app.ui.windows.import_resources.as_mut()
    {
        window.confirm = true;
    }
}

>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
fn extension_of(row: &ImportRow) -> Option<&str> {
    row.path.extension().and_then(|extension| extension.to_str())
}

fn is_smart_material_extension(extension: &str) -> bool {
    MATERIAL_EXTS.iter().any(|material_extension| extension.eq_ignore_ascii_case(material_extension))
}

/// Whether the file is a material (a smart material or a MaterialX document, so it has no usage or prefix)
fn is_material(row: &ImportRow) -> bool {
    extension_of(row).is_some_and(|extension| extension.eq_ignore_ascii_case(MATERIALX_EXT) || is_smart_material_extension(extension))
}

fn file_name(row: &ImportRow) -> String {
    row.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| row.path.display().to_string())
}

/// The usages a row's dropdown offers; the ones not available yet are listed disabled.
fn usage_entries() -> Vec<Entry<ResourceUsage>> {
    // `disabled_reason` disables the entry it explains, so only the usages not available yet carry it
    ResourceUsage::ALL
        .into_iter()
        .map(|usage| {
            let entry = Entry::new(usage, usage.name());
            if usage.available() { entry } else { entry.disabled_reason(tr("Not available yet")) }
        })
        .collect()
}

/// Sets the usage a row's dropdown chose. On a row of a multi-selection it applies to every selected image,
/// hidden rows included; materials keep none.
fn apply_usage(window: &mut ImportResources, id: u64, usage: ResourceUsage) {
    let selected: HashSet<u64> = window.selection.items.iter().copied().collect();
    if selected.contains(&id) && selected.len() > 1 {
        for row in window.rows.iter_mut().filter(|row| selected.contains(&row.id) && !is_material(row)) {
            row.usage = usage;
        }
    } else if let Some(row) = window.rows.iter_mut().find(|row| row.id == id) {
        row.usage = usage;
    }
}

<<<<<<< HEAD
/// Shows the dialog while it is open and runs what it asked for.
pub(crate) fn show(app: &mut TextureCraftApp, ui: &mut egui::Ui) {
=======
fn show_prefix(ui: &mut egui::Ui, opening_id: u64, row: &mut ImportRow, material: bool) {
    // Keep prefix focus with the row when the filter changes its position
    let id = egui::Id::unique(("import_resource_prefix", opening_id, row.id));
    if let Some(state) = ui.memory_mut(|memory| memory.caches.cache::<PrefixEditors>().get(&id).cloned()) {
        state.store(ui.ctx(), id);
    }

    let prefix = ui.add_enabled(!material, |ui: &mut egui::Ui| {
        let output = egui::TextEdit::singleline(&mut row.prefix).id(id).hint_text(tr("Optional prefix/path...")).desired_width(PREFIX_WIDTH_POINTS).show(ui);

        // Keep cursor and undo state only while the prefix field is drawn
        ui.memory_mut(|memory| {
            memory.data.remove::<TextEditState>(id);
            memory.caches.cache::<PrefixEditors>().set(id, output.state);
        });
        output.response.response
    });

    if material {
        prefix.on_disabled_hover_text(tr("Materials keep their own name"));
    } else {
        prefix.on_hover_text(tr("Put in front of the resource's name. Characters other than letters, digits and _ . - become _"));
    }
}

pub(crate) fn show(app: &mut TextureCraftApp, ctx: &egui::Context) {
    // Let the active form finish before showing images queued by an external drop
    if app.pbr_import.is_some() || app.ui.windows.project_config.is_some() {
        return;
    }

>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    let Some(mut window) = app.ui.windows.import_resources.take() else { return };

    // Files chosen for another project cannot be imported here
    if window.project != app.session.project_id {
        return;
    }

    // A filter whose rows are gone shows everything again
    if window.filter.is_some_and(|usage| !window.rows.iter().any(|row| row.usage == usage)) {
        window.filter = None;
    }

    let project_open = app.session.project_open;
    let can_import = project_open && !window.rows.is_empty();
    let has_selection = !window.selection.items.is_empty();
    let shown_filter = window.filter;
    let visible: Vec<u64> = window.rows.iter().filter(|row| shown_filter.is_none_or(|usage| row.usage == usage)).map(|row| row.id).collect();

    let mut open = true;
    let edits: RefCell<Vec<(u64, RowEdit)>> = RefCell::new(Vec::new());
    let (add, remove) = (Cell::new(false), Cell::new(false));

<<<<<<< HEAD
    let picked = {
        let ImportResources { rows, selection, filter, .. } = &mut window;
        let rows: &[ImportRow] = rows;

        let mut filter_entries = vec![Entry::new(None, trf("All files ({count})", &[("count", &rows.len())]))];
        for usage in ResourceUsage::ALL {
            let count = rows.iter().filter(|row| row.usage == usage).count();
            if count > 0 {
                filter_entries.push(Entry::new(Some(usage), trf("{usage} ({count})", &[("usage", &usage.name()), ("count", &count)])));
            }
        }
        let usages = usage_entries();
        let destinations = [
            Entry::new(Destination::OpenProject, tr("Open project")),
            Entry::new(Destination::AssetLibrary, tr("Asset library")).enabled(false).disabled_reason(tr("Not available yet")),
        ];
        let by_id: HashMap<u64, &ImportRow> = rows.iter().map(|row| (row.id, row)).collect();
        let columns = vec![
            ColumnSpec::new(NAME, tr("Name"), ColumnWidth::fill(1.0)),
            ColumnSpec::new(PREFIX, tr("Prefix"), ColumnWidth::Controls(8.0)),
            ColumnSpec::new(USAGE, tr("Usage"), ColumnWidth::Controls(5.0)),
        ];
        let source = keyed(&visible, |id: &u64| *id);

        let shown = Dialog::new(tr("Import Resources"))
            .opened(Bind::bound(&mut open))
            .modeless()
            .resizable(true)
            .close_on_enter(true)
            .buttons([
                FooterButton::new(tr("Import"), DialogRole::Accept).stays_open(true).enabled(can_import),
                FooterButton::new(tr("Cancel"), DialogRole::Cancel),
            ])
            .show(ui, |ui, _| {
                Row::new().show(ui, |ui, _| {
                    Text::new(tr("Choose files and assign their roles")).show(ui);
                    add.set(Button::new(tr("Add resources")).show(ui).clicked());
                    remove.set(Button::new(tr("Remove selected resources")).enabled(has_selection).show(ui).clicked());
=======
    crate::windows::dialog(ctx, crate::windows::IMPORT_RESOURCES_DIALOG_ID, tr("Import Resources"), &mut open)
        .configure(|window| window.default_size(egui::vec2(WINDOW_WIDTH_POINTS, LIST_HEIGHT_POINTS + WINDOW_CHROME_HEIGHT_POINTS)))
        .show(ctx, |ui| {
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        cancel = ui.button(tr("Cancel")).clicked();
                        import |= ui.add_enabled(app.session.project_open && !window.rows.is_empty(), primary_button(ui, tr("Import"))).clicked();
                    });
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
                });
                Select::new(tr("Filter by usage"), Bind::bound(&mut *filter), &filter_entries).show(ui);

                let edits = &edits;
                let usages = &usages;
                let by_id = &by_id;
                let _ = Table::<u64>::new(tr("Resources"), columns.clone())
                    .min_rows(LIST_ROWS)
                    .max_rows(LIST_ROWS)
                    .selection(Bind::bound(&mut *selection))
                    .show_items(ui, &source, &mut |key, icx| {
                        let Some(row) = by_id.get(key) else { return ListRow::new(String::new()).cells(icx.cells()) };
                        let (id, material) = (row.id, is_material(row));

                        let prefix = TextField::new(tr("Prefix"), Bind::given(row.prefix.clone()))
                            .placeholder(tr("Optional prefix/path..."))
                            .enabled(!material)
                            .tooltip(
                                TooltipSpec::new(tr("Put in front of the resource's name. Characters other than letters, digits and _ . - become _"))
                                    .disabled_text(tr("Materials keep their own name")),
                            );
                        let usage = Select::new(tr("Usage"), Bind::given(row.usage), usages).enabled(!material);
                        let usage = if material {
                            usage.tooltip(TooltipSpec::new(tr("Materials need no usage")).disabled_text(tr("Materials need no usage")))
                        } else {
                            usage
                        };

                        ListRow::new(file_name(row))
                            .cells(icx.cells())
                            .tooltip(row.path.display().to_string())
                            .cell_field(PREFIX, prefix, move |out| {
                                if let Some(text) = out.value() {
                                    edits.borrow_mut().push((id, RowEdit::Prefix(text.clone())));
                                }
                            })
                            .cell_field(USAGE, usage, move |out| {
                                if let Some(usage) = out.value().copied() {
                                    edits.borrow_mut().push((id, RowEdit::Usage(usage)));
                                }
                            })
                    });

                if !project_open {
                    Notice::new(Tone::Info, tr("Open a project to import resources. Importing into the asset library is not available yet."))
                        .layout(NoticeLayout::Inline)
                        .show(ui);
                }
<<<<<<< HEAD
                let _ = Select::new(tr("Destination"), Bind::given(Destination::OpenProject), &destinations).show(ui);
=======

                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        egui::ComboBox::from_id_salt("import_target").width(TARGET_WIDTH_POINTS).selected_text(tr("Open project")).show_ui(ui, |ui| {
                            if ui.selectable_label(true, tr("Open project")).clicked() {
                                ui.close();
                            }

                            ui.add_enabled(false, egui::Button::selectable(false, tr("Asset library"))).on_disabled_hover_text(tr("Not available yet"));
                        });
                        ui.label(tr("Destination"));
                    });
                });
                ui.add_space(SECTION_GAP_POINTS);
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(tr("Choose files and assign their roles"));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_enabled_ui(!window.selected.is_empty(), |ui| {
                                remove = ui.button(tr("Remove selected resources")).clicked();
                            });
                            add = ui.button(tr("Add resources")).clicked();
                        });
                    });
                    ui.add_space(CONTROL_GAP_POINTS);

                    let all_label = trf("All files ({count})", &[("count", &window.rows.len())]);
                    let filter_text = match window.filter {
                        None => all_label.clone(),
                        Some(usage) => {
                            trf("{usage} ({count})", &[("usage", &usage.name()), ("count", &window.rows.iter().filter(|row| row.usage == usage).count())])
                        }
                    };
                    egui::ComboBox::from_id_salt("import_filter").width(ui.available_width()).selected_text(filter_text).show_ui(ui, |ui| {
                        if ui.selectable_label(window.filter.is_none(), &all_label).clicked() {
                            window.filter = None;
                        }

                        // Only usages some row has, so the list is never empty by filter
                        for usage in ResourceUsage::ALL {
                            let count = window.rows.iter().filter(|row| row.usage == usage).count();
                            if count > 0 && ui.selectable_label(window.filter == Some(usage), format!("{} ({count})", usage.name())).clicked() {
                                window.filter = Some(usage);
                            }
                        }
                    });
                    ui.add_space(CONTROL_GAP_POINTS);

                    let filter = window.filter;
                    let visible = |row: &ImportRow| filter.is_none_or(|usage| row.usage == usage);
                    let modifiers = ui.input(|i| i.modifiers);
                    let mut clicked_row = None;
                    let mut selected_usage = None;

                    let list_height = ui.available_height().max(0.0);
                    egui::ScrollArea::both().min_scrolled_width(0.0).min_scrolled_height(0.0).max_height(list_height).auto_shrink([false, false]).show(
                        ui,
                        |ui| {
                            for row in window.rows.iter_mut().filter(|row| visible(row)) {
                                let material = is_material(row);
                                let selected = window.selected.contains(&row.id);

                                ui.horizontal(|ui| {
                                    let name_width = (ui.available_width() - PREFIX_WIDTH_POINTS - USAGE_WIDTH_POINTS - 2.0 * ui.spacing().item_spacing.x)
                                        .max(MIN_NAME_WIDTH_POINTS);
                                    let name =
                                        ui.add_sized([name_width, ui.spacing().interact_size.y], egui::Button::selectable(selected, file_name(row)).truncate());
                                    if name.on_hover_text(row.path.display().to_string()).clicked() {
                                        clicked_row = Some(row.id);
                                    }

                                    show_prefix(ui, window.opening_id, row, material);

                                    ui.add_enabled_ui(!material, |ui| {
                                        egui::ComboBox::from_id_salt(("import_usage", row.id))
                                            .width(USAGE_WIDTH_POINTS)
                                            .selected_text(row.usage.name())
                                            .show_ui(ui, |ui| {
                                                for usage in ResourceUsage::ALL {
                                                    let available = usage.available();
                                                    let item = ui.add_enabled(available, egui::Button::selectable(row.usage == usage, usage.name()));
                                                    if !available {
                                                        item.on_disabled_hover_text(tr("Not available yet"));
                                                    } else if item.clicked() {
                                                        if selected && window.selected.len() > 1 {
                                                            selected_usage = Some(usage);
                                                        } else {
                                                            row.usage = usage;
                                                        }

                                                        ui.close();
                                                    }
                                                }
                                            });
                                    })
                                    .response
                                    .on_disabled_hover_text(tr("Materials need no usage"));
                                });
                            }
                        },
                    );

                    // Include selected rows hidden by the filter
                    if let Some(usage) = selected_usage {
                        for row in &mut window.rows {
                            if window.selected.contains(&row.id) && !is_material(row) {
                                row.usage = usage;
                            }
                        }
                    }

                    if let Some(id) = clicked_row {
                        let visible: Vec<u64> =
                            if modifiers.shift { window.rows.iter().filter(|row| visible(row)).map(|row| row.id).collect() } else { Vec::new() };
                        click_row(&mut window, &visible, id, modifiers);
                    }
                });
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
            });
        shown.output.picked
    };

    for (id, edit) in edits.into_inner() {
        match edit {
            RowEdit::Prefix(prefix) => {
                if let Some(row) = window.rows.iter_mut().find(|row| row.id == id) {
                    row.prefix = prefix;
                }
            }
            RowEdit::Usage(usage) => apply_usage(&mut window, id, usage),
        }
    }

    if !open {
        return;
    }

    if remove.get() {
        let selected: HashSet<u64> = window.selection.items.iter().copied().collect();
        window.rows.retain(|row| !selected.contains(&row.id));
        window.selection = Selection::default();
    }

    if add.get() {
        let mut extensions: Vec<&str> = IMAGE_EXTS.to_vec();
        extensions.extend_from_slice(MATERIAL_EXTS);
        extensions.push(MATERIALX_EXT);
        let opening_id = window.opening_id;
        app.ask_file(PickRequest::open_many("resources").filter(tr("Resources"), &extensions), Bound::Project, move |app, paths| {
            let Some(stored) = app.ui.windows.import_resources.as_mut().filter(|stored| stored.opening_id == opening_id) else { return };

            add_paths(stored, paths, ResourceUsage::Undefined);
        });
    }

    if picked == Some(0) && can_import {
        window.rows.retain(|row| !import_row(app, row));
        if window.rows.is_empty() {
            app.ui.dock.focus(crate::docking::Panel::Assets);
            return;
        }

        window.selection = Selection::default();
    }

    // File picker answers run between frames after the dialog state is restored
    app.ui.windows.import_resources = Some(window);
}

/// Returns true once the resource has been imported or a linked material cook has been queued.
fn import_row(app: &mut TextureCraftApp, row: &ImportRow) -> bool {
    let Some(path) = row.path.to_str() else {
        app.toast(trf("Could not import a path that is not UTF-8: {path}", &[("path", &row.path.display())]), true);
        return false;
    };

    if let Some(extension) = extension_of(row) {
        if extension.eq_ignore_ascii_case(MATERIALX_EXT) {
            return crate::windows::import_materialx(app, path);
        }

        if is_smart_material_extension(extension) {
            return app.run("material.load", json!({ "path": path })).is_some();
        }
    }

    let Some(result) = app.run("resource.import", json!({ "path": path, "prefix": row.prefix })) else { return false };

    let name = result["name"].as_str().unwrap_or_default();
    app.toast(trf("Imported {name}", &[("name", &name)]), false);

    match row.usage {
        ResourceUsage::Environment => crate::web_files::use_environment(app, name),
        ResourceUsage::Alpha => {
            if app.run("tool.brush", json!({ "alpha": { "image": name } })).is_some() {
                app.toast(trf("Brush alpha: {name}", &[("name", &name)]), false);
            }
        }
        ResourceUsage::Undefined | ResourceUsage::Texture | ResourceUsage::ColorLut | ResourceUsage::PostFx => {}
    }

    true
}
