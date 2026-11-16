//! Route the application menu's Quit item (Cmd+Q) through Alacritty's quit confirmation.
//!
//! winit builds the macOS application menu itself, with a Quit item whose action is
//! `terminate:`. AppKit dispatches its Cmd+Q key equivalent before any key event reaches a
//! window, and winit does not implement `applicationShouldTerminate:`, so nothing could veto
//! the quit. Instead the item is retargeted to [`QuitTarget::confirm_quit`], which sends
//! [`EventType::QuitRequested`] to the event loop. The key equivalent is left untouched.

use log::warn;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSApplication, NSMenu};
use winit::event_loop::EventLoopProxy;

use crate::event::{Event, EventType};

/// Ivars of [`QuitTarget`].
pub struct QuitTargetIvars {
    proxy: EventLoopProxy<Event>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "AlacrittyQuitTarget"]
    #[ivars = QuitTargetIvars]
    pub struct QuitTarget;

    impl QuitTarget {
        #[unsafe(method(confirmQuit:))]
        fn confirm_quit(&self, _sender: Option<&AnyObject>) {
            let _ = self.ivars().proxy.send_event(Event::new(EventType::QuitRequested, None));
        }
    }
);

impl QuitTarget {
    fn new(mtm: MainThreadMarker, proxy: EventLoopProxy<Event>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(QuitTargetIvars { proxy });
        unsafe { msg_send![super(this), init] }
    }
}

/// Retarget every `terminate:` item in the main menu.
///
/// The returned target must be kept alive: `NSMenuItem` holds its target weakly. Returns
/// `None`, after a warning, if no Quit item exists; Cmd+Q then quits immediately as upstream.
pub fn install(proxy: EventLoopProxy<Event>) -> Option<Retained<QuitTarget>> {
    let mtm = MainThreadMarker::new()?;
    let app = NSApplication::sharedApplication(mtm);
    let target = QuitTarget::new(mtm, proxy);

    let found = app.mainMenu().is_some_and(|menu| retarget(&menu, &target));
    if found {
        Some(target)
    } else {
        warn!("Quit menu item not found; Cmd+Q will quit without confirmation");
        None
    }
}

fn retarget(menu: &NSMenu, target: &QuitTarget) -> bool {
    let mut found = false;
    for index in 0..menu.numberOfItems() {
        let Some(item) = menu.itemAtIndex(index) else { continue };
        if let Some(submenu) = item.submenu() {
            found |= retarget(&submenu, target);
        }
        if item.action() == Some(sel!(terminate:)) {
            unsafe {
                item.setTarget(Some(target));
                item.setAction(Some(sel!(confirmQuit:)));
            }
            found = true;
        }
    }
    found
}
