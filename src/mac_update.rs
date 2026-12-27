// SPDX-License-Identifier: MPL-2.0
//! Linked only into the Developer ID app bundle by packaging/build-mac.sh.
use languageos::Desk;
use std::time::Instant;
use winit::window::Window;

unsafe extern "C" {
    fn los_start_sparkle();
    fn los_check_sparkle();
}

pub struct Updater;

impl Updater {
    pub fn new() -> Self {
        // SAFETY: winit creates the Desk on the AppKit main thread after launch.
        unsafe { los_start_sparkle() };
        Self
    }

    pub fn check(&mut self, _: &mut Desk, _: &Window) {
        // SAFETY: File menu commands run on that same main thread.
        unsafe { los_check_sparkle() };
    }

    pub fn poll(&mut self, _: &mut Desk, _: &Window) -> Option<Instant> {
        // Sparkle schedules its own checks on the native run loop.
        None
    }
}
