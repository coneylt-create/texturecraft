//! A generator's preview enlarged in a tool window, following its settings while they change

use craft::ui::contract::{Bind, Show as _, ShowContainer as _};
use craft::ui::dialog::Dialog;
use craft::ui::display::PictureSize;
use egui::{Align2, Ui};
use texturecraft_engine::core::{EffectKind, LayerId};

use crate::TextureCraftApp;
use crate::generator_panel::window_picture;
use crate::i18n::tr;

/// The open enlarged preview, if any: closed by its close action, and when its effect is gone or no longer a generator
pub(crate) fn show(app: &mut TextureCraftApp, ui: &mut Ui) {
    let Some(preview) = app.ui.windows.generator_preview.as_ref() else { return };
    let (effect, beside) = (preview.effect, preview.beside);
    let generator = match app.session.doc.project.effect(LayerId(effect)).map(|(_, effect)| &effect.kind) {
        Some(EffectKind::Generator(generator)) => generator.clone(),
        _ => {
            app.ui.windows.generator_preview = None;
            return;
        }
    };

    // It first opens beside the small preview it was asked from, then stays where it is moved
    let mut open = true;
<<<<<<< HEAD
    let shown: &TextureCraftApp = app;
    Dialog::new(tr(generator.kind.label())).modeless().resizable(true).first_place(beside, Align2::RIGHT_CENTER).opened(Bind::bound(&mut open)).show(
        ui,
        |ui, _| {
            window_picture(shown, effect, &generator).extent(PictureSize::Fill).show(ui);
        },
    );
=======
    let beside =
        ctx.data(|data| data.get_temp::<Rect>(anchor_id())).map_or(ctx.content_rect().center(), |small| pos2(small.left() - BESIDE_GAP, small.center().y));
    let window = crate::windows::window(ctx, "generator_preview", tr(generator.kind.label()), &mut open).default_width(DEFAULT_WIDTH);
    window.default_pos(beside).pivot(Align2::RIGHT_CENTER).show(ctx, |ui| {
        let side = ui.available_width().max(MIN_SIDE);
        let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, tr("Preview")));

        match &texture {
            Some(texture) => {
                ui.painter().image(texture.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            None => {
                ui.painter().rect_filled(rect, CornerRadius::ZERO, tokens.button);
                ctx.request_repaint_after(PICTURE_POLL);
            }
        }
    });
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9

    if !open {
        app.ui.windows.generator_preview = None;
    }
}
