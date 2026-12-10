use anyhow::Result;
use std::path::Path;
use tokio::sync::mpsc;

use crate::infra::cmd;
use crate::infra::env_util::home_dir;
use crate::infra::fs_util;
use crate::infra::runner::RunnerEvent;

const VOLUME_SCRIPT: &str = include_str!("../../assets/audio/omarchy-volume-keep-mute");
const UNPLUG_GUARD_SCRIPT: &str = include_str!("../../assets/audio/omarchy-audio-unplug-guard");
const UNPLUG_GUARD_SERVICE: &str =
    include_str!("../../assets/audio/omarchy-audio-unplug-guard.service");
const WIREPLUMBER_HEADPHONES_CONF: &str = include_str!("../../assets/audio/50-headphones.conf");
const WIREPLUMBER_AUTOMUTE_CONF: &str =
    include_str!("../../assets/audio/60-automute-on-unplug.conf");

const BLOCK_START: &str = "-- >>> omarchy-dotfiles:audio-mute-guard";
const BLOCK_END: &str = "-- <<< omarchy-dotfiles:audio-mute-guard";
const HYPR_BINDINGS_BLOCK: &str = r#"-- >>> omarchy-dotfiles:audio-mute-guard
o.rebind("XF86AudioRaiseVolume", "Volume up", "$HOME/.local/bin/omarchy-volume-keep-mute raise", { locked = true, repeating = true })
o.rebind("XF86AudioLowerVolume", "Volume down", "$HOME/.local/bin/omarchy-volume-keep-mute lower", { locked = true, repeating = true })
o.rebind("ALT + XF86AudioRaiseVolume", "Volume up precise", "$HOME/.local/bin/omarchy-volume-keep-mute +1", { locked = true, repeating = true })
o.rebind("ALT + XF86AudioLowerVolume", "Volume down precise", "$HOME/.local/bin/omarchy-volume-keep-mute -1", { locked = true, repeating = true })
-- <<< omarchy-dotfiles:audio-mute-guard"#;

/// Installs the mute-preserving volume script, Hyprland keybind overrides, and unplug auto-mute guard.
pub async fn execute(tx: &mpsc::Sender<RunnerEvent>, task_id: &str) -> Result<()> {
    let home = home_dir();
    install_for_home(&home)?;

    let _ = cmd::run("hyprctl", &["reload"], tx, task_id).await;
    let _ = cmd::run(
        "systemctl",
        &["--user", "try-restart", "wireplumber.service"],
        tx,
        task_id,
    )
    .await;
    let _ = cmd::run("systemctl", &["--user", "daemon-reload"], tx, task_id).await;
    let _ = cmd::run(
        "systemctl",
        &[
            "--user",
            "enable",
            "--now",
            "omarchy-audio-unplug-guard.service",
        ],
        tx,
        task_id,
    )
    .await;
    let _ = cmd::run(
        "systemctl",
        &["--user", "restart", "omarchy-audio-unplug-guard.service"],
        tx,
        task_id,
    )
    .await;

    Ok(())
}

/// Writes the volume scripts, `WirePlumber` drop-in, systemd user unit, and Hyprland binding block under `home`.
pub fn install_for_home(home: &Path) -> Result<()> {
    let script_path = home.join(".local/bin/omarchy-volume-keep-mute");
    fs_util::write_executable_file(&script_path, VOLUME_SCRIPT)?;

    let guard_path = home.join(".local/bin/omarchy-audio-unplug-guard");
    fs_util::write_executable_file(&guard_path, UNPLUG_GUARD_SCRIPT)?;

    let service_path = home.join(".config/systemd/user/omarchy-audio-unplug-guard.service");
    fs_util::write_file(&service_path, UNPLUG_GUARD_SERVICE)?;

    let hp_conf = home.join(".config/wireplumber/wireplumber.conf.d/50-headphones.conf");
    fs_util::write_file(&hp_conf, WIREPLUMBER_HEADPHONES_CONF)?;

    let wp_conf = home.join(".config/wireplumber/wireplumber.conf.d/60-automute-on-unplug.conf");
    fs_util::write_file(&wp_conf, WIREPLUMBER_AUTOMUTE_CONF)?;

    let bindings_lua = home.join(".config/hypr/bindings.lua");
    let existing = if bindings_lua.exists() {
        std::fs::read_to_string(&bindings_lua)?
    } else {
        String::new()
    };
    let updated =
        fs_util::replace_managed_block(&existing, BLOCK_START, BLOCK_END, HYPR_BINDINGS_BLOCK);
    fs_util::write_file(&bindings_lua, &updated)?;

    Ok(())
}

/// Patches the cloned audio plugin (`Panel.qml` and `Model.js`) for muted dimming and headphone detection.
pub fn patch_audio_plugin(plugins_dir: &Path, user: &str) -> Result<()> {
    let audio_dir = plugins_dir.join(format!("{user}.audio"));
    patch_audio_panel_qml(&audio_dir.join("Panel.qml"))?;
    patch_audio_model_js(&audio_dir.join("Model.js"))?;
    Ok(())
}

fn patch_audio_model_js(model_js: &Path) -> Result<()> {
    if !model_js.exists() {
        return Ok(());
    }
    let content = std::fs::read_to_string(model_js)?;
    if content.contains("device.form-factor") {
        return Ok(());
    }
    let target = "p[\"device.icon-name\"] || \"\",";
    if content.contains(target) {
        let replacement = format!("p[\"device.form-factor\"] || \"\",\n    {target}");
        std::fs::write(model_js, content.replace(target, &replacement))?;
    }
    Ok(())
}

fn patch_audio_panel_qml(audio_qml: &Path) -> Result<()> {
    if !audio_qml.exists() {
        return Ok(());
    }
    let mut content = std::fs::read_to_string(audio_qml)?;
    let mut changed = false;

    if !content.contains("dimmed: root.outputMuted") {
        let btn_target = "  BarIconButton {\n    id: button\n    anchors.fill: parent\n    bar: root.bar\n    text: root.outputIcon()";
        if content.contains(btn_target) {
            let replacement = format!("{btn_target}\n    dimmed: root.outputMuted");
            content = content.replace(btn_target, &replacement);
            changed = true;
        }
    }

    if !content.contains("property var sinkPorts") {
        content = apply_sink_ports_patch(content, &mut changed);
    }

    if changed {
        std::fs::write(audio_qml, content)?;
    }
    Ok(())
}

const SINK_PORTS_QML_PROC: &str = r#"  Process {
    id: sinkPortsProc
    command: ["sh", "-c", "LC_ALL=C pactl -f json list sinks 2>/dev/null | jq -r '.[] | [.name, (.active_port // \"\")] | @tsv'"]
    stdout: StdioCollector {
      waitForEnd: true
      onStreamFinished: {
        var next = {}
        var lines = String(text || "").split("\n")
        for (var i = 0; i < lines.length; i++) {
          var line = lines[i].trim()
          if (!line) continue
          var parts = line.split("\t")
          if (parts.length >= 2) next[parts[0]] = parts[1]
        }
        root.sinkPorts = next
      }
    }
  }

  Timer {
    interval: 3000
    running: true
    repeat: true
    triggeredOnStart: true
    onTriggered: if (!sinkPortsProc.running) sinkPortsProc.running = true
  }

  Process {
    id: sinkAvailabilityProc"#;

fn apply_sink_ports_patch(mut content: String, changed: &mut bool) -> String {
    let replacements = [
        (
            "  property var sinkAvailability: ({})",
            "  property var sinkAvailability: ({})\n  property var sinkPorts: ({})",
        ),
        (
            "  function resolveVolumeSink() {\n    volumeSinkGeneration++",
            "  function resolveVolumeSink() {\n    if (!sinkPortsProc.running) sinkPortsProc.running = true\n    volumeSinkGeneration++",
        ),
        (
            "  function isHeadphones(node) {\n    return Model.isHeadphones(node)\n  }",
            "  function isHeadphones(node) {\n    if (Model.isHeadphones(node)) return true\n    if (!node || !node.name) return false\n    var port = String(sinkPorts[String(node.name)] || \"\").toLowerCase()\n    return port.indexOf(\"headphone\") !== -1 || port.indexOf(\"headset\") !== -1\n  }",
        ),
        (
            "  function sinkGlyph(node) {\n    return Model.sinkGlyph(node)\n  }",
            "  function sinkGlyph(node) {\n    if (isHeadphones(node)) return \"󰋋\"\n    return Model.sinkGlyph(node)\n  }",
        ),
        ("  Process {\n    id: sinkAvailabilityProc", SINK_PORTS_QML_PROC),
    ];

    for (target, replacement) in replacements {
        if content.contains(target) {
            content = content.replace(target, replacement);
            *changed = true;
        }
    }
    content
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn install_writes_script_wireplumber_and_managed_bindings() -> Result<()> {
        let dir = fs_util::test_dir("audio-mute-guard");
        let hypr_dir = dir.join(".config/hypr");
        std::fs::create_dir_all(&hypr_dir)?;
        std::fs::write(
            hypr_dir.join("bindings.lua"),
            "o.bind(\"CTRL + SPACE\", \"IME\", \"fcitx5-remote -t\")\n",
        )?;

        install_for_home(&dir)?;

        let script = dir.join(".local/bin/omarchy-volume-keep-mute");
        let mode = std::fs::metadata(&script)?.permissions().mode();
        assert_eq!(mode & 0o111, 0o111);

        let guard = dir.join(".local/bin/omarchy-audio-unplug-guard");
        let guard_mode = std::fs::metadata(&guard)?.permissions().mode();
        assert_eq!(guard_mode & 0o111, 0o111);

        let service = dir.join(".config/systemd/user/omarchy-audio-unplug-guard.service");
        let service_body = std::fs::read_to_string(service)?;
        assert!(service_body.contains("omarchy-audio-unplug-guard"));

        let wp_conf = dir.join(".config/wireplumber/wireplumber.conf.d/60-automute-on-unplug.conf");
        let wp_body = std::fs::read_to_string(wp_conf)?;
        assert!(wp_body.contains("device.routes.mute-on-alsa-playback-removed = true"));
        assert!(wp_body.contains("device.routes.mute-on-bluetooth-playback-removed = true"));

        let bindings = std::fs::read_to_string(hypr_dir.join("bindings.lua"))?;
        assert!(bindings.contains("o.bind(\"CTRL + SPACE\""));
        assert!(bindings.contains("XF86AudioRaiseVolume"));
        assert!(bindings.contains("omarchy-volume-keep-mute raise"));

        // Re-running must remain idempotent without duplicating the managed block.
        install_for_home(&dir)?;
        let bindings_again = std::fs::read_to_string(hypr_dir.join("bindings.lua"))?;
        assert_eq!(bindings_again.matches(BLOCK_START).count(), 1);

        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }
}
