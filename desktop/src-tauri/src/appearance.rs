//! Native appearance preferences supplement WebKit's CSS preference on Linux.
use std::sync::Mutex;
use tauri::{State, Theme};

#[derive(Default)]
pub struct SystemAppearance(Mutex<Option<Theme>>);

#[tauri::command]
pub fn system_appearance(state: State<'_, SystemAppearance>) -> Option<Theme> {
    state.0.lock().ok().and_then(|value| *value)
}

#[cfg(target_os = "linux")]
fn linux_preference(
    scheme: Option<&str>,
    prefer_dark: bool,
    gtk_theme: Option<&str>,
) -> Option<Theme> {
    match scheme {
        Some("prefer-dark") => Some(Theme::Dark),
        Some("prefer-light") => Some(Theme::Light),
        _ if prefer_dark
            || gtk_theme.is_some_and(|name| {
                let name = name.to_ascii_lowercase();
                name.ends_with("-dark") || name.ends_with(":dark")
            }) =>
        {
            Some(Theme::Dark)
        }
        _ => None, // Let Tauri's desktop portal / native theme decide.
    }
}

#[cfg(target_os = "linux")]
pub fn install(app: &tauri::App) {
    use gtk::{gio, glib, prelude::*};
    use std::cell::RefCell;
    use tauri::{Emitter, Manager};

    fn read(gnome: Option<&gio::Settings>, gtk: Option<&gtk::Settings>) -> Option<Theme> {
        let scheme = gnome.map(|settings| settings.string("color-scheme"));
        let name = gtk.and_then(|settings| settings.gtk_theme_name());
        linux_preference(
            scheme.as_deref(),
            gtk.is_some_and(|settings| settings.is_gtk_application_prefer_dark_theme()),
            name.as_deref(),
        )
    }
    fn publish(app: &tauri::AppHandle, value: Option<Theme>) {
        let state = app.state::<SystemAppearance>();
        let Ok(mut current) = state.0.lock() else {
            return;
        };
        if *current != value {
            *current = value;
            drop(current);
            let _ = app.emit("system-appearance-changed", value);
        }
    }

    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let Ok(window) = window.gtk_window() else {
        return;
    };
    // Check schema availability; constructing an absent GSettings schema aborts GLib.
    let gnome = gio::SettingsSchemaSource::default()
        .and_then(|source| source.lookup("org.gnome.desktop.interface", true))
        .filter(|schema| schema.has_key("color-scheme"))
        .map(|schema| gio::Settings::new_full(&schema, gio::SettingsBackend::NONE, None));
    let gtk = gtk::Settings::default();
    publish(app.handle(), read(gnome.as_ref(), gtk.as_ref()));

    let mut handlers = Vec::new();
    if let Some(settings) = &gnome {
        let app = app.handle().clone();
        let gtk = gtk.clone();
        let id = settings.connect_changed(Some("color-scheme"), move |settings, _| {
            publish(&app, read(Some(settings), gtk.as_ref()));
        });
        handlers.push((settings.clone().upcast::<glib::Object>(), id));
    }
    if let Some(settings) = &gtk {
        for property in ["gtk-application-prefer-dark-theme", "gtk-theme-name"] {
            let app = app.handle().clone();
            let gnome = gnome.clone();
            let id = settings.connect_notify_local(Some(property), move |settings, _| {
                publish(&app, read(gnome.as_ref(), Some(settings)));
            });
            handlers.push((settings.clone().upcast::<glib::Object>(), id));
        }
    }
    // Keep settings alive while the window exists; release all native subscriptions on close.
    let handlers = RefCell::new(Some(handlers));
    window.connect_destroy(move |_| {
        if let Some(handlers) = handlers.borrow_mut().take() {
            for (object, id) in handlers {
                object.disconnect(id);
            }
        }
    });
}

#[cfg(not(target_os = "linux"))]
pub fn install(_: &tauri::App) {}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    #[test]
    fn explicit_desktop_preference_wins_over_gtk_theme() {
        assert_eq!(
            linux_preference(Some("prefer-dark"), false, Some("Adwaita")),
            Some(Theme::Dark)
        );
        assert_eq!(
            linux_preference(Some("prefer-light"), true, Some("Adwaita-dark")),
            Some(Theme::Light)
        );
    }
    #[test]
    fn gtk_fallback_does_not_force_light_when_no_preference_exists() {
        assert_eq!(
            linux_preference(None, false, Some("Adwaita-dark")),
            Some(Theme::Dark)
        );
        assert_eq!(
            linux_preference(Some("default"), true, None),
            Some(Theme::Dark)
        );
        assert_eq!(linux_preference(None, false, Some("Adwaita")), None);
    }
}
