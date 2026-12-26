use ardia_engine::{BrowserEngine, EngineTabId, TabCommand};

use crate::coordinator::AppCoordinator;

impl AppCoordinator {
    pub(super) fn close_unshown_popup(&self, engine: &dyn BrowserEngine, popup: EngineTabId) {
        let gone = engine
            .tab_command(popup, TabCommand::CloseNow)
            .map_or_else(|problem| problem.is_gone(), |()| true);
        if gone {
            self.post(move |app| app.popup_tab_gone(popup));
        }
    }
}

#[cfg(test)]
mod tests {
    use ardia_engine::{BrowserEngine as _, ExtensionViewKind};

    #[test]
    fn a_popup_whose_close_is_never_reported_is_forgotten() {
        let _scope = crate::control_scope::ControlScope::isolated();
        let world = crate::tab_lifecycle::tests::World::new(0);
        let app = &world.app;
        let window = app.store().snapshot().window_order[0].clone();
        let opened = world
            .engine
            .open_extension_view(
                app.engine_window(&window).unwrap(),
                app.engine_tab(&world.front).unwrap(),
                "chrome-extension://alpha/popup.html",
                app.engine_profile_of(&world.front).unwrap(),
                ExtensionViewKind::Popup { request: None },
            )
            .unwrap()
            .expect("a popup");
        app.bridge.lock().popup_tabs.insert(opened, window);
        app.close_unshown_popup(world.engine.as_ref(), opened);
        drop(app.feed.take_counted());
        assert!(!world.engine.live_tabs().contains(&opened));
        world.pump();
        assert!(app.bridge.lock().popup_tabs.is_empty());
    }
}
