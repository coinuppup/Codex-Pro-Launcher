use std::path::PathBuf;

/// 这一段读取应用包声明的可执行文件，兼容 Codex.app 内仍叫 ChatGPT 的安装。
/// Read the bundle executable name, including Codex.app bundles whose binary is ChatGPT.
pub fn bundle_executable(bundle: &std::path::Path) -> Option<PathBuf> {
    let info = bundle.join("Contents/Info.plist");
    let output = std::process::Command::new("/usr/bin/plutil")
        .arg("-extract")
        .arg("CFBundleExecutable")
        .arg("raw")
        .arg("--")
        .arg(info)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let name = String::from_utf8(output.stdout).ok()?;
    let name = name.trim();
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
        return None;
    }
    Some(bundle.join("Contents/MacOS").join(name))
}

/// 这一段从 macOS 进程表找官方桌面应用主进程。
/// Find official desktop app main processes from the macOS process table.
pub fn running_app_executables() -> Option<Vec<PathBuf>> {
    // 这一段只读取进程可执行路径，排除 Helper 和启动器进程。
    // Read executable paths only, excluding helpers and launcher processes.
    let output = std::process::Command::new("ps")
        .args(["-axo", "comm="])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::trim)
            .filter(|path| {
                ["ChatGPT", "Codex"]
                    .iter()
                    .any(|name| path.contains(&format!("/{name}.app/Contents/MacOS/")))
            })
            .map(PathBuf::from)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_uses_declared_executable_name() {
        // 这一段模拟旧版 Codex.app 的可执行文件仍叫 ChatGPT。
        // Model a legacy Codex.app whose declared executable is still ChatGPT.
        let temp = tempfile::tempdir().unwrap();
        let bundle = temp.path().join("Codex.app");
        std::fs::create_dir_all(bundle.join("Contents/MacOS")).unwrap();
        std::fs::write(bundle.join("Contents/Info.plist"), "<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>CFBundleExecutable</key><string>ChatGPT</string></dict></plist>").unwrap();
        assert_eq!(
            bundle_executable(&bundle),
            Some(bundle.join("Contents/MacOS/ChatGPT"))
        );
        assert_eq!(
            crate::codex_app::normalize_codex_path(bundle.to_str().unwrap()),
            bundle.join("Contents/MacOS/ChatGPT").to_string_lossy()
        );
    }
}
