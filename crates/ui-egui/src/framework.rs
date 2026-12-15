//! The craft-ui runtime, hosted from TextureCraft's own eframe `App` (craft-libs docs/craft-framework.md, section 2.2).
//! The desktop app calls [`install`] once, [`TextureCraftApp::before_input`] in `raw_input_hook`,
//! [`TextureCraftApp::close_path`] last in `logic`, and [`before_ui`] first in `ui`; the browser build and tests
//! install with [`install_headless`]. The framework dialogs run on [`TextureCraftApp::framework_dialogs`] after
//! TextureCraft's own UI.
//!
//! Before each frame's passes, `frame_input` hands the runtime the app's command catalog, the user's shortcut
//! overrides and the command states, and takes the app-scope commands the runtime fired (keys, menu rows, the clipboard
//! events of every window), which `menus::run_fired` runs in the same frame. The 3D and 2D views are framework canvases:
//! with nothing or a view focused the window's shortcuts run ([`widget_has_keyboard`]), and a bare Tab toggles the
//! window's panels where the Show or Hide Panels command keeps its Tab binding. The window's Escape is taken with
//! [`take_window_cancel`].

use std::sync::Arc;

use craft::host::target::ShellInfo;
use craft::host::{AppInfo, Host};
use craft::ui::runtime::commands::CommandInput;
use craft::ui::runtime::env::{RootEnv, Scale};
use craft::ui::runtime::frame::{FrameInput, FrameOutput};
use craft::ui::runtime::keys::{Intent, with_window_intents};
#[cfg(not(target_arch = "wasm32"))]
use craft::ui::runtime::pen::PenSource;
use craft::ui::shell::embed::{self, CloseDecision};
use craft::window::policy::Decision;
use craft::window::system::WindowSystem;

use crate::TextureCraftApp;

#[cfg(any(windows, all(test, not(target_arch = "wasm32"))))]
mod pen_contact_filter;
#[cfg(any(windows, all(test, not(target_arch = "wasm32"))))]
pub(crate) mod pen_contacts;
#[cfg(windows)]
pub use pen_contacts::PenContacts;

/// Each pass of the root window, first in `App::ui`: hands the runtime the native window it answers the hit test of
/// (Windows) and fits the window to its monitor once.
#[cfg(not(target_arch = "wasm32"))]
pub use craft::ui::shell::embed::before_ui;

/// Which window system the app installed the runtime with: the app's own choice at install, read by what opens OS
/// windows or the OS file manager.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Windowing {
    /// The OS's windows (the desktop app).
    #[cfg(not(target_arch = "wasm32"))]
    Os,
    /// No windows of its own: the browser canvas and test windows.
    None,
}

/// The context slot the installed [`Windowing`] is kept under.
fn windowing_id() -> egui::Id {
    egui::Id::unique("texturecraft.windowing")
}

/// The window system the runtime was installed with on `ctx`; [`Windowing::None`] before any install.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn windowing(ctx: &egui::Context) -> Windowing {
    ctx.data(|data| data.get_temp::<Windowing>(windowing_id())).unwrap_or(Windowing::None)
}

/// The context slot the installed [`PenSource`] is kept under, for [`feed_pen`].
#[cfg(not(target_arch = "wasm32"))]
fn pen_id() -> egui::Id {
    egui::Id::unique("texturecraft.pen")
}

fn install_with(ctx: &egui::Context, shell: ShellInfo, windows: Arc<dyn WindowSystem>, windowing: Windowing, frame: Option<Decision>) -> Result<(), String> {
    let mut spec = craft::ui::InstallSpec::new(shell, windows).app_id(crate::os_window::app_id());
    if let Some(frame) = frame {
        spec = spec.frame(frame);
    }

<<<<<<< HEAD
    // The pen pressure craft-tablet's adapter reads reaches the canvases through the runtime's tablet feed
    #[cfg(not(target_arch = "wasm32"))]
    {
        let pen = PenSource::default();
        ctx.data_mut(|data| data.insert_temp(pen_id(), pen.clone()));
        spec = spec.pen(pen);
    }

    ctx.data_mut(|data| data.insert_temp(windowing_id(), windowing));
    let fonts = crate::fonts::ui_fonts(crate::i18n::current().code);
    embed::install(ctx, spec, &fonts).map(drop).map_err(|error| format!("the UI runtime could not be installed: {error}"))
=======
    embed::install(ctx, spec, &ui_fonts()).map_err(|error| format!("the UI runtime could not be installed: {error}"))?;

    // Let the runtime track the pen before hiding its touch events from egui
    #[cfg(windows)]
    ctx.add_plugin(pen_contact_filter::PenContactFilter);

    Ok(())
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}

/// Installs the runtime on the desktop window's context, once, before the first pass, with the window's `frame`
/// ([`crate::titlebar::TitleBar::decide`]) and the `backend` the window opened on.
#[cfg(not(target_arch = "wasm32"))]
pub fn install(ctx: &egui::Context, frame: Decision, backend: craft::host::target::Backend) -> Result<(), String> {
    let shell = ShellInfo::default().backend(backend);
    install_with(ctx, shell, Arc::new(craft::window::system::SystemWindows), Windowing::Os, Some(frame))
}

/// Installs the runtime on a context with no native window of its own: the browser build's canvas and test windows.
pub fn install_headless(ctx: &egui::Context) {
    if let Err(error) = install_with(ctx, ShellInfo::default(), Arc::new(craft::window::system::NoWindows), Windowing::None, None) {
        log::warn!("{error}");
    }
}

/// Who TextureCraft is to the framework's dialogs (the update dialogs show its name and icon).
pub(crate) fn host() -> Arc<Host> {
    Arc::new(
        Host::builder(AppInfo { id: "texturecraft", name: "TextureCraft", version: texturecraft_engine::VERSION })
            .icon_png(include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.texturecraft.png"))
            .build(),
    )
}

<<<<<<< HEAD
=======
/// TextureCraft's keymap owns Quit and uses F6 for the orthographic camera. Unbind the framework's quit,
/// pane switching and Shift+Tab panel toggle. TextureCraft uses Tab for Hide UI.
/// Overrides are keyed by command id, which the command sets give.
fn command_overrides() -> Arc<Overrides> {
    static OVERRIDES: OnceLock<Arc<Overrides>> = OnceLock::new();
    OVERRIDES
        .get_or_init(|| {
            let mut overrides = Overrides::new();
            for id in [QuitCommand::Quit.id(), NavCommand::NextPane.id(), NavCommand::PreviousPane.id(), ChromeCommand::TogglePanelsKeepTools.id()] {
                overrides.insert(id, Vec::new());
            }
            Arc::new(overrides)
        })
        .clone()
}

>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
impl TextureCraftApp {
    /// The framework's part of `App::raw_input_hook`, once per frame before the first pass: takes what the runtime
    /// gathered since the last frame and gives the coming passes the root values and the commands.
    pub fn before_input(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        feed_pen(ctx);

        // TextureCraft applies the interface scale itself (`logic`), so the runtime keeps the zoom it applied last.
        let scale = ctx.zoom_factor();
        embed::before_input(ctx, |output| self.frame_input(ctx, output, scale));
    }

    /// The root values and commands of this frame. The commands `output` fired join `fired`, which `menus::run_fired`
    /// runs this frame; the shortcut overrides follow the stored shortcuts.
    pub(crate) fn frame_input(&mut self, ctx: &egui::Context, output: FrameOutput, scale: f32) -> FrameInput {
<<<<<<< HEAD
        self.fired.extend(output.fired);

        // The one keymap sync and command-state refresh of the frame, before the pass reads them
        self.bindings.sync(&self.ui.keymap, craft::keymap::egui::platform(ctx));
        crate::menus::sync(self, ctx);

        let (theme, mode) = self.ui.prefs.brightness.theme();
        let mut root = RootEnv::new().theme(theme).mode(mode).scale(Scale::new(scale)).accents(Some(self.ui.prefs.accent.seeds()));
        // As the shortcuts always did, a held key runs its command again on each repeat
        root.shortcuts_repeat = true;

        // Show or Hide Panels on another key leaves Tab to focus traversal and the shortcuts
        let tab = craft::keymap::Chord::parse("Tab").ok();
        root.tab_toggles_chrome = tab.is_some() && self.bindings.map().shown_chord(&craft::keymap::CommandRef::new("window.toggle_panels")) == tab;

        let mut commands = CommandInput::new().overrides(self.bindings.overrides_arc()).states(&self.command_states);
        if let Some(catalog) = self.bindings.catalog() {
            commands = commands.catalog(catalog);
        }
        FrameInput::new(root).commands(commands).host(Arc::clone(&self.framework_host))
=======
        let editing = self.ui.windows.editing_shortcuts();
        let input_blocked = crate::docking::input_blocked(self, ctx);
        for (viewport, toggle) in &output.chrome_toggles {
            if !editing && !input_blocked && *viewport == ViewportId::ROOT && *toggle == ChromeToggle::Panels {
                self.ui.hide_ui = !self.ui.hide_ui;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.fired_clipboard.extend(clipboard_events(&output));
        use crate::theme::Brightness;
        let mode = match self.ui.prefs.brightness {
            Brightness::Light | Brightness::MediumLight => craft_theme::Mode::Light,
            Brightness::Dark | Brightness::MediumDark => craft_theme::Mode::Dark,
        };
        let mut root = RootEnv::new().mode(mode).scale(Scale::new(scale));
        if let Some(theme) = crate::library_theme::library_theme(ctx, &crate::theme::Tokens::get(ctx)) {
            root = root.library_theme(theme);
        }

        // Tab moves focus while a dialog holds the window
        root.tab_toggles_chrome = !editing && !input_blocked && crate::keymap::shortcut_of(&self.ui.keymap, "ui.hideUi") == Some("Tab");
        let app_modal = input_blocked.then_some(ViewportId::ROOT);
        FrameInput::new(root).commands(CommandInput::new().overrides(command_overrides())).host(Arc::clone(&self.framework_host)).app_modal(app_modal)
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
    }

    /// Continue a Quit that the Unsaved Changes dialog accepted.
    pub(crate) fn close_after_quit_prompt(&mut self, ctx: &egui::Context) {
        self.confirmed_quit_project = Some(self.session.project_id);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Hold a root close while a modal is open. Otherwise check for unsaved changes before quitting.
    pub fn close_path(&mut self, ctx: &egui::Context) {
        let confirmed_quit = self.confirmed_quit_project.take() == Some(self.session.project_id);

        embed::logic(ctx, || {
            let top_modal = ctx.memory(|memory| memory.top_modal_layer());

            // Eframe returns Close on the next frame while egui still remembers the dismissed prompt
            let dismissed_quit_prompt = confirmed_quit
                && self.ui.windows.unsaved.is_none()
                && top_modal == Some(crate::held_dialogs::HeldDialogs::layer(crate::windows::UNSAVED_DIALOG_ID));
            if (top_modal.is_some() && !dismissed_quit_prompt) || crate::windows::close_requested(self) { CloseDecision::Hold } else { CloseDecision::Close }
        });
    }
}

/// Hands the runtime's tablet feed the frame's pen force, which craft-tablet's adapter (started by the desktop app) sets
/// before the app's input hook: X11, Wayland and macOS pens, and Windows Ink, whose own touch events the adapter removes.
/// The pointer feed pairs the reading with the frame's moves, as the canvases' pointer samples; no force reads as no pen.
#[cfg(not(target_arch = "wasm32"))]
fn feed_pen(ctx: &egui::Context) {
    let Some(pen) = ctx.data(|data| data.get_temp::<PenSource>(pen_id())) else { return };
    pen.set(craft::tablet::egui::pen_force(ctx).map(craft::behavior::PointerSample::new));
}

<<<<<<< HEAD
/// The widget that has the keyboard, none while a document canvas (the 3D or 2D view) has it: a focused view leaves
/// the keyboard to TextureCraft's shortcuts, as with nothing focused.
pub(crate) fn focused_widget(ctx: &egui::Context) -> Option<egui::Id> {
    ctx.memory(|memory| memory.focused()).filter(|_| !craft::ui::runtime::focus::document_focused(ctx))
=======
/// Declares the view `id`, an egui widget drawn in this pass, as a document canvas of the window. With nothing or the
/// view focused, the edit chords and the clipboard events stay in egui's input for TextureCraft's shortcuts, and a bare
/// Tab is the runtime's chrome toggle (`frame_input`). Tab and Shift+Tab stop at the view, Shift+Tab moves on from it,
/// and a click gives it no focus.
pub(crate) fn host_canvas(ctx: &egui::Context, id: egui::Id) {
    const KEYS: KeyUse = KeyUse::CANVAS.with_edits(EditSet::ALL);
    craft_ui::runtime::focus::host_canvas(ctx, id, KEYS);
}

/// The control with the keyboard. Views and dialog frames leave their shortcuts to the app.
pub(crate) fn focused_widget(ctx: &egui::Context) -> Option<egui::Id> {
    use crate::viewport::{view_2d_id, view_3d_id};
    ctx.memory(crate::held_dialogs::HeldDialogs::focused_control).filter(|focused| ![view_3d_id(), view_2d_id()].contains(focused))
>>>>>>> 8d5f47c709968382cc99a07f168f26ec5fb6a6a9
}

/// Whether a control has the keyboard.
pub(crate) fn widget_has_keyboard(ctx: &egui::Context) -> bool {
    focused_widget(ctx).is_some()
}

/// Takes the window's cancel (an Escape while nothing has framework focus) when it is there: no later reader sees it.
pub(crate) fn take_window_cancel(ctx: &egui::Context) -> bool {
    let mut taken = false;
    with_window_intents(ctx, false, |intents| {
        taken = intents.take(Intent::Cancel);
        taken
    });
    taken
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use craft::ui::runtime::commands::{EditCommands, FirePhase, FireSource, Fired};
    use egui_kittest::Harness;

    fn fired(command: EditCommands) -> Fired {
        Fired::new(command.into(), FireSource::Key, FirePhase::Press, 0.0)
    }

    /// The runtime fires Copy and Paste from a floating panel as `edit.copy` and `edit.paste`; `frame_input` hands each
    /// to the app's fired commands, which reach the layer clipboard once, Copy only after the pending paint is released.
    #[test]
    fn fired_copy_and_paste_from_a_float_reach_the_layer_clipboard_once() {
        let _language = crate::i18n::TEST_LANGUAGE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let session = texturecraft_engine::sample_session(256, 64).unwrap();
        let mut h =
            Harness::builder().with_size(egui::vec2(1600.0, 960.0)).with_context_setup(install_headless).build_eframe(|cc| TextureCraftApp::new(cc, session));
        h.run_steps(4);
        let ctx = h.ctx.clone();
        let layers = |h: &Harness<'_, TextureCraftApp>| h.state().session.doc.project.layers.len();
        let before = layers(&h);

        let (release, hold) = crate::paint_release::tests::held(h.state().session.project_id, 1);
        h.state_mut().paint_release = release;
        let mut output = FrameOutput::default();
        output.fired.push(fired(EditCommands::Copy));
        h.state_mut().frame_input(&ctx, output, 1.0);
        h.run_steps(3);

        assert!(h.state().session.clipboard.is_none(), "floating Copy must wait for the pending paint");
        drop(hold);
        h.run_steps(3);

        assert!(h.state().session.clipboard.is_some(), "the fired Copy copied the layer");
        assert_eq!(layers(&h), before);

        let mut output = FrameOutput::default();
        output.fired.push(fired(EditCommands::Paste));
        h.state_mut().frame_input(&ctx, output, 1.0);
        h.run_steps(3);

        assert_eq!(layers(&h), before + 1, "the fired Paste pasted the layer once");
    }
}
