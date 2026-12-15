use super::{Binding, CommandRef};

/// Viewport modes that last while their key is down. These never run a command on release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hold {
    PickLayer,
    Stencil,
    CloneSource,
    IgnoreStencil,
    Resume,
}

impl Hold {
    pub(super) const ALL: [Self; 5] = [Self::PickLayer, Self::Stencil, Self::CloneSource, Self::IgnoreStencil, Self::Resume];

    pub(super) fn binding(self) -> Binding {
        let (id, label, default) = match self {
            Self::PickLayer => ("ui.pickLayer", "Hold and click to pick a layer", None),
            Self::Stencil => ("ui.hold.stencil", "Transform stencil", Some("S")),
            Self::CloneSource => ("ui.hold.clone", "Set clone source", Some("V")),
            Self::IgnoreStencil => ("ui.hold.ignoreStencil", "Ignore stencil mask", Some("N")),
            Self::Resume => ("ui.hold.resume", "Resume previous stroke", Some("A")),
        };
        Binding { id, group: "Viewport", label, default }
    }

    pub(super) fn keys(map: &craft::keymap::Keymap) -> [Vec<craft::keymap::Chord>; Self::ALL.len()] {
        Self::ALL.map(|action| map.bindings(&CommandRef::new(action.binding().id)).iter().map(|binding| binding.trigger.chord).collect())
    }
}
