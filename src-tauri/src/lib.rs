use tauri::{WebviewUrl, WebviewWindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let gemini_url = "https://gemini.google.com/app".parse().unwrap();

            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(gemini_url))
                // Spoof standard mobile Chrome UA so Google OAuth doesn't block embedded WebViews
                .user_agent("Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36")
                .on_navigation(|url| {
                    let host = url.host_str().unwrap_or("");
                    // Allow Gemini, Google OAuth, and static assets inside the PWA wrapper
                    host.ends_with("gemini.google.com")
                        || host.ends_with("accounts.google.com")
                        || host.ends_with("gstatic.com")
                        || host.ends_with("googleusercontent.com")
                        || host == "about:blank"
                })
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Gemini Lite");
}
