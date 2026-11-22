//! savemykeybinds for Horizon: save and load keybind presets.
//!
//! A Rust port of SaveMyKeybinds (MisterCheezeCake, LGPL-3.0-or-later,
//! https://github.com/MisterCheezeCake/SaveMyKeybinds). The
//! `/savemykeybinds` and `/smkb` commands run through the [[native.mixin]]
//! command row in `horizon-mod.toml`: the presets need the client's keybind
//! settings and config dir, which mod API 0.2 does not expose to a mod crate
//! yet, so the command hook stays on the mixin. This entry is the
//! launcher-facing hooks() every native mod declares; the gap is tracked in
//! `horizon-mod.toml`.

pub mod runtime;

/// The mod.
#[derive(Default)]
pub struct SavemyKeybinds;

#[mod_api::horizon_mod]
impl mod_api::Hooks for SavemyKeybinds {
    /// The original adds buttons to the options screen and keeps no settings
    /// file, so `register` declares nothing.
    fn register(&self, _registrar: &mut dyn mod_api::Registrar, _cx: &mod_api::RegistrationContext) {
    }
}
