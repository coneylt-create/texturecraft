//! The Properties panel's contents in a popup at the cursor: a right click in the 3D or 2D view opens it

use craft::behavior::overlay::MinWidth;
use craft::ui::canvas::{ContextRequest, ContextSource};
use craft::ui::contract::ShowContainer as _;
use craft::ui::contract::overlay::{Dismiss, Outside, OverlayFit, ViewportShare};
use craft::ui::contract::{Bind, LeastWidth, PastEnd};
use craft::ui::popover::Popover;
use craft::ui::runtime::env::Env;
use egui::{Pos2, Rect, Ui};

use crate::TextureCraftApp;
<<<<<<< HEAD
use crate::i18n::tr;
=======
use crate::held_dialogs::HeldDialogs;
use crate::property_sheet::SectionScope;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
use crate::state::Mode;

/// Share of the view's height the popup fills before its contents scroll
const PROPERTIES_POPUP_MAX_HEIGHT_SHARE: f32 = 0.7;

/// The Properties popup over a view
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertiesPopup {
    /// Whether the popup is shown
    pub open: bool,
    /// Where its top-left corner hangs: the point of the right click that opened it
    pub at: Pos2,
    /// The view it opened over, which it stays inside
    pub bounds: Rect,
}

<<<<<<< HEAD
/// Opens the popup on a plain right click in a view: `context` is the view's canvas menu request of this pass, which
/// the tool host raises for a secondary press its tool did not take. Right drags the tool takes and modified clicks
/// keep their gestures.
pub(crate) fn open_on_right_click(app: &mut TextureCraftApp, context: Option<ContextRequest>, view: Rect, gesture_key_held: bool) {
=======
/// The popup's area, whose rect egui remembers between frames
pub fn area_id() -> egui::Id {
    egui::Id::unique("properties_popup")
}

/// Opens the popup for a routed context click while leaving drags to their gestures
pub(crate) fn open_on_right_click(app: &mut TextureCraftApp, ui: &Ui, response: &egui::Response, view: Rect, gesture_key_held: bool) {
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    let free = app.ui.mode == Mode::Painting
        && !app.properties_popup.open
        && !app.session.stroke_active()
        && app.moving_on_model.is_none()
        && !gesture_key_held
<<<<<<< HEAD
        && !app.picking_focus_distance
        && app.generator_point_pick.is_none();
    let Some(request) = context.filter(|request| request.source == ContextSource::Pointer && request.mods == Default::default()) else { return };
    if free {
        app.properties_popup = PropertiesPopup { open: true, at: request.at, bounds: view };
    }
}
=======
        && !crate::viewport::focus_picking(ui.ctx())
        && crate::generator_point_pick::armed(ui.ctx()).is_none()
        && ui.input(|input| app.bindings.mouse(crate::keymap::Mouse::Context, input.modifiers));
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9

/// Draws the open popup over its view and closes it when the app leaves Painting. A press outside closes it without
/// reaching the view, except while an eyedropper pick it started waits for its press on the model.
pub(crate) fn show(app: &mut TextureCraftApp, ui: &mut Ui) {
    if app.ui.mode != Mode::Painting {
        app.properties_popup.open = false;
    }

    let PropertiesPopup { open, at, bounds } = app.properties_popup;
    if !open {
        app.pick_press_held = false;
        return;
    }

    // The binding and the body both need the app: the open state goes through a local and is written back after
    let mut open = open;
    // The view may answer the pick earlier in the pass than this popup runs: the press that answered it is still the
    // pick's, so the popup keeps open through it, as production does
    if app.pick_press_held && !ui.input(|input| input.pointer.any_down() || input.pointer.any_pressed() || input.pointer.any_released()) {
        app.pick_press_held = false;
    }
<<<<<<< HEAD
    let outside = if app.screen_pick.armed().is_some() || app.pick_press_held { Outside::Keep } else { Outside::Absorb };
    let tokens = Env::of(ui).tokens.clone();
    let column = tokens.size.dock.column;
    let _ = Popover::new(tr("Properties"), Bind::bound(&mut open))
        .at_point(at)
        // As wide as the docked column, so its rows lay out as the docked panel's do and a wide row elides
        .max_width(LeastWidth::DockColumn)
        .overlay(|overlay| {
            overlay
                .bounds(bounds.shrink(tokens.space.inset.screen))
                .min_width(MinWidth::Points(column))
                .fit(OverlayFit::ContentCapped(ViewportShare::new(1.0, PROPERTIES_POPUP_MAX_HEIGHT_SHARE)))
                // The panel inside scrolls its own body, so its jump tabs stay put over it
                .body_scroll(false)
        })
        .dismiss(Dismiss::new().outside(outside))
        .show(ui, |ui, _| crate::properties_panel::properties(app, ui, PastEnd::WhenScrolling));
    // The popover's close joins one its body made this pass (an ID colour pick it started closes it), never undoing it
    app.properties_popup.open &= open;
=======
}

/// Draws the open popup when it owns input, with outside presses and mode changes closing it
pub(crate) fn show(app: &mut TextureCraftApp, ctx: &egui::Context) {
    if !app.session.project_open || app.properties_popup.is_none() {
        return;
    }

    let (any_down, pressed_at) = ctx.input(|input| (input.pointer.any_down(), input.pointer.press_origin().filter(|_| input.pointer.any_pressed())));

    match app.properties_popup {
        _ if app.ui.mode != Mode::Painting => app.properties_popup = None,
        Some(PropertiesPopup::Closing) if !any_down => app.properties_popup = None,
        Some(PropertiesPopup::Open { .. }) => {
            // This foreground area sits outside the viewport's disabled Ui
            if HeldDialogs::blocks_background_popup(ctx) {
                return;
            }

            let shown = ctx.memory(|memory| memory.area_rect(area_id()));
            let in_picker = |at: egui::Pos2| crate::color_picker::open_window(ctx).is_some_and(|picker| picker.contains(at));
            let outside = pressed_at.is_some_and(|at| shown.is_some_and(|rect| !rect.contains(at)) && !in_picker(at));

            // A child picker or an eyedropper press can land outside the panel
            if outside && !egui::Popup::is_any_open(ctx) && app.picking_color.is_none() {
                app.properties_popup = Some(PropertiesPopup::Closing);
            }
        }
        _ => {}
    }

    let Some(PropertiesPopup::Open { at, bounds }) = app.properties_popup else { return };

    let tokens = Tokens::get(ctx);
    egui::Area::new(area_id()).order(egui::Order::Foreground).fixed_pos(at).constrain_to(bounds.shrink(PROPERTIES_POPUP_VIEW_MARGIN)).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).fill(tokens.panel).inner_margin(egui::Margin::ZERO).show(ui, |ui| {
            ui.set_width(PROPERTIES_POPUP_WIDTH);

            // The area's remembered size would otherwise cap the scroll height
            ui.set_max_height(bounds.height() * PROPERTIES_POPUP_MAX_HEIGHT_SHARE);

            // A floating bar would cover the sliders' right-aligned values
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();

            // The docked panel's jump tabs on the top edge stay put while the sections scroll under them
            let scope = SectionScope::Popup;
            if let Some(tabs) = crate::dock::properties_tabs(app) {
                crate::property_sheet::section_tabs(ui, scope, ui.style().visuals.menu_corner_radius.nw, &tabs);
            }
            crate::dock::pinned_brush_preview(app, ui);
            crate::property_sheet::in_scope(ui, scope, |ui| {
                // A popup that fits its rows keeps its size; one that scrolls goes on until its last section's top
                let area = egui::ScrollArea::vertical().id_salt("properties_popup_scroll");
                crate::dock::properties_scrolled(app, ui, area, crate::past_end::PastEnd::WhenScrolling);
            });
        });
    });
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}
