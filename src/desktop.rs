//! 8.0 chapter 9: the infected reach your desktop itself. Now and then (with Deep meta on), what they whisper also
//! pops up as a real notification from your system: macOS Notification Center, Windows, and every Linux desktop
//! that speaks the freedesktop standard (GNOME, KDE Plasma, Cinnamon, XFCE, MATE, Budgie, COSMIC, Hyprland/Sway
//! with a notification daemon). One at a time, a few minutes apart. Just a message: nothing is opened or changed.

use std::process::Command;
use std::sync::Mutex;

static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
const GAP_SECS: u64 = 150;

/// The desktop you're on, in words ("" if it can't tell).
pub fn name() -> String {
    if cfg!(target_os = "macos") { return "macOS".into(); }
    if cfg!(windows) { return "Windows".into(); }
    let d = std::env::var("XDG_CURRENT_DESKTOP").or_else(|_| std::env::var("DESKTOP_SESSION")).unwrap_or_default();
    let d = d.split(':').next().unwrap_or("").to_string();
    match d.to_lowercase().as_str() { "kde" => "KDE Plasma".into(), "x-cinnamon" => "Cinnamon".into(), "" => String::new(), _ => d }
}

/// Shows a system notification (at most one every few minutes). True if one was sent.
pub fn notify(title: &str, body: &str) -> bool {
    if cfg!(any(target_os = "android", target_os = "ios", target_arch = "wasm32")) { return false; }
    {
        let Ok(mut last) = LAST.lock() else { return false };
        if last.is_some_and(|t| t.elapsed().as_secs() < GAP_SECS) { return false; }
        *last = Some(std::time::Instant::now());
    }
    let clean = |s: &str| s.chars().filter(|c| !c.is_control() && !"\"\\`$'".contains(*c)).take(180).collect::<String>();
    let (t, b) = (clean(title), clean(body));
    let r = if cfg!(target_os = "macos") {
        Command::new("osascript").args(["-e", &format!("display notification \"{b}\" with title \"{t}\"")]).spawn()
    } else if cfg!(windows) {
        let ps = format!("[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
            $x = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
            $n = $x.GetElementsByTagName('text'); $n.Item(0).AppendChild($x.CreateTextNode('{t}')) > $null; $n.Item(1).AppendChild($x.CreateTextNode('{b}')) > $null; \
            [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('Hollow Hours').Show([Windows.UI.Notifications.ToastNotification]::new($x))");
        Command::new("powershell").args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps]).spawn()
    } else {
        Command::new("notify-send").args(["-a", "Hollow Hours", &t, &b]).spawn()
    };
    r.is_ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn notifications_are_rate_limited() {
        let _ = super::notify("Hollow Hours", "test");
        assert!(!super::notify("Hollow Hours", "a second one right away is held back"));
    }
}
