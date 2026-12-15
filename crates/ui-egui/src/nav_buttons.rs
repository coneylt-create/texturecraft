//! Orbit, pan and zoom buttons in the corner of the 3D and 2D views. Pressing one with the primary button (mouse or pen tip) and
//! dragging moves the view like the mouse shortcuts do, without painting, so a pen and tablet can navigate without a keyboard or wheel.

use crate::TextureCraftApp;
use crate::i18n::tr;
pub use crate::nav_button::NavButton;
pub use crate::nav_view::NavView;
use crate::viewport::DRAG_ZOOM_PER_POINT;
use craft::behavior::canvas::zoom;
use craft::behavior::kurbo::Size;
use craft::behavior::{CanvasView, GesturePhase};
use craft::ui::canvas_controls::{NavColumn, NavColumnButton, NavColumnOutput, NavDrag};
use craft::ui::layout::Placed;

/// The 2D zoom a drag changes per point, as an exponent: four wheel steps of 0.002 per point, a gesture speed. The
/// exponential keeps a long drag down from turning the zoom's sign.
const UV_DRAG_ZOOM_PER_POINT: f32 = 0.008;

/// The column of buttons of `view` for the view's furniture; `None` while the buttons are hidden. A drag on a
/// button comes back in `out` after the furniture is arranged, for [`apply`].
pub(crate) fn placed<'c>(app: &'c TextureCraftApp, view: NavView, out: &'c mut Option<NavColumnOutput>) -> Option<Placed<'c>> {
    if !app.ui.nav_buttons {
        return None;
    }
    // Owned: `Placed` keeps the column past this function
    let buttons: Vec<NavColumnButton> = view.buttons().iter().map(|button| NavColumnButton::new(button.icon(), tr(button.tooltip(view)))).collect();
    Some(Placed::with_output(("nav_buttons", view), NavColumn::new(tr("Navigation"), buttons), out))
}

/// Moves the view by a pass's drag on `button`, at the speeds and in the directions of the mouse shortcuts. `canvas` is
/// the 2D pane's view; the 3D pane has none and moves the session camera. The pass that begins the drag moves the
/// view by its own movement too, as the views' own drags do; a release or cancel moves nothing.
pub(crate) fn apply(app: &mut TextureCraftApp, view: NavView, button: NavButton, drag: NavDrag, canvas: Option<&mut CanvasView>, pixels_per_point: f32) {
    if !matches!(drag.phase, GesturePhase::Begin | GesturePhase::Update) || drag.delta == egui::Vec2::ZERO {
        return;
    }
<<<<<<< HEAD
    let delta = drag.delta;
    match (view, button, canvas) {
        (NavView::Scene, NavButton::Orbit, _) => crate::viewport::orbit(app, delta),
        (NavView::Scene, NavButton::Pan, _) => {
            let height = app.viewport_rect.height();
            app.session.camera.pan(delta.x / height, delta.y / height);
        }
        (NavView::Scene, NavButton::Zoom, _) => app.session.camera.zoom(-delta.y * DRAG_ZOOM_PER_POINT * app.ui.prefs.drag_zoom_scale()),
        // The texture follows the pointer
        (NavView::Uv, NavButton::Pan, Some(canvas)) => canvas.center -= canvas.unmap_vec(delta),
        (NavView::Uv, NavButton::Zoom, Some(canvas)) => {
            let atlas = app.session.doc.project.texture_sets.get(app.session.ts()).map_or((1, 1), |set| set.size());
            let scheme = crate::uv_view::uv_zoom_scheme(atlas, canvas.rect, pixels_per_point);
            let factor = f64::from((-delta.y * UV_DRAG_ZOOM_PER_POINT).exp());
            let size = Size::new(f64::from(atlas.0), f64::from(atlas.1));
            let device = scheme.clamp(zoom::device(canvas, pixels_per_point) * factor, size);
            // About the view's centre: the wheel zooms about the cursor, which is on the button here
            let centre = canvas.rect.center();
            zoom::about(canvas, centre, device, false, pixels_per_point);
=======

    let Some(strip) = strip_rect(rect, view) else { return };
    let tokens = Tokens::get(ui.ctx());
    let area_id = ui.scope_id().with(("nav_buttons", view));
    let zoom_axis = app.ui.prefs.zoom_axis;
    let invert_zoom = view == NavView::Scene && app.ui.prefs.zoom_inverse;

    // A separate layer keeps button presses out of painting and camera gestures
    Area::new(area_id).order(Order::Middle).fixed_pos(strip.min).constrain_to(rect).show(ui.ctx(), |ui| {
        // Capture presses in the gaps and around the strip too
        ui.allocate_rect(strip.expand(BUTTON_GAP), Sense::click_and_drag());

        for &button in view.buttons() {
            let Some(button_rect) = button_rect(rect, view, button) else { continue };
            let response = ui.interact(button_rect, area_id.with(button), Sense::click_and_drag());
            let response = response.on_hover_text(tr(button.tooltip(zoom_axis, invert_zoom))).on_hover_cursor(CursorIcon::Grab);
            let pressed = response.dragged_by(PointerButton::Primary);
            if pressed {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                apply(app, rect, view, button, response.drag_delta());
            }

            let fill = if pressed {
                tokens.tool_active
            } else if response.hovered() {
                tokens.row_hover
            } else {
                tokens.panel.gamma_multiply(0.85)
            };
            let color = if pressed { tokens.accent } else { tokens.text };
            ui.painter().rect_filled(button_rect, 4.0, fill);
            ui.painter().text(button_rect.center(), egui::Align2::CENTER_CENTER, button.icon(), egui::FontId::proportional(BUTTON_SIZE * 0.55), color);
        }
    });
}

/// Applies a drag of `delta` points on `button`. The UV Zoom button uses its own wheel-based scale.
fn apply(app: &mut TextureCraftApp, rect: Rect, view: NavView, button: NavButton, delta: Vec2) {
    let size = rect.size();

    match (view, button) {
        (NavView::Scene, NavButton::Orbit) => crate::viewport::orbit(app, delta),
        (NavView::Scene, NavButton::Pan) => app.session.camera.pan(delta.x / size.y, delta.y / size.y),
        (NavView::Scene, NavButton::Zoom) => {
            // A pending glide would restore its own distance on the next frame
            app.camera_glide = None;
            app.session.camera.zoom(app.ui.prefs.drag_zoom_in(delta) * DRAG_ZOOM_PER_POINT);
        }
        (NavView::Uv, NavButton::Pan) => {
            app.ui.uv_pan[0] += delta.x / size.x * 2.0;
            app.ui.uv_pan[1] -= delta.y / size.y * 2.0;
        }
        (NavView::Uv, NavButton::Zoom) => {
            // Anchor button drags at the view centre
            let old_zoom = app.ui.uv_zoom;
            let zoom_in_points = app.ui.prefs.zoom_axis.zoom_in_points(delta);
            let zoom_factor = 1.0 + zoom_in_points * UV_DRAG_ZOOM_PER_WHEEL * UV_WHEEL_ZOOM_PER_POINT;
            let new_zoom = (old_zoom * zoom_factor).clamp(UV_VIEW_MIN_ZOOM, UV_VIEW_MAX_ZOOM);

            for axis in 0..2 {
                app.ui.uv_pan[axis] *= new_zoom / old_zoom;
            }
            app.ui.uv_zoom = new_zoom;
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
        }
        (NavView::Uv, _, _) => {}
    }
}
