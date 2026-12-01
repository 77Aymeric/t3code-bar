use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const LABEL: &str = "com.t3code.bar.tauri.watch";

pub fn is_app_bundle_exe(exe: &Path) -> bool {
    let text = exe.to_string_lossy();
    text.contains(".app/Contents/MacOS/")
}

fn plist_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|value| !value.is_empty())?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("LaunchAgents")
            .join(format!("{LABEL}.plist")),
    )
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn render_plist(exe: &Path, state_dir: &Path) -> String {
    let exe = xml_escape(&exe.to_string_lossy());
    let runtime = xml_escape(&state_dir.join("server-runtime.json").to_string_lossy());
    let lock_journal = xml_escape(
        &state_dir
            .join("server-owner.sqlite-journal")
            .to_string_lossy(),
    );
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{LABEL}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{exe}</string>
    <string>--if-t3-running</string>
  </array>
  <key>WatchPaths</key>
  <array>
    <string>{runtime}</string>
    <string>{lock_journal}</string>
  </array>
  <key>ThrottleInterval</key>
  <integer>5</integer>
  <key>RunAtLoad</key>
  <false/>
  <key>KeepAlive</key>
  <false/>
  <key>LimitLoadToSessionType</key>
  <string>Aqua</string>
</dict>
</plist>
"#
    )
}

fn current_uid() -> Option<String> {
    let out = Command::new("id").arg("-u").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let uid = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (!uid.is_empty()).then_some(uid)
}

fn is_loaded(uid: &str) -> bool {
    Command::new("launchctl")
        .args(["print", &format!("gui/{uid}/{LABEL}")])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn bootout(uid: &str, plist: &Path) {
    let _ = Command::new("launchctl")
        .args(["bootout", &format!("gui/{uid}"), &plist.to_string_lossy()])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let _ = Command::new("launchctl")
        .args(["bootout", &format!("gui/{uid}/{LABEL}")])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

pub fn sync(state_dir: &Path, enabled: bool, fixture: bool) {
    if fixture || cfg!(test) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    if !is_app_bundle_exe(&exe) {
        return;
    }
    let Some(plist) = plist_path() else {
        return;
    };
    let Some(uid) = current_uid() else {
        return;
    };
    if !enabled {
        if plist.exists() || is_loaded(&uid) {
            bootout(&uid, &plist);
            let _ = fs::remove_file(&plist);
        }
        return;
    }
    let desired = render_plist(&exe, state_dir);
    let existing = fs::read_to_string(&plist).ok();
    let changed = existing.as_deref() != Some(desired.as_str());
    if changed {
        if let Some(parent) = plist.parent() {
            if fs::create_dir_all(parent).is_err() {
                return;
            }
        }
        if fs::write(&plist, &desired).is_err() {
            return;
        }
        bootout(&uid, &plist);
    }
    if changed || !is_loaded(&uid) {
        let _ = Command::new("launchctl")
            .args([
                "bootstrap",
                &format!("gui/{uid}"),
                &plist.to_string_lossy(),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plist_watches_t3_runtime_without_boot_autostart() {
        let plist = render_plist(
            Path::new("/Applications/T3 Code Bar Tauri.app/Contents/MacOS/t3-code-bar-desktop"),
            Path::new("/Users/tester/.t3/userdata"),
        );
        assert!(plist.contains("<string>--if-t3-running</string>"));
        assert!(plist.contains("<string>/Users/tester/.t3/userdata/server-runtime.json</string>"));
        assert!(plist
            .contains("<string>/Users/tester/.t3/userdata/server-owner.sqlite-journal</string>"));
        assert!(plist.contains("<key>RunAtLoad</key>\n  <false/>"));
        assert!(plist.contains("<key>KeepAlive</key>\n  <false/>"));
    }

    #[test]
    fn detects_app_bundle_executables() {
        assert!(is_app_bundle_exe(Path::new(
            "/Applications/T3 Code Bar Tauri.app/Contents/MacOS/t3-code-bar-desktop"
        )));
        assert!(!is_app_bundle_exe(Path::new(
            "/repo/desktop/src-tauri/target/debug/t3-code-bar-desktop"
        )));
    }
}
