use tauri::{WebviewUrl, WebviewWindowBuilder};
use url::Url;

// Spoof a standard mobile Chrome UA so Google OAuth doesn't block embedded WebViews.
const MOBILE_USER_AGENT: &str = "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";

fn is_trusted_host(host: &str) -> bool {
    // The bundled shell itself.
    if host == "tauri.localhost" || host == "localhost" || host == "127.0.0.1" {
        return true;
    }
    // Gemini, Google sign-in and their static asset hosts.
    host == "google.com"
        || host.starts_with("google.")
        || host.contains(".google.")
        || host.ends_with("googleapis.com")
        || host.ends_with("gstatic.com")
        || host.ends_with("googleusercontent.com")
        || host.ends_with("gvt1.com")
}

fn navigation_allowed(url: &Url) -> bool {
    match url.scheme() {
        // App assets, in-page about:/data:/blob: documents.
        "tauri" | "about" | "data" | "blob" | "file" => true,
        "http" | "https" => url.host_str().map(is_trusted_host).unwrap_or(false),
        _ => false,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // The bundled shell renders the loading and no-internet screens and
            // hands over to https://gemini.google.com/app (see src/app.js).
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("Gemini Lite")
                .user_agent(MOBILE_USER_AGENT)
                .on_navigation(navigation_allowed)
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Gemini Lite");
}
